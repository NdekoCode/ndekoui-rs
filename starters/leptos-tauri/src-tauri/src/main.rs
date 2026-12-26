// NOTE: keeps a release build on Windows from opening a console window as well.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    leptos_tauri_lib::run();
}
