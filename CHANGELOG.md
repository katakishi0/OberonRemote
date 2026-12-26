# Changelog

## [1.4.0] - 2026-12-26

### Added
- Added a dedicated Network page for the listening port, network interface, server status and startup controls; Home → Advanced links to the page.
- Added clickable information popovers for technical settings and a Recommended profile that preserves visual and accessibility preferences.
- Added an independent background-animation toggle and bounded periodic animation phases for long-running sessions.
- Added stable-release automatic updates for Linux and Windows x64, with semantic-version checks, cancellation and SHA-256 digest validation before staging the executable.

### Improved
- The updater ignores draft and prerelease releases, extracts only the compatible portable executable, and does not request elevated privileges.
- Animation controls continue to respect reduced-motion preferences.

### Validation
- 23 unit tests and 8 protocol integration tests pass; formatting, strict Clippy, Linux x64 and Windows x64 release builds passed locally.
- The `v1.4.0` tag triggers GitHub Actions validation and packaging for Linux x64 and Windows x64.

## [1.3.0] - 2026-12-24

### Added
- Five selectable background styles: Ambient, PS3 XMB-inspired waves, Orbits, Particles, and Static, with a preview in Settings.
- Optional “Minimize instead of close” behavior. When enabled, closing the window minimizes it while the app and server keep running.
- Visual previews for the background variants, simplified Home, Advanced details, and Settings.

### Changed
- Simplified Home for first-time users: the connection address stays easy to find and copy, while technical server details move under “Advanced”.
- Expanding or collapsing “Advanced” only changes what is displayed; it does not start, stop, or reconfigure the server. The existing automatic server startup remains enabled by default.
- All background styles respect the reduced-motion preference; Static does not animate.

### Validation
- `cargo fmt --all -- --check`, strict Clippy, 17 unit tests, 8 protocol integration tests, and a local Linux release build pass.
- The v1.3.0 tag triggers GitHub Actions to validate and package Linux x64 and Windows x64 builds.

## [1.2.1] - 2026-12-23

### Added
- A searchable command palette opened with `Ctrl+K` on Windows/Linux or `Cmd+K` on macOS. It navigates pages, starts or stops the server, and copies the connection address.
- User-adjustable transparency for cards and notifications, with live preview and saved preferences.

### Changed
- Refined page transitions, navigation feedback, dialogs, and notifications. The reduced-motion setting continues to suppress decorative movement and shorten transitions.
- Expanded the English README with setup and troubleshooting guidance, architecture notes, screenshots, and an explanation of why Rust was selected, including its trade-offs.

### Fixed
- Improved readability and consistency of translucent surfaces while keeping controls and foreground content legible.

### Validation
- Rust formatting, strict Clippy, 16 unit tests, and 8 protocol integration tests pass.
- Linux ARM64 and Windows x64 GNU release builds pass locally; the tag-triggered GitHub Actions workflow builds and smoke-tests Linux x64 and Windows x64 packages.

## [1.2.0] - 2026-12-22

### Improved
- Added frosted, translucent card surfaces across the main interface while keeping controls and text crisp.
- Added slow, theme-colored luminous forms to the animated background and recolored the E mark to match the active accent; reduced-motion mode keeps the background still.
- Added bilingual, keyboard-focusable information hints for technical controller settings, including deadzone, sensitivity and poll rate.
- Increased spacing between help icons and copy, improved the activity chart spacing, and reviewed visible Portuguese and English copy.
- Simplified the server-started toast: it no longer repeats the `ws://` address, which remains available on Home.

## [1.1.0] - 2026-12-22

### Added
- Added **Continue controller input in the background** for Windows. It is enabled by default, saved in settings, and can be turned off to restore automatic backend selection.
- Prefer XInput for Xbox controllers while background capture is enabled, without creating duplicate controller entries; other gamepads continue through `gilrs`, and manually selected backends remain respected.

### Fixed
- Corrected `gilrs` trigger mapping so LT/RT report analog trigger values and do not activate the LB/RB bumper bits.
- Separated the sidebar server card and uptime from the PT/EN language selector and version label; navigation items compact at shorter heights.

### Improved
- Made the Xbox Green background glow more visible with slightly broader motion while preserving the existing **Reduce motion** behavior.

### Scope
- Network diagnostics and packet-loss options are not part of this release.
