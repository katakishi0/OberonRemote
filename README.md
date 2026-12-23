<div align="center">
  <img src="Oberon.Remote.Extended/Assets/oberon-extended.svg" alt="Oberon Remote Extended logo" width="104">
  <h1>Oberon Remote Extended</h1>
  <p><strong>The Rust desktop edition is the primary version of this community fork.</strong></p>
  <p>Play on Xbox with a controller connected to your Windows or Linux PC.</p>
  <p>
    <a href="https://github.com/katakishi0/OberonRemote/releases/latest"><strong>Download the latest release</strong></a>
    ·
    <a href="https://github.com/SamsidParty/OberonRemote">Original project</a>
  </p>
</div>

---

## At a glance

Oberon Remote Extended sends input from a game controller connected to your PC to the original **Oberon Remote Input** app on your Xbox. The PC app hosts a local WebSocket server; the Xbox app connects to it over your home network. The Rust edition keeps the existing connection protocol, so it works with the Xbox-side app rather than requiring a new console client.

```text
Controller ──USB / Bluetooth──▶ Windows or Linux PC
                                      │
                              Oberon Extended
                              WebSocket server
                                      │  Home LAN · port 26401
                                      ▼
                              Xbox app: Oberon
                              Remote Input
```

Connect the controller to the PC, start the server, then enter the PC address shown in Oberon Remote Input on the Xbox. The console and PC need to be able to reach each other on the same local network.

## Why Rust?

Rust was chosen for the actively developed desktop edition because this app sits at the intersection of hardware input, a network server, and a responsive native UI. The language's ownership model and type system help make shared state and background work explicit, without requiring a garbage collector. That is useful for a small always-running application that polls controllers and handles network events concurrently.

Rust also provides a practical path to Windows and Linux from one codebase. `eframe` and `egui` provide the native desktop shell and immediate-mode UI, while the existing WebSocket protocol remains unchanged. The choice is about maintainability, cross-platform development, and safer systems-level work—not a claim that Rust automatically makes every operation faster.

There are trade-offs: Rust builds can take longer, platform-specific hardware support still depends on operating-system APIs and drivers, and contributors need a Rust toolchain. The earlier C# Windows Forms edition remains in the repository for reference; the Rust app is the primary version for current development and downloads.

## Download and install

Download a prebuilt package from the **[latest GitHub Release](https://github.com/katakishi0/OberonRemote/releases/latest)**.

| Package | Platform | Notes |
| --- | --- | --- |
| **Setup** (`.exe`) | Windows x64 | Installer with a Start Menu shortcut and uninstaller. Recommended for most users. |
| **Portable** (`.zip`) | Windows x64 | Extract the archive and run `Oberon.Extended.exe`. |
| **Portable** (`.zip`) | Linux x64 | Extract the archive and run `oberon-extended`. Your desktop environment must provide the libraries required by the app. |

### Connect to the Xbox

1. Install or extract Oberon Extended on the PC and launch it.
2. Connect a supported controller to the PC over USB or Bluetooth.
3. In Oberon Extended, choose a network address reachable by the Xbox and start the server.
4. Open **Oberon Remote Input** on the Xbox and connect to the PC address and port displayed by the desktop app. The default port is `26401`.

If Windows asks, allow the app through the firewall on private networks. Do not expose the server to the public internet; it is intended for a trusted local network.

## Features

- **Controller input:** reads gamepads exposed by the supported Windows XInput path or by `gilrs`, including many Xbox, PlayStation, Nintendo Switch Pro, and generic controllers. Actual support can depend on the OS, driver, connection mode, and device.
- **Background controller capture:** on Windows, the enabled-by-default option keeps compatible XInput controllers polling while the app is minimized or unfocused. It can be turned off in Settings. LT/RT remain analog triggers rather than being treated as LB/RB buttons.
- **Live controller tester:** animated digital layouts show connected pads, stick and trigger movement, and button presses.
- **Rumble:** test local controllers with built-in patterns and forward supported in-game vibration from Xbox to the PC controller. Force feedback depends on the device and driver.
- **Server and connection status:** view the selected PC address, Xbox client status, controller slots, request rate, latency, uptime, and logs.
- **Quick command palette:** press **Ctrl/Cmd+K** to search pages and common actions, start or stop the server, or copy the connection address. Use the arrow keys and Enter, or select an item with the mouse.
- **Experimental keyboard and mouse input:** optionally map PC keys and mouse input to virtual gamepad actions. This feature is off by default.
- **Themes and visual settings:** Xbox, Midnight, Obsidian, Ember, and Frost themes; configurable card and notification transparency; animated theme-colored backgrounds; and a reduced-motion setting.
- **English and Portuguese UI:** switch the app interface between English and Brazilian Portuguese.

### Screenshots

**Home — server, network address, and connection status**

![Oberon Extended home screen](Oberon.Extended.Rust/docs/screenshots/home.png)

| Controller tester | Settings | Quick command palette |
| --- | --- | --- |
| ![Controller tester with digital gamepads](Oberon.Extended.Rust/docs/screenshots/controllers.png) | ![Oberon Extended settings](Oberon.Extended.Rust/docs/screenshots/settings.png) | ![Quick command palette with searchable actions](Oberon.Extended.Rust/docs/screenshots/command-palette.png) |

More views: [Experimental](Oberon.Extended.Rust/docs/screenshots/experimental.png) · [Help](Oberon.Extended.Rust/docs/screenshots/help.png) · [Logs](Oberon.Extended.Rust/docs/screenshots/logs.png) · [About](Oberon.Extended.Rust/docs/screenshots/about.png).

## Controller notes

The Rust app uses `gilrs` for gamepads supported by that library and uses XInput for compatible Xbox controllers on Windows. Background capture keeps the XInput path active while the window is minimized or unfocused; disable it in Settings if you prefer automatic backend selection. Manually selected backends are respected.

On Linux, the kernel and driver determine which devices and features are available. In-game rumble requires force-feedback support; some Xbox controllers need a driver such as `xpad` or `xpadneo` configured to expose it.

## Keyboard and mouse input

The virtual keyboard and mouse controller is an optional experimental feature. Open **Experimental** to enable it and configure mappings. It is disabled by default, so typing on the PC does not send gamepad input unless you turn it on.

## Troubleshooting

**The Xbox cannot connect.** Check that the Xbox can reach the selected PC address, both devices are on the same reachable network, the desktop server is running, and the firewall permits the app on a private network. If the PC has several network adapters, try selecting the address used by the home LAN.

**The controller does not appear.** Confirm that the operating system recognizes it, reconnect over USB or Bluetooth, and check whether its driver exposes it through XInput or `gilrs`. On Windows, compatible Xbox controllers use XInput by default; the background-capture setting can be changed in Settings.

**Rumble does not work.** The controller and driver must expose force feedback. On Linux, check driver support. Xbox-originated rumble is silenced when the server is paused or when requests stop arriving.

**The Linux app will not start.** Install the runtime libraries required by your distribution and graphics stack. The CI build uses `libudev`, ALSA, X11/XKB, EGL, and Mesa-related packages; package names vary by distribution.

## Build from source

Install the stable Rust toolchain with `rustup`, then from the repository root run:

```bash
cd Oberon.Extended.Rust
cargo build --locked --release
cargo test --locked
```

The executable is written to `target/release/oberon-extended` on Linux or `target/release/oberon-extended.exe` on Windows. Linux development builds require the system libraries for gamepad access, audio, windowing, and graphics used by the [CI workflow](.github/workflows/oberon-extended-rust.yml). On Ubuntu, the workflow installs `libudev-dev`, `libasound2-dev`, X11/XKB development libraries, EGL/Mesa, and Xvfb for its smoke test.

Useful checks before opening a pull request:

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

The [GitHub Actions workflow](.github/workflows/oberon-extended-rust.yml) tests and builds Windows x64 and Linux x64 packages. It produces a Windows installer, a Windows portable ZIP, and a Linux portable ZIP. A version tag triggers the workflow to attach those artifacts to the corresponding GitHub Release.

## Repository layout

- [`Oberon.Extended.Rust/`](Oberon.Extended.Rust/) — primary Rust desktop application.
- [`Oberon.Remote.Extended/`](Oberon.Remote.Extended/) — earlier Windows Forms edition.
- [`Oberon/`](Oberon/) — original Xbox-side project source.
- [`.github/workflows/oberon-extended-rust.yml`](.github/workflows/oberon-extended-rust.yml) — CI, packaging, and release workflow.

## Credits and license

- **Original project:** [SamsidParty](https://github.com/SamsidParty/OberonRemote) and contributors, including [SamarthMP](https://github.com/SamarthMP).
- **Extended project maintenance:** [katakishi0](https://github.com/katakishi0).
- **Rust edition libraries:** [Rust](https://www.rust-lang.org/), [eframe/egui](https://github.com/emilk/egui), and [gilrs](https://gitlab.com/gilrs-project/gilrs).

The original [Oberon license](LICENSE) remains in effect, including its attribution and distribution requirements. Third-party license details are listed in [`Legal/THIRD-PARTY-NOTICES.txt`](Legal/THIRD-PARTY-NOTICES.txt).
