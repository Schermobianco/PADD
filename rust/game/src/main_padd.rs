//! PADD - versione nativa Rust (Windows, Linux, Raspberry Pi).
//!
//! Il codice è tutto in main.rs (e nei suoi moduli): qui solo gli attributi della radice del crate.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

include!("main.rs");
