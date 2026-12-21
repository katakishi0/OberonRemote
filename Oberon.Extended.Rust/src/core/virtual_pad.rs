//! Virtual keyboard + mouse controller.
//!
//! Polls Windows virtual keys instead of installing keyboard hooks or injecting input.
//! IMPORTANT: opt-in only. When enabled and armed with F8, desktop keys control the
//! connected Xbox. It is not an Xbox keyboard/mouse driver.
//! On other platforms key polling is unavailable; bindings can still be edited.

use crate::core::protocol::PadInput;

pub const VK_F8: u16 = 0x77;

/// Editable virtual-pad actions: id, Portuguese label, English label, default virtual-key code.
pub struct Action {
    pub id: &'static str,
    pub pt: &'static str,
    pub en: &'static str,
    pub default: u16,
}

pub const ACTIONS: &[Action] = &[
    Action {
        id: "move_up",
        pt: "Mover: cima",
        en: "Move up",
        default: b'W' as u16,
    },
    Action {
        id: "move_down",
        pt: "Mover: baixo",
        en: "Move down",
        default: b'S' as u16,
    },
    Action {
        id: "move_left",
        pt: "Mover: esquerda",
        en: "Move left",
        default: b'A' as u16,
    },
    Action {
        id: "move_right",
        pt: "Mover: direita",
        en: "Move right",
        default: b'D' as u16,
    },
    Action {
        id: "look_up",
        pt: "Olhar: cima",
        en: "Look up",
        default: 0x26,
    },
    Action {
        id: "look_down",
        pt: "Olhar: baixo",
        en: "Look down",
        default: 0x28,
    },
    Action {
        id: "look_left",
        pt: "Olhar: esquerda",
        en: "Look left",
        default: 0x25,
    },
    Action {
        id: "look_right",
        pt: "Olhar: direita",
        en: "Look right",
        default: 0x27,
    },
    Action {
        id: "a",
        pt: "Botão A",
        en: "A button",
        default: b'J' as u16,
    },
    Action {
        id: "b",
        pt: "Botão B",
        en: "B button",
        default: b'K' as u16,
    },
    Action {
        id: "x",
        pt: "Botão X",
        en: "X button",
        default: b'U' as u16,
    },
    Action {
        id: "y",
        pt: "Botão Y",
        en: "Y button",
        default: b'I' as u16,
    },
    Action {
        id: "lb",
        pt: "LB",
        en: "LB",
        default: b'Q' as u16,
    },
    Action {
        id: "rb",
        pt: "RB",
        en: "RB",
        default: b'E' as u16,
    },
    Action {
        id: "lt",
        pt: "Gatilho LT",
        en: "Left trigger",
        default: 0x01,
    },
    Action {
        id: "rt",
        pt: "Gatilho RT",
        en: "Right trigger",
        default: 0x02,
    },
    Action {
        id: "start",
        pt: "Start / Menu",
        en: "Start / Menu",
        default: 0x0D,
    },
    Action {
        id: "back",
        pt: "View / Voltar",
        en: "View / Back",
        default: 0x08,
    },
    Action {
        id: "l_stick",
        pt: "Clique L3",
        en: "Left stick click",
        default: 0x10,
    },
    Action {
        id: "r_stick",
        pt: "Clique R3",
        en: "Right stick click",
        default: 0x11,
    },
    Action {
        id: "guide",
        pt: "Botão central",
        en: "Guide button",
        default: 0x09,
    },
    Action {
        id: "dpad_up",
        pt: "Direcional: cima",
        en: "D-pad up",
        default: b'8' as u16,
    },
    Action {
        id: "dpad_down",
        pt: "Direcional: baixo",
        en: "D-pad down",
        default: b'5' as u16,
    },
    Action {
        id: "dpad_left",
        pt: "Direcional: esquerda",
        en: "D-pad left",
        default: b'4' as u16,
    },
    Action {
        id: "dpad_right",
        pt: "Direcional: direita",
        en: "D-pad right",
        default: b'6' as u16,
    },
];

/// Human-readable name for a Windows virtual-key code.
pub fn key_name(vk: u16) -> String {
    match vk {
        0x01 => "Clique esq.".into(),
        0x02 => "Clique dir.".into(),
        0x04 => "Clique meio".into(),
        0x08 => "Backspace".into(),
        0x09 => "Tab".into(),
        0x0D => "Enter".into(),
        0x10 => "Shift".into(),
        0x11 => "Ctrl".into(),
        0x12 => "Alt".into(),
        0x14 => "Caps".into(),
        0x1B => "Esc".into(),
        0x20 => "Espaço".into(),
        0x21 => "PgUp".into(),
        0x22 => "PgDn".into(),
        0x23 => "End".into(),
        0x24 => "Home".into(),
        0x25 => "←".into(),
        0x26 => "↑".into(),
        0x27 => "→".into(),
        0x28 => "↓".into(),
        0x2D => "Insert".into(),
        0x2E => "Delete".into(),
        0x30..=0x39 => ((b'0' + (vk - 0x30) as u8) as char).to_string(),
        0x41..=0x5A => ((b'A' + (vk - 0x41) as u8) as char).to_string(),
        0x60..=0x69 => format!("Num{}", vk - 0x60),
        0x6A => "Num*".into(),
        0x6B => "Num+".into(),
        0x6D => "Num-".into(),
        0x6E => "Num.".into(),
        0x6F => "Num/".into(),
        0x70..=0x87 => format!("F{}", vk - 0x6F),
        0x90 => "NumLock".into(),
        0xBA => ";".into(),
        0xBB => "=".into(),
        0xBC => ",".into(),
        0xBD => "-".into(),
        0xBE => ".".into(),
        0xBF => "/".into(),
        0xC0 => "`".into(),
        0xDB => "[".into(),
        0xDC => "\\".into(),
        0xDD => "]".into(),
        0xDE => "'".into(),
        other => format!("VK {other:02X}"),
    }
}

/// Converts an egui key name into a Windows virtual-key code (used when rebinding).
pub fn vk_from_key_name(name: &str) -> Option<u16> {
    let vk = match name {
        "ArrowDown" => 0x28,
        "ArrowLeft" => 0x25,
        "ArrowRight" => 0x27,
        "ArrowUp" => 0x26,
        "Escape" => 0x1B,
        "Tab" => 0x09,
        "Backspace" => 0x08,
        "Enter" => 0x0D,
        "Space" => 0x20,
        "Insert" => 0x2D,
        "Delete" => 0x2E,
        "Home" => 0x24,
        "End" => 0x23,
        "PageUp" => 0x21,
        "PageDown" => 0x22,
        "-" => 0xBD,
        "=" => 0xBB,
        "[" => 0xDB,
        "]" => 0xDD,
        "\\" => 0xDC,
        ";" => 0xBA,
        "'" => 0xDE,
        "`" => 0xC0,
        "," => 0xBC,
        "." => 0xBE,
        "/" => 0xBF,
        _ => {
            if let Some(rest) = name.strip_prefix("F") {
                if let Ok(n) = rest.parse::<u16>() {
                    if (1..=24).contains(&n) {
                        return Some(0x6F + n);
                    }
                }
            }
            let chars: Vec<char> = name.chars().collect();
            if chars.len() == 1 {
                let c = chars[0].to_ascii_uppercase();
                if c.is_ascii_alphanumeric() {
                    return Some(c as u16);
                }
            }
            return None;
        }
    };
    Some(vk)
}

pub fn is_assignable(vk: u16) -> bool {
    (1..=254).contains(&vk) && !matches!(vk, VK_F8 | 0x5B | 0x5C | 0x12)
}

pub fn delta_to_axis(delta: i32) -> i16 {
    (delta as i64 * 1800).clamp(-32767, 32767) as i16
}

/// Stateful poller for the armed virtual pad.
#[derive(Default)]
pub struct VirtualPoller {
    previous_f8: bool,
    armed: bool,
    has_cursor: bool,
    last_cursor: (i32, i32),
}

impl VirtualPoller {
    pub fn armed(&self) -> bool {
        self.armed
    }

    pub fn disarm(&mut self) {
        self.armed = false;
        self.has_cursor = false;
    }

    /// Returns true when F8 toggled arming this tick.
    pub fn check_toggle(&mut self) -> bool {
        if !cfg!(windows) {
            return false;
        }
        let pressed = imp::pressed(VK_F8);
        let toggled = pressed && !self.previous_f8;
        self.previous_f8 = pressed;
        if toggled {
            self.armed = !self.armed;
            self.has_cursor = false;
        }
        toggled
    }

    pub fn read(&mut self, keys: &super::settings::KeyMap, pointer: bool) -> PadInput {
        if !self.armed || !cfg!(windows) {
            return PadInput::default();
        }
        let k = |id: &str| keys.get(id);
        let p = |id: &str| imp::pressed(k(id));
        let axis = |neg: bool, pos: bool| -> i16 { ((pos as i32 - neg as i32) * 32767) as i16 };
        let (lx, ly) = (
            axis(p("move_left"), p("move_right")),
            axis(p("move_up"), p("move_down")),
        );
        let (mut rx, mut ry) = (
            axis(p("look_left"), p("look_right")),
            axis(p("look_up"), p("look_down")),
        );
        if pointer {
            if let Some(pos) = imp::cursor_pos() {
                if self.has_cursor {
                    rx = delta_to_axis(pos.0 - self.last_cursor.0);
                    ry = delta_to_axis(pos.1 - self.last_cursor.1);
                }
                self.last_cursor = pos;
                self.has_cursor = true;
            }
        }
        let mut buttons = 0u32;
        let mut bit = |index: u32, id: &str| {
            if p(id) {
                buttons |= 1 << index;
            }
        };
        bit(0, "a");
        bit(1, "b");
        bit(2, "x");
        bit(3, "y");
        bit(4, "back");
        bit(6, "start");
        bit(9, "lb");
        bit(10, "rb");
        bit(11, "dpad_up");
        bit(12, "dpad_down");
        bit(13, "dpad_left");
        bit(14, "dpad_right");
        bit(7, "l_stick");
        bit(8, "r_stick");
        bit(5, "guide");
        let trig = |id: &str| if p(id) { 32767 } else { 0 };
        PadInput::new(lx, ly, rx, ry, trig("lt"), trig("rt"), buttons)
    }
}

#[cfg(windows)]
mod imp {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;

    pub fn pressed(vk: u16) -> bool {
        unsafe { (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0 }
    }

    pub fn cursor_pos() -> Option<(i32, i32)> {
        let mut point = windows_sys::Win32::Foundation::POINT { x: 0, y: 0 };
        unsafe { (GetCursorPos(&mut point) != 0).then_some((point.x, point.y)) }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn pressed(_vk: u16) -> bool {
        false
    }
    pub fn cursor_pos() -> Option<(i32, i32)> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mouse_delta_scaling() {
        assert_eq!(delta_to_axis(1), 1800);
        assert_eq!(delta_to_axis(-1), -1800);
        assert_eq!(delta_to_axis(100), 32767);
    }

    #[test]
    fn reserved_keys() {
        assert!(!is_assignable(VK_F8));
        assert!(!is_assignable(0x5B));
        assert!(is_assignable(0x25));
        assert_eq!(vk_from_key_name("ArrowUp"), Some(0x26));
        assert_eq!(vk_from_key_name("F8"), Some(VK_F8));
        assert_eq!(vk_from_key_name("T"), Some(b'T' as u16));
        assert_eq!(key_name(0x26), "↑");
    }
}
