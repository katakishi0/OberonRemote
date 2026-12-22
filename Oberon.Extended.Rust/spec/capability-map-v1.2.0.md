# Capability Map: Oberon Extended Rust v1.2.0

**Status:** five approved modules implemented locally and validated on 2026-12-22; the user authorized the v1.2.0 GitHub release. The tag-triggered workflow builds and attaches Linux and Windows packages.

| Module id | Responsibility | Depends on | Status |
|---|---|---|---|
| `help-layout-copy` | Fix icon/text spacing in Help, separate crowded Xbox activity/stat labels, and proofread visible Portuguese/English copy. | — | Implemented; visual review passed |
| `glass-surfaces` | Give cards and panels (for example controller slots, Get Started, Log, Help and activity) a consistent frosted/translucent look while keeping text and controls crisp and readable. | — | Implemented with approved alpha approximation |
| `theme-motion-identity` | Add tasteful ambient background motion/visual variations, respect Reduce motion, and recolor the E mark to follow the selected theme. | — | Implemented; five themes and reduced-motion canvas checked |
| `settings-explainers` | Add concise PT/EN info affordances/tooltips for technical options such as deadzone, poll rate and sensitivity, plus other settings that need explanation. | — | Implemented; hover and keyboard focus supported |
| `toast-notification` | Simplify server-start notification content and visual treatment so the raw `ws://` address and progress accent do not crowd the title. | — | Implemented; centered toast screenshot reviewed |

## Working assumptions

- “Blur” means a subtle frosted-glass treatment behind card surfaces, not blurred text, icons, inputs or controller illustrations. The current egui renderer uses the approved translucent approximation (alpha, thematic tint, border and shadow); no new dependency was added.
- The phrase “XNB” is unclear. The implemented interpretation for `theme-motion-identity` is animated ambient shapes/glows (for example soft orbs/ribbons) with restrained theme-specific palettes, not a moving logo animation.
- Tooltips are available through mouse hover and keyboard focus, in both Portuguese and English; accessible descriptions are attached to the info controls.
- The already-published v1.1.0 remains unchanged. The user has explicitly authorized publishing this v1.2.0 implementation.

## Validation summary

`cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` (12 unit tests and 8 integration tests), release builds for Linux and `x86_64-pc-windows-gnu`, and `git diff --check` all passed.
