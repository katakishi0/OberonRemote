# Changelog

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
