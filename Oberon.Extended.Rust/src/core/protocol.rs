//! Wire protocol shared with the original Oberon Remote Input app on Xbox.
//!
//! * Server -> Xbox handshake: `[0x0A] + machine name (UTF-8)`
//! * Xbox -> server request: `[0xFA]` (legacy) or `[0xFA] + 16 rumble bytes`
//! * Server -> Xbox state: 100 bytes = 4 slots x 25 bytes
//!
//! Slot layout (little endian):
//! ```text
//! [0]      0xFF magic
//! [1..3]   i16 left  stick X   [3..5]  i16 left  stick Y
//! [5..7]   i16 right stick X   [7..9]  i16 right stick Y
//! [9..11]  i16 left  trigger   [11..13] i16 right trigger
//! [13]     bits 7..0: A B X Y LB RB Menu View
//! [14]     bits 6..0: LStick RStick DUp DDown DLeft DRight Guide
//! [15..25] reserved
//! ```
#![allow(dead_code)]

use serde::{Deserialize, Serialize};

pub const PACKET_SIZE: usize = 100;
pub const SLOT_SIZE: usize = 25;
pub const SLOTS: usize = 4;
pub const MAGIC_INPUT: u8 = 0xFF;
pub const MAGIC_HANDSHAKE: u8 = 0x0A;
pub const MAGIC_REQUEST: u8 = 0xFA;
pub const DEFAULT_PORT: u16 = 26401;

/// SDL game-controller ordering. Axes use the SDL convention (up is negative).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PadInput {
    pub lx: i16,
    pub ly: i16,
    pub rx: i16,
    pub ry: i16,
    pub lt: i16,
    pub rt: i16,
    pub buttons: u32,
}

impl PadInput {
    pub const fn new(lx: i16, ly: i16, rx: i16, ry: i16, lt: i16, rt: i16, buttons: u32) -> Self {
        Self {
            lx,
            ly,
            rx,
            ry,
            lt,
            rt,
            buttons,
        }
    }

    pub fn pressed(&self, bit: u32) -> bool {
        self.buttons & (1 << bit) != 0
    }

    /// Normalised left stick, SDL orientation (x right, y down).
    pub fn left_stick(&self) -> (f32, f32) {
        (self.lx as f32 / 32767.0, self.ly as f32 / 32767.0)
    }

    pub fn right_stick(&self) -> (f32, f32) {
        (self.rx as f32 / 32767.0, self.ry as f32 / 32767.0)
    }
}

/// SDL button indices, in the order they are documented for `SDL_GameControllerButton`.
pub mod sdl_button {
    pub const A: u32 = 0;
    pub const B: u32 = 1;
    pub const X: u32 = 2;
    pub const Y: u32 = 3;
    pub const BACK: u32 = 4;
    pub const GUIDE: u32 = 5;
    pub const START: u32 = 6;
    pub const L_STICK: u32 = 7;
    pub const R_STICK: u32 = 8;
    pub const LB: u32 = 9;
    pub const RB: u32 = 10;
    pub const DPAD_UP: u32 = 11;
    pub const DPAD_DOWN: u32 = 12;
    pub const DPAD_LEFT: u32 = 13;
    pub const DPAD_RIGHT: u32 = 14;
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputOptions {
    pub poll_hz: u32,
    pub deadzone: f32,
    pub swap_ab: bool,
    pub swap_xy: bool,
    pub invert_left_y: bool,
    pub invert_right_y: bool,
    pub vibration: bool,
    pub turbo_a: bool,
    pub turbo_b: bool,
    pub turbo_hz: u32,
    pub sensitivity: f32,
}

impl Default for InputOptions {
    fn default() -> Self {
        Self {
            poll_hz: 120,
            deadzone: 0.10,
            swap_ab: false,
            swap_xy: false,
            invert_left_y: false,
            invert_right_y: false,
            vibration: true,
            turbo_a: false,
            turbo_b: false,
            turbo_hz: 8,
            sensitivity: 1.0,
        }
    }
}

/// Optional local accessibility / rapid-fire transforms.
/// No memory modification, online bypass or Xbox changes.
pub fn apply_tweaks(input: PadInput, options: &InputOptions, now_secs: f64) -> PadInput {
    let sensitivity = options.sensitivity.clamp(0.5, 1.5);
    let scale = |s: i16| -> i16 {
        ((s as f64 * sensitivity as f64).round() as i32).clamp(-32767, 32767) as i16
    };
    let mut buttons = input.buttons;
    let rate = options.turbo_hz.clamp(2, 15) as f64;
    // Half-period toggle at `rate` Hz.
    let on = ((now_secs * rate * 2.0) as i64).rem_euclid(2) == 0;
    if !on {
        if options.turbo_a {
            buttons &= !(1 << sdl_button::A);
        }
        if options.turbo_b {
            buttons &= !(1 << sdl_button::B);
        }
    }
    PadInput {
        lx: scale(input.lx),
        ly: scale(input.ly),
        rx: scale(input.rx),
        ry: scale(input.ry),
        lt: input.lt,
        rt: input.rt,
        buttons,
    }
}

/// Radial deadzone with rescaling, so full deflection still reaches the edge.
pub fn filter_stick(x: i16, y: i16, deadzone: f32) -> (i16, i16) {
    let nx = (x as f64 / 32767.0).max(-1.0);
    let ny = (y as f64 / 32767.0).max(-1.0);
    let length = (nx * nx + ny * ny).sqrt();
    let dz = deadzone.clamp(0.0, 0.35) as f64;
    if length <= dz {
        return (0, 0);
    }
    let magnitude = ((length - dz) / (1.0 - dz)).min(1.0);
    (
        (nx / length * magnitude * 32767.0).round() as i16,
        (ny / length * magnitude * 32767.0).round() as i16,
    )
}

fn set_bit(p: &mut [u8], index: usize, bit: u8, pressed: bool) {
    if pressed {
        p[index] |= 1 << bit;
    }
}

/// Writes one 25-byte controller slot into the packet.
pub fn write_pad(packet: &mut [u8], slot: usize, input: PadInput, options: &InputOptions) {
    let start = slot * SLOT_SIZE;
    let target = &mut packet[start..start + SLOT_SIZE];
    target.fill(0);
    target[0] = MAGIC_INPUT;
    let (lx, ly) = filter_stick(input.lx, input.ly, options.deadzone);
    let (rx, ry) = filter_stick(input.rx, input.ry, options.deadzone);
    let ly = if options.invert_left_y {
        -(ly as i32) as i16
    } else {
        ly
    };
    let ry = if options.invert_right_y {
        -(ry as i32) as i16
    } else {
        ry
    };
    target[1..3].copy_from_slice(&lx.to_le_bytes());
    target[3..5].copy_from_slice(&ly.to_le_bytes());
    target[5..7].copy_from_slice(&rx.to_le_bytes());
    target[7..9].copy_from_slice(&ry.to_le_bytes());
    target[9..11].copy_from_slice(&input.lt.max(0).to_le_bytes());
    target[11..13].copy_from_slice(&input.rt.max(0).to_le_bytes());
    let b = |index: u32| input.pressed(index);
    set_bit(
        target,
        13,
        7,
        b(if options.swap_ab {
            sdl_button::B
        } else {
            sdl_button::A
        }),
    );
    set_bit(
        target,
        13,
        6,
        b(if options.swap_ab {
            sdl_button::A
        } else {
            sdl_button::B
        }),
    );
    set_bit(
        target,
        13,
        5,
        b(if options.swap_xy {
            sdl_button::Y
        } else {
            sdl_button::X
        }),
    );
    set_bit(
        target,
        13,
        4,
        b(if options.swap_xy {
            sdl_button::X
        } else {
            sdl_button::Y
        }),
    );
    set_bit(target, 13, 3, b(sdl_button::LB));
    set_bit(target, 13, 2, b(sdl_button::RB));
    set_bit(target, 13, 1, b(sdl_button::START));
    set_bit(target, 13, 0, b(sdl_button::BACK));
    set_bit(target, 14, 6, b(sdl_button::L_STICK));
    set_bit(target, 14, 5, b(sdl_button::R_STICK));
    set_bit(target, 14, 4, b(sdl_button::DPAD_UP));
    set_bit(target, 14, 3, b(sdl_button::DPAD_DOWN));
    set_bit(target, 14, 2, b(sdl_button::DPAD_LEFT));
    set_bit(target, 14, 1, b(sdl_button::DPAD_RIGHT));
    set_bit(target, 14, 0, b(sdl_button::GUIDE));
}

/// A packet with no controllers connected. Slot 0 keeps its magic byte for compatibility.
pub fn neutral_packet() -> [u8; PACKET_SIZE] {
    let mut p = [0u8; PACKET_SIZE];
    p[0] = MAGIC_INPUT;
    p
}

pub fn read_i16(p: &[u8], i: usize) -> i16 {
    i16::from_le_bytes([p[i], p[i + 1]])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axes_triggers_deadzone_and_inversion() {
        let mut p = [0u8; PACKET_SIZE];
        write_pad(
            &mut p,
            0,
            PadInput::new(32767, 0, 0, -32768, 32767, 12345, 0),
            &InputOptions {
                deadzone: 0.0,
                ..Default::default()
            },
        );
        assert_eq!(read_i16(&p, 1), 32767);
        assert_eq!(read_i16(&p, 7), -32767);
        assert_eq!(read_i16(&p, 9), 32767);
        assert_eq!(read_i16(&p, 11), 12345);

        write_pad(
            &mut p,
            0,
            PadInput::new(1000, 1000, 0, 0, 0, 0, 0),
            &InputOptions {
                deadzone: 0.1,
                ..Default::default()
            },
        );
        assert_eq!(read_i16(&p, 1), 0);
        assert_eq!(read_i16(&p, 3), 0);

        write_pad(
            &mut p,
            0,
            PadInput::new(0, -20000, 0, 20000, 0, 0, 0),
            &InputOptions {
                deadzone: 0.0,
                invert_left_y: true,
                invert_right_y: true,
                ..Default::default()
            },
        );
        assert_eq!(read_i16(&p, 3), 20000);
        assert_eq!(read_i16(&p, 7), -20000);
    }

    #[test]
    fn sdl_buttons_map_to_xbox_bits() {
        let order = [0, 1, 2, 3, 9, 10, 6, 4, 7, 8, 11, 12, 13, 14, 5];
        let expected: [u8; 15] = [128, 64, 32, 16, 8, 4, 2, 1, 64, 32, 16, 8, 4, 2, 1];
        let mut p = [0u8; PACKET_SIZE];
        for (i, &b) in order.iter().enumerate() {
            write_pad(
                &mut p,
                0,
                PadInput::new(0, 0, 0, 0, 0, 0, 1 << b),
                &InputOptions::default(),
            );
            let (idx, other) = if i < 8 { (13, 14) } else { (14, 13) };
            assert_eq!(p[idx], expected[i], "SDL button {b}");
            assert_eq!(p[other], 0);
        }
        write_pad(
            &mut p,
            0,
            PadInput::new(0, 0, 0, 0, 0, 0, 1 | 4),
            &InputOptions {
                swap_ab: true,
                swap_xy: true,
                ..Default::default()
            },
        );
        assert_eq!(p[13], 64 | 16);
        write_pad(
            &mut p,
            3,
            PadInput::new(0, 0, 0, 0, 0, 0, 1),
            &InputOptions::default(),
        );
        assert_eq!(p[75], 255);
        assert_eq!(p[88], 128);
    }

    #[test]
    fn turbo_and_sensitivity() {
        let rapid = PadInput::new(20000, 0, 0, 0, 0, 0, 1 | 2);
        let opts = InputOptions {
            deadzone: 0.0,
            turbo_a: true,
            turbo_hz: 10,
            sensitivity: 1.5,
            ..Default::default()
        };
        // Half-period is 1 / (2 * 10 Hz) = 50 ms: t=0 on, t=0.07 off.
        let on = apply_tweaks(rapid, &opts, 0.0);
        let off = apply_tweaks(rapid, &opts, 0.07);
        assert!(off.buttons & 1 == 0);
        assert!(off.buttons & 2 != 0);
        assert!(on.buttons & 1 != 0);
        assert_eq!(on.lx, 30000);
        assert_eq!(
            apply_tweaks(rapid, &InputOptions::default(), 0.07).buttons,
            rapid.buttons
        );
    }
}
