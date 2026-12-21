#![allow(clippy::too_many_arguments)]
//! Oberon Remote Extended - Rust edition (library part).
//!
//! Exposes the core engine (protocol, WebSocket server, input, settings) and the
//! UI/app layers so integration tests can drive the real server end-to-end.

#[cfg(not(target_arch = "wasm32"))]
pub mod app;
pub mod core;
pub mod ui;
