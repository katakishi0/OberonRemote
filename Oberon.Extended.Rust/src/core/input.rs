//! Controller capture worker. Never depends on which UI page has focus.
//!
//! * gilrs is preferred (Windows.Gaming.Input on Windows, evdev on Linux).
//! * Native XInput is a fallback on Windows when gilrs does not expose a pad.
//! * The opt-in virtual keyboard/mouse pad occupies a free slot when armed (F8).
#![allow(dead_code)]

use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use gilrs::{Axis, Button, EventType, Gilrs, PowerInfo};

use super::protocol::{apply_tweaks, neutral_packet, write_pad, PadInput};
use super::virtual_pad::VirtualPoller;
#[cfg(windows)]
use super::XboxMode;
use super::{Event, Family, LogLevel, PadView, Runtime, Source};

const SLOTS: usize = 4;

struct Slot {
    pad: Option<gilrs::GamepadId>,
    name: String,
    family: Family,
    xinput: Option<usize>,
    x_connected: bool,
    rumble_sent: Option<Instant>,
    last_rumble: [u8; 4],
    test: Option<(Instant, super::TestPattern)>,
    effect: Option<gilrs::ff::Effect>,
}

impl Default for Slot {
    fn default() -> Self {
        Self {
            pad: None,
            name: String::new(),
            family: Family::Unknown,
            xinput: None,
            x_connected: false,
            rumble_sent: None,
            last_rumble: [0; 4],
            test: None,
            effect: None,
        }
    }
}

pub fn spawn(rt: Arc<Runtime>) {
    let _ = thread::Builder::new()
        .name("oberon-input".into())
        .spawn(move || run(rt));
}

fn run(rt: Arc<Runtime>) {
    let log = rt.log();
    log.push(LogLevel::Info, "Inicializando captura de controles...");
    if rt.demo {
        spawn_demo(rt);
        return;
    }
    let gilrs_start = match Gilrs::new() {
        Ok(g) => {
            log.push(LogLevel::Ok, "gilrs iniciado (controles em segundo plano).");
            Some(g)
        }
        Err(e) => {
            log.push(
                LogLevel::Warn,
                format!("gilrs indisponível: {e}. Tentando XInput."),
            );
            rt.status.write().gilrs_error = Some(e.to_string());
            None
        }
    };
    rt.status.write().running = true;
    rt.status.write().xinput_driver = xinput_driver();
    let mut gilrs = gilrs_start;

    let mut slots: [Slot; SLOTS] = Default::default();
    let mut poller = VirtualPoller::default();
    let mut next_scan = Instant::now();

    loop {
        if rt.shutdown.load(Ordering::Relaxed) {
            break;
        }
        let now = Instant::now();
        let options = *rt.options.read();
        let rumble = rt.server.rumble();
        let mut packet = neutral_packet();
        let mut views: [PadView; SLOTS] = Default::default();
        #[cfg(windows)]
        let xinput_priority = prefers_xinput_backend(
            rt.xbox_mode.load(Ordering::Relaxed),
            rt.background_xinput.load(Ordering::Relaxed),
        );
        #[cfg(not(windows))]
        let xinput_priority = false;
        #[cfg(windows)]
        let xinput_count = rt
            .status
            .read()
            .xinput_available
            .iter()
            .filter(|available| **available)
            .count();
        #[cfg(not(windows))]
        let xinput_count = 0;

        // --- gilrs events (hotplug) ---------------------------------------
        let mut events = Vec::new();
        if let Some(gilrs) = gilrs.as_mut() {
            while let Some(ev) = gilrs.next_event() {
                events.push((ev.id, ev.event));
            }
        }
        if let Some(gilrs) = gilrs.as_ref() {
            for (ev_id, event) in events {
                match event {
                    EventType::Connected => {
                        let gp = gilrs.gamepad(ev_id);
                        let family = family_of(gp.name(), gp.os_name(), gp.vendor_id());
                        if xinput_priority && family == Family::Xbox && xinput_count > 0 {
                            continue;
                        }
                        if let Some(slot) = first_free(&slots) {
                            slots[slot] = Slot {
                                pad: Some(ev_id),
                                name: gp.name().to_string(),
                                family,
                                ..Default::default()
                            };
                            let msg = format!("Controle conectado ({slot}): {}", gp.name());
                            log.push(LogLevel::Ok, msg.clone());
                            rt.bus.send(Event::ControllerConnected {
                                slot,
                                name: gp.name().to_string(),
                            });
                        }
                    }
                    EventType::Disconnected => {
                        if let Some(slot) = slots.iter().position(|s| s.pad == Some(ev_id)) {
                            let name = std::mem::take(&mut slots[slot].name);
                            slots[slot] = Slot::default();
                            let msg = format!("Controle desconectado ({slot}): {name}");
                            log.push(LogLevel::Warn, msg);
                            rt.bus.send(Event::ControllerDisconnected { slot, name });
                        }
                    }
                    _ => {}
                }
            }
            // Pads already present at startup.
            let mut xbox_seen = 0usize;
            for (id, gp) in gilrs.gamepads() {
                if !gp.is_connected() {
                    continue;
                }
                let family = family_of(gp.name(), gp.os_name(), gp.vendor_id());
                if family == Family::Xbox {
                    let duplicate_xinput = xinput_priority && xbox_seen < xinput_count;
                    xbox_seen += 1;
                    if duplicate_xinput {
                        if let Some(slot) = slots.iter().position(|s| s.pad == Some(id)) {
                            slots[slot] = Slot::default();
                        }
                        continue;
                    }
                }
                if !slots.iter().any(|s| s.pad == Some(id)) {
                    if let Some(slot) = first_free(&slots) {
                        let name = gp.name().to_string();
                        slots[slot] = Slot {
                            pad: Some(id),
                            name: name.clone(),
                            family,
                            ..Default::default()
                        };
                        log.push(LogLevel::Ok, format!("Controle gilrs {slot}: {name}"));
                    }
                }
            }
        }

        // --- periodic scan: drop stale gilrs pads, probe XInput -------------
        if now >= next_scan {
            next_scan = now + Duration::from_secs(1);
            if let Some(gilrs) = gilrs.as_ref() {
                for s in slots.iter_mut() {
                    if let Some(id) = s.pad {
                        if !gilrs.gamepad(id).is_connected() {
                            *s = Slot::default();
                        }
                    }
                }
            }
            xinput_scan(&rt, &mut slots);
        }

        // --- virtual pad -----------------------------------------------------
        let virtual_enabled = rt.virtual_enabled.load(Ordering::Relaxed);
        if !virtual_enabled {
            poller.disarm();
        } else if poller.check_toggle() {
            let msg = if poller.armed() {
                "Controle virtual armado (F8 desarma)"
            } else {
                "Controle virtual desarmado"
            };
            log.push(LogLevel::Info, format!("Teclado virtual: {msg}"));
        }
        let armed = virtual_enabled && poller.armed();
        rt.status.write().virtual_armed = armed;

        // --- rumble test requests -------------------------------------------
        {
            let mut tests = rt.rumble_tests.lock();
            for (slot, at, pattern) in tests.drain(..) {
                if slot < SLOTS {
                    slots[slot].test = Some((at, pattern));
                    log.push(
                        LogLevel::Info,
                        format!("Teste de vibração no slot {slot}: {pattern:?}"),
                    );
                }
            }
        }
        for slot in slots.iter_mut() {
            if let Some((at, pattern)) = slot.test {
                if at.elapsed() >= pattern.duration() {
                    slot.test = None;
                }
            }
        }

        // --- capture ---------------------------------------------------------
        if let Some(gilrs) = gilrs.as_mut() {
            for (index, slot) in slots.iter_mut().enumerate() {
                let Some(id) = slot.pad else { continue };
                let (raw, power) = {
                    let gp = gilrs.gamepad(id);
                    (read_gilrs(&gp), power_of(gp.power_info()))
                };
                let input = apply_tweaks(raw, &options, elapsed_secs());
                if !rt.server.paused() {
                    write_pad(&mut packet, index, input, &options);
                }
                apply_gilrs_rumble(
                    gilrs,
                    id,
                    slot,
                    &rumble[index * 4..index * 4 + 4],
                    options.vibration,
                    now,
                );
                views[index] = PadView {
                    connected: true,
                    name: slot.name.clone(),
                    family: slot.family,
                    power,
                    source: Source::Gilrs,
                    input,
                    rumble: [rumble[index * 4], rumble[index * 4 + 1]],
                };
            }
        }
        #[cfg(windows)]
        for (index, slot) in slots.iter_mut().enumerate() {
            let Some(xi) = slot.xinput else { continue };
            let Some(pad) = super::xinput::try_get_state(xi) else {
                continue;
            };
            let raw = super::xinput::to_pad(&pad);
            let input = apply_tweaks(raw, &options, elapsed_secs());
            if !rt.server.paused() {
                write_pad(&mut packet, index, input, &options);
            }
            let power = super::xinput::power(xi);
            apply_xinput_rumble(
                xi,
                slot,
                &rumble[index * 4..index * 4 + 4],
                options.vibration,
                now,
            );
            views[index] = PadView {
                connected: true,
                name: "Xbox Wireless Controller".into(),
                family: Family::Xbox,
                power,
                source: Source::XInput,
                input,
                rumble: [rumble[index * 4], rumble[index * 4 + 1]],
            };
        }

        if armed {
            if let Some(free) = views.iter().position(|v| !v.connected) {
                let input = poller.read(&rt.keymap.read(), rt.mouse_aim.load(Ordering::Relaxed));
                let input = apply_tweaks(input, &options, elapsed_secs());
                if !rt.server.paused() {
                    write_pad(&mut packet, free, input, &options);
                }
                views[free] = PadView {
                    connected: true,
                    name: "Teclado e mouse".into(),
                    family: Family::Virtual,
                    power: "Sem bateria".into(),
                    source: Source::Virtual,
                    input,
                    rumble: [0, 0],
                };
            }
        }

        *rt.pads.write() = views;
        rt.server.publish(packet);

        let hz = match options.poll_hz {
            60 | 120 | 250 => options.poll_hz,
            _ => 120,
        };
        let frame = Duration::from_micros(1_000_000 / hz as u64);
        let spent = now.elapsed();
        if frame > spent {
            thread::sleep(frame - spent);
        }
    }
    rt.status.write().running = false;
}

fn elapsed_secs() -> f64 {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

fn first_free(slots: &[Slot]) -> Option<usize> {
    slots
        .iter()
        .position(|s| s.pad.is_none() && s.xinput.is_none())
}

pub fn family_of(name: &str, os_name: &str, vendor: Option<u16>) -> Family {
    let hay = format!("{} {}", name, os_name).to_lowercase();
    let xbox_vendor = matches!(vendor, Some(0x045E));
    if hay.contains("xbox") || hay.contains("xinput") || xbox_vendor {
        Family::Xbox
    } else if [
        "dualsense",
        "dualshock",
        "playstation",
        "ps5",
        "ps4",
        "sony",
    ]
    .iter()
    .any(|k| hay.contains(k))
    {
        Family::PlayStation
    } else if [
        "switch",
        "nintendo",
        "joy-con",
        "joycon",
        "pro controller",
        "8bitdo",
    ]
    .iter()
    .any(|k| hay.contains(k))
    {
        Family::Nintendo
    } else {
        Family::Other
    }
}

fn power_of(info: PowerInfo) -> String {
    // gilrs 0.11 reports a 0-100 percentage.
    fn level(pct: u8) -> &'static str {
        match pct {
            0 => "Vazia",
            1..=15 => "Baixa",
            16..=60 => "Média",
            _ => "Cheia",
        }
    }
    match info {
        PowerInfo::Wired => "Via cabo".into(),
        PowerInfo::Charging(p) => format!("Carregando · {p}%"),
        PowerInfo::Discharging(p) => format!("{} · {p}%", level(p)),
        PowerInfo::Charged => "Cheia".into(),
        PowerInfo::Unknown => "Desconhecida".into(),
    }
}

fn normalized_trigger(axis_value: f32, button_value: Option<f32>) -> i16 {
    let value = axis_value.max(button_value.unwrap_or(0.0)).clamp(0.0, 1.0);
    (value * 32767.0).round() as i16
}

/// Reads a gilrs gamepad into SDL-ordered `PadInput`.
pub fn read_gilrs(gp: &gilrs::Gamepad) -> PadInput {
    let axis = |a: Axis| gp.value(a).clamp(-1.0, 1.0);
    let to16 = |v: f32| (v * 32767.0).round().clamp(-32767.0, 32767.0) as i16;
    let trig = |axis_value: f32, button: Button| {
        normalized_trigger(axis_value, gp.button_data(button).map(|data| data.value()))
    };
    // gilrs: Y positive points up. SDL: Y positive points down.
    let pressed = |b: Button| gp.button_data(b).is_some_and(|d| d.is_pressed());
    let mut buttons = 0u32;
    let mut set = |index: u32, b: Button| {
        if pressed(b) {
            buttons |= 1 << index;
        }
    };
    set(0, Button::South);
    set(1, Button::East);
    set(2, Button::West);
    set(3, Button::North);
    set(4, Button::Select);
    set(5, Button::Mode);
    set(6, Button::Start);
    set(7, Button::LeftThumb);
    set(8, Button::RightThumb);
    // gilrs uses Left/RightTrigger for the shoulder buttons and Trigger2 for LT/RT.
    set(9, Button::LeftTrigger);
    set(10, Button::RightTrigger);
    set(11, Button::DPadUp);
    set(12, Button::DPadDown);
    set(13, Button::DPadLeft);
    set(14, Button::DPadRight);
    PadInput::new(
        to16(axis(Axis::LeftStickX)),
        to16(-axis(Axis::LeftStickY)),
        to16(axis(Axis::RightStickX)),
        to16(-axis(Axis::RightStickY)),
        trig(axis(Axis::LeftZ), Button::LeftTrigger2),
        trig(axis(Axis::RightZ), Button::RightTrigger2),
        buttons,
    )
}

fn apply_gilrs_rumble(
    gilrs: &mut Gilrs,
    id: gilrs::GamepadId,
    slot: &mut Slot,
    values: &[u8],
    enabled: bool,
    now: Instant,
) {
    let mut low = if enabled { values[0] } else { 0 };
    let mut high = if enabled { values[1] } else { 0 };
    if let Some((at, pattern)) = slot.test {
        let k = (pattern.strength(at.elapsed()) * 255.0) as u8;
        if k > 0 {
            low = k;
            high = k;
        }
    }
    let changed = slot.last_rumble[0] != low || slot.last_rumble[1] != high;
    if !changed && low | high == 0 {
        return;
    }
    if !changed
        && slot
            .rumble_sent
            .is_some_and(|t| t.elapsed() < Duration::from_millis(250))
    {
        return;
    }
    // Dropping the previous effect stops its playback.
    slot.effect = None;
    use gilrs::ff::{BaseEffect, BaseEffectType, EffectBuilder, Replay, Ticks};
    let replay = Replay {
        play_for: Ticks::from(Duration::from_millis(400)),
        ..Default::default()
    };
    let mut builder = EffectBuilder::new();
    builder.add_gamepad(&gilrs.gamepad(id));
    if low > 0 {
        builder.add_effect(BaseEffect {
            kind: BaseEffectType::Strong {
                magnitude: low as u16 * 257,
            },
            scheduling: replay,
            ..Default::default()
        });
    }
    if high > 0 {
        builder.add_effect(BaseEffect {
            kind: BaseEffectType::Weak {
                magnitude: high as u16 * 257,
            },
            scheduling: replay,
            ..Default::default()
        });
    }
    if let Ok(effect) = builder.finish(gilrs) {
        if let Err(e) = effect.play() {
            let _ = e;
        }
        slot.effect = Some(effect);
    }
    slot.last_rumble[0] = low;
    slot.last_rumble[1] = high;
    slot.rumble_sent = Some(now);
}

#[cfg(windows)]
fn apply_xinput_rumble(index: usize, slot: &mut Slot, values: &[u8], enabled: bool, now: Instant) {
    let mut left = if enabled { values[0] } else { 0 };
    let mut right = if enabled { values[1] } else { 0 };
    if let Some((at, pattern)) = slot.test {
        let k = (pattern.strength(at.elapsed()) * 255.0) as u8;
        if k > 0 {
            left = k;
            right = k;
        }
    }
    let changed = slot.last_rumble[0] != left || slot.last_rumble[1] != right;
    if !changed && left | right == 0 {
        return;
    }
    if !changed
        && slot
            .rumble_sent
            .map_or(false, |t| t.elapsed() < Duration::from_millis(250))
    {
        return;
    }
    super::xinput::set_vibration(index, left, right);
    slot.last_rumble[0] = left;
    slot.last_rumble[1] = right;
    slot.rumble_sent = Some(now);
}

#[cfg(windows)]
fn xinput_scan(rt: &Arc<Runtime>, slots: &mut [Slot; SLOTS]) {
    let mut available = [false; SLOTS];
    let mut states = [None; SLOTS];
    for i in 0..SLOTS {
        states[i] = super::xinput::try_get_state(i);
        available[i] = states[i].is_some();
    }
    {
        let mut status = rt.status.write();
        status.xinput_available = available;
        status.xinput_driver = super::xinput::driver().to_string();
    }
    // In Auto, background capture opts Xbox pads into native XInput. Other
    // gilrs pads remain untouched; duplicate Xbox gilrs slots are replaced.
    let gilrs_pads = slots.iter().filter(|s| s.pad.is_some()).count();
    let background_capture = rt.background_xinput.load(Ordering::Relaxed);
    let priority = prefers_xinput_backend(rt.xbox_mode.load(Ordering::Relaxed), background_capture);
    let allow = should_use_xinput(
        rt.xbox_mode.load(Ordering::Relaxed),
        background_capture,
        gilrs_pads,
    );
    for i in 0..SLOTS {
        if !available[i] || !allow {
            if let Some(slot) = slots.iter().position(|s| s.xinput == Some(i)) {
                super::xinput::set_vibration(i, 0, 0);
                slots[slot] = Slot::default();
            }
            continue;
        }
        if slots.iter().any(|s| s.xinput == Some(i)) {
            continue;
        }
        let slot = if priority {
            slots
                .iter()
                .position(|s| s.pad.is_some() && s.family == Family::Xbox && s.xinput.is_none())
                .or_else(|| first_free(slots))
        } else {
            first_free(slots)
        };
        if let Some(slot) = slot {
            slots[slot] = Slot {
                xinput: Some(i),
                name: "Xbox Wireless Controller".into(),
                family: Family::Xbox,
                x_connected: true,
                ..Default::default()
            };
        }
    }
}

#[cfg(not(windows))]
fn xinput_scan(rt: &Arc<Runtime>, slots: &mut [Slot; SLOTS]) {
    // XInput only exists on Windows; make sure no phantom slot lingers.
    let _ = rt;
    for slot in slots.iter_mut() {
        if slot.xinput.is_some() {
            *slot = Slot::default();
        }
    }
}

#[cfg(windows)]
fn mode_of(rt: &Arc<Runtime>) -> XboxMode {
    match rt.xbox_mode.load(Ordering::Relaxed) {
        1 => XboxMode::PreferXInput,
        2 => XboxMode::SdlOnly,
        _ => XboxMode::Auto,
    }
}

fn prefers_xinput_backend(mode: u8, background_capture: bool) -> bool {
    mode == 1 || (mode == 0 && background_capture)
}

fn should_use_xinput(mode: u8, background_capture: bool, gilrs_pads: usize) -> bool {
    mode != 2 && (prefers_xinput_backend(mode, background_capture) || gilrs_pads == 0)
}

fn xinput_driver() -> String {
    #[cfg(windows)]
    {
        super::xinput::driver().to_string()
    }
    #[cfg(not(windows))]
    {
        "indisponível (não-Windows)".into()
    }
}

/// Publishes synthetic controller data for screenshots / demos (`--demo`).
fn spawn_demo(rt: Arc<Runtime>) {
    rt.status.write().running = true;
    let start = Instant::now();
    while !rt.shutdown.load(Ordering::Relaxed) {
        let t = start.elapsed().as_secs_f32();
        let s = |f: f32| (t * f).sin();
        let mut views: [PadView; SLOTS] = Default::default();
        let mut packet = neutral_packet();
        let names = [
            ("Xbox Wireless Controller", Family::Xbox, "Cheia"),
            (
                "DualSense Wireless Controller",
                Family::PlayStation,
                "Média",
            ),
            ("Aguardando controle", Family::Unknown, ""),
            ("Pro Controller", Family::Nintendo, "Via cabo"),
        ];
        let mut buttons = 0u32;
        if s(0.9) > 0.55 {
            buttons |= 1 << 0;
        }
        if s(0.6) > 0.7 {
            buttons |= 1 << 3;
        }
        if (t * 2.0) as i32 % 3 == 0 {
            buttons |= 1 << 9;
        }
        let inputs = [
            PadInput::new(
                (s(0.7) * 26000.0) as i16,
                (s(0.5) * 20000.0) as i16,
                (s(0.4) * 18000.0) as i16,
                (s(0.9) * 26000.0) as i16,
                ((s(0.8) * 0.5 + 0.5) * 32767.0) as i16,
                ((s(1.1) * 0.5 + 0.5) * 20000.0) as i16,
                buttons,
            ),
            PadInput::new(
                (s(0.3) * 8000.0) as i16,
                (s(0.6) * 9000.0) as i16,
                (s(0.8) * 24000.0) as i16,
                (s(0.2) * 6000.0) as i16,
                0,
                ((s(0.7) * 0.5 + 0.5) * 32767.0) as i16,
                if s(1.3) > 0.6 { 1 << 1 } else { 0 },
            ),
            PadInput::default(),
            PadInput::new((s(0.4) * 4000.0) as i16, 0, 0, 0, 0, 0, 1 << 11),
        ];
        for i in 0..SLOTS {
            if i == 2 {
                continue;
            }
            write_pad(&mut packet, i, inputs[i], &rt.options.read());
            views[i] = PadView {
                connected: true,
                name: names[i].0.into(),
                family: names[i].1,
                power: names[i].2.into(),
                source: Source::Gilrs,
                input: inputs[i],
                rumble: [0, 0],
            };
        }
        *rt.pads.write() = views;
        rt.server.publish(packet);
        thread::sleep(Duration::from_millis(8));
    }
}

#[cfg(test)]
mod backend_selection_tests {
    use super::{normalized_trigger, prefers_xinput_backend, should_use_xinput};

    #[test]
    fn gilrs_trigger_sources_produce_analog_values_without_becoming_bumpers() {
        assert_eq!(normalized_trigger(0.5, Some(0.0)), 16384);
        assert_eq!(normalized_trigger(0.0, Some(0.75)), 24575);
        assert_eq!(normalized_trigger(-0.5, None), 0);
    }

    #[test]
    fn auto_uses_xinput_for_background_capture_even_when_gilrs_sees_a_pad() {
        assert!(prefers_xinput_backend(0, true));
        assert!(should_use_xinput(0, true, 1));
    }

    #[test]
    fn disabling_background_capture_restores_auto_fallback_behavior() {
        assert!(!prefers_xinput_backend(0, false));
        assert!(!should_use_xinput(0, false, 1));
        assert!(should_use_xinput(0, false, 0));
    }

    #[test]
    fn manual_backend_choices_take_precedence() {
        assert!(prefers_xinput_backend(1, false));
        assert!(should_use_xinput(1, false, 1));
        assert!(!prefers_xinput_backend(2, true));
        assert!(!should_use_xinput(2, true, 0));
    }
}
