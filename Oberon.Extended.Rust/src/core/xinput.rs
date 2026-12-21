//! Native XInput fallback for Xbox pads that Windows exposes through XInput but
//! Windows.Gaming.Input / gilrs does not report. No focus or graphics window required.

use std::sync::atomic::{AtomicI8, Ordering};

use windows_sys::Win32::UI::Input::XboxController::{
    XInputGetBatteryInformation, XInputGetState, XInputSetState, XINPUT_BATTERY_INFORMATION,
    XINPUT_GAMEPAD, XINPUT_STATE, XINPUT_VIBRATION,
};

use super::protocol::PadInput;

/// 0 = unprobed, 1 = xinput1_4, 2 = xinput9_1_0, -1 = missing.
static LIBRARY: AtomicI8 = AtomicI8::new(0);

pub fn driver() -> &'static str {
    match LIBRARY.load(Ordering::Relaxed) {
        1 => "XInput 1.4",
        2 => "XInput 9.1.0",
        -1 => "XInput indisponível",
        _ => "XInput não verificado",
    }
}

fn probe() -> i8 {
    let current = LIBRARY.load(Ordering::Relaxed);
    if current != 0 {
        return current;
    }
    // xinput1_4 ships with Windows 8+. Probing on user 0: an unplugged pad
    // still returns a valid Win32 status (ERROR_DEVICE_NOT_CONNECTED).
    let mut state: XINPUT_STATE = unsafe { std::mem::zeroed() };
    unsafe { XInputGetState(0, &mut state) };
    LIBRARY.store(1, Ordering::Relaxed);
    1
}

pub fn try_get_state(player: usize) -> Option<XINPUT_GAMEPAD> {
    if probe() < 0 || player > 3 {
        return None;
    }
    let mut state: XINPUT_STATE = unsafe { std::mem::zeroed() };
    let result = unsafe { XInputGetState(player as u32, &mut state) };
    // ERROR_SUCCESS = 0; ERROR_DEVICE_NOT_CONNECTED = 1167.
    (result == 0).then_some(state.Gamepad)
}

pub fn set_vibration(player: usize, left: u8, right: u8) {
    if LIBRARY.load(Ordering::Relaxed) <= 0 || player > 3 {
        return;
    }
    let mut v = XINPUT_VIBRATION {
        wLeftMotorSpeed: left as u16 * 257,
        wRightMotorSpeed: right as u16 * 257,
    };
    unsafe { XInputSetState(player as u32, &mut v) };
}

pub fn power(player: usize) -> String {
    if LIBRARY.load(Ordering::Relaxed) != 1 || player > 3 {
        return "Desconhecida".into();
    }
    let mut info: XINPUT_BATTERY_INFORMATION = unsafe { std::mem::zeroed() };
    // BATTERY_DEVTYPE_GAMEPAD = 0
    if unsafe { XInputGetBatteryInformation(player as u32, 0, &mut info) } != 0 {
        return "Desconhecida".into();
    }
    match info.BatteryType {
        // BATTERY_TYPE_WIRED = 1, BATTERY_TYPE_ALKALINE = 2, BATTERY_TYPE_NIMH = 3
        1 => "Via cabo".into(),
        0 => "Não informado pelo controle".into(),
        _ => match info.BatteryLevel {
            // BATTERY_LEVEL_EMPTY..FULL = 0..3
            0 => "Vazia".into(),
            1 => "Baixa".into(),
            2 => "Média".into(),
            3 => "Cheia".into(),
            _ => "Desconhecida".into(),
        },
    }
}

/// Converts an XInput pad to the SDL-ordered `PadInput` used on the wire.
pub fn to_pad(pad: &XINPUT_GAMEPAD) -> PadInput {
    let b = pad.wButtons;
    let mut buttons = 0u32;
    let mut press = |index: u32, mask: u16| {
        if b & mask != 0 {
            buttons |= 1 << index;
        }
    };
    press(0, 0x1000); // A
    press(1, 0x2000); // B
    press(2, 0x4000); // X
    press(3, 0x8000); // Y
    press(4, 0x0020); // Back
    press(6, 0x0010); // Start
    press(7, 0x0040); // L3
    press(8, 0x0080); // R3
    press(9, 0x0100); // LB
    press(10, 0x0200); // RB
    press(11, 0x0001); // DUp
    press(12, 0x0002); // DDown
    press(13, 0x0004); // DLeft
    press(14, 0x0008); // DRight
                       // XInput's positive Y points up, SDL's positive Y points down.
    let flip = |v: i16| (-(v as i32)).clamp(-32767, 32767) as i16;
    let trigger = |v: u8| (v as i32 * 32767 / 255) as i16;
    PadInput::new(
        pad.sThumbLX,
        flip(pad.sThumbLY),
        pad.sThumbRX,
        flip(pad.sThumbRY),
        trigger(pad.bLeftTrigger),
        trigger(pad.bRightTrigger),
        buttons,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::protocol::{write_pad, InputOptions};

    #[test]
    fn conversion_matches_sdl_positions() {
        let pad = XINPUT_GAMEPAD {
            wButtons: 0x1000 | 0x0020 | 0x0001,
            bLeftTrigger: 255,
            bRightTrigger: 128,
            sThumbLX: 17000,
            sThumbLY: 32767,
            sThumbRX: -17000,
            sThumbRY: -32768,
        };
        let p = to_pad(&pad);
        assert!(p.pressed(0) && p.pressed(4) && p.pressed(11));
        assert_eq!(p.ly, -32767);
        assert_eq!(p.ry, 32767);
        assert_eq!(p.lx, 17000);
        assert_eq!(p.lt, 32767);
        assert!(p.rt > 16000);
        let mut packet = [0u8; 100];
        write_pad(
            &mut packet,
            0,
            p,
            &InputOptions {
                deadzone: 0.0,
                ..Default::default()
            },
        );
        assert_eq!(packet[13], 128 | 1);
        assert_eq!(packet[14], 16);
        assert!(crate::core::protocol::read_i16(&packet, 3) < -20000);
    }
}
