//! PADD 77 - lo stesso gioco con il tema "Neon Noir", con la feature `padd77`.
//!
//! Il codice è tutto in main.rs (e nei suoi moduli): qui solo gli attributi della radice del crate.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

include!("main.rs");
