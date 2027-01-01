// Copyright (c) 2026 Pascal FROMAGER
// SPDX-License-Identifier: Apache-2.0

#![cfg_attr(
    all(windows, not(debug_assertions), not(test)),
    windows_subsystem = "windows"
)]

mod app;
mod engine;
mod language;
mod model;
mod windows;

fn main() -> eframe::Result {
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--check-installation")
    {
        std::process::exit(i32::from(engine::Tools::check_installation().is_err()));
    }
    app::run()
}
