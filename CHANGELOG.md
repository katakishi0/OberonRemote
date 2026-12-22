# Changelog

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
