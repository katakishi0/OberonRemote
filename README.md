<div align="center">
  <img src="Oberon.Remote.Extended/Assets/oberon-extended.svg" alt="Oberon Remote Extended logo" width="104">
  <h1>Oberon Remote Extended</h1>
  <p><strong>Rust edition — the primary version</strong></p>
  <p>Use a controller connected to your PC to play on Xbox through the Oberon Remote Input app.</p>
  <p>A community fork of <a href="https://github.com/SamsidParty/OberonRemote">Oberon Remote Input</a>.</p>
  <p><a href="https://github.com/katakishi0/OberonRemote/releases"><strong>Download the latest release</strong></a></p>
</div>

---

## What it does

Oberon Remote Extended runs on a Windows or Linux PC and sends controller input to the original **Oberon Remote Input** app on Xbox. The Rust edition keeps the same WebSocket protocol, so it works with the Xbox app without requiring a replacement on the console.

Connect a supported gamepad to your PC, start the Oberon server, then connect the Xbox app to the PC address shown on screen. Both devices must be on the same local network.

## Download and install

Get the current Windows and Linux builds from the **[Releases page](https://github.com/katakishi0/OberonRemote/releases/latest)**.

| Download | Platform | What it includes |
| --- | --- | --- |
| **Oberon Extended Setup** (`.exe`) | Windows x64 | Recommended for most users. Installs the app, adds a Start Menu shortcut, and includes an uninstaller. |
| **Oberon Extended Portable** (`.zip`) | Windows x64 | No installation required. Extract the ZIP and run `Oberon.Extended.exe`. |
| **Oberon Extended Portable** (`.zip`) | Linux x64 | Extract the ZIP and run `oberon-extended`. |

### Connect in a few steps

1. Install or extract the Rust edition on your PC and start **Oberon Extended**.
2. Connect an Xbox, PlayStation, Nintendo Switch Pro, or other supported controller to the PC by USB or Bluetooth.
3. Choose the PC network address that the Xbox can reach, then select **Start server**.
4. Open **Oberon Remote Input** on the Xbox and connect to the address and port shown by Oberon Extended. The default port is `26401`.

Allow Oberon Extended through the Windows firewall on private networks if prompted. Keep the Xbox and PC on the same home network.

## Features

| Feature | Description |
| --- | --- |
| **Rust desktop app** | The primary edition, built with Rust, `eframe`, and `egui`. Available for Windows and Linux x64. |
| **Controller input** | Reads compatible Xbox, PlayStation, Nintendo Switch Pro, and other PC gamepads. On Windows, Xbox capture prefers XInput by default to keep working while minimized; the option can be disabled in Settings. |
| **Live controller display** | Shows digital Xbox, DualSense, and Switch Pro layouts. Sticks and triggers move, and pressed buttons light up. |
| **Vibration test** | Test supported local controllers with short, long, and pulse patterns. |
| **In-game rumble** | Forwards vibration requests from Xbox games to the local controller when the device and driver support force feedback. |
| **Connection and server status** | Shows the selected network address, connected clients, request rate, latency, and live logs. The server can be paused and resumed. |
| **Keyboard and mouse input** | An experimental virtual controller lets you map keyboard keys and mouse input to gamepad actions. It is disabled by default. |
| **Themes and settings** | Includes Xbox, Midnight, Obsidian, Ember, and Frost themes, frosted translucent cards, theme-colored background motion, and contextual setting hints. |
| **English and Portuguese UI** | Switch the application interface between English and Portuguese. |

![Oberon Extended home screen](Oberon.Extended.Rust/docs/screenshots/home.png)

| Controller tester | Settings |
| --- | --- |
| ![Controller tester with digital gamepads](Oberon.Extended.Rust/docs/screenshots/controllers.png) | ![Oberon Extended settings](Oberon.Extended.Rust/docs/screenshots/settings.png) |

### Controller detection

The Rust edition uses `gilrs` for gamepad input and XInput for compatible Xbox controllers on Windows. **Continue controller input in the background** is enabled by default and keeps XInput polling active while the window is minimized or unfocused. Turn it off in Settings to restore automatic backend selection. Other gamepads continue to use `gilrs`, and manually selected backends are respected. LT/RT remain analog triggers and are not treated as LB/RB bumpers.

On Linux, in-game rumble requires a gamepad driver that exposes force feedback. Some Xbox controllers need a driver such as `xpad` or `xpadneo` with force-feedback support.

### Keyboard and mouse input

Open **Experimental** to enable virtual keyboard and mouse input and customize the key mapping. The feature is off by default, so it will not send gamepad commands while you type unless you enable it.

## Troubleshooting

**The Xbox cannot connect:** Confirm that both devices are on the same network, that the PC address is reachable from the Xbox, and that the firewall allows Oberon Extended on private networks.

**The controller does not appear:** Check that the operating system recognizes it, then reconnect it by USB or Bluetooth. On Windows, compatible Xbox controllers use XInput by default; disable background capture in Settings if you need automatic backend selection instead.

**Rumble does not work:** The controller and its driver must support force feedback. On Linux, check that the driver exposes rumble support. Rumble from the Xbox is silenced while the server is paused or when requests stop arriving.

## Build from source

Install the stable Rust toolchain, then run:

```bash
cd Oberon.Extended.Rust
cargo build --locked --release
cargo test --locked
```

The release executable is written to `target/release/oberon-extended` (or `oberon-extended.exe` on Windows). Linux builds require the system development libraries used by the [CI workflow](.github/workflows/oberon-extended-rust.yml).

The [GitHub Actions workflow](.github/workflows/oberon-extended-rust.yml) checks and builds Windows and Linux versions. It creates a Windows installer and portable ZIP plus a Linux portable ZIP. When run against a version tag, it attaches these packages to the matching GitHub Release.

## Earlier C# edition

The earlier Windows Forms edition remains in [`Oberon.Remote.Extended/`](Oberon.Remote.Extended/). The Rust edition is now the primary version for downloads and ongoing development. The original Xbox app source is in [`Oberon/`](Oberon/).

## Credits and license

- **Original project:** [SamsidParty](https://github.com/SamsidParty/OberonRemote) and contributors, including [SamarthMP](https://github.com/SamarthMP).
- **Extended project maintenance:** [katakishi0](https://github.com/katakishi0).
- **Rust edition libraries:** [Rust](https://www.rust-lang.org/), [egui](https://github.com/emilk/egui), and [gilrs](https://gitlab.com/gilrs-project/gilrs).

The original [Oberon license](LICENSE) remains in effect, including its attribution and distribution requirements. Third-party license details are listed in [`Legal/THIRD-PARTY-NOTICES.txt`](Legal/THIRD-PARTY-NOTICES.txt).
