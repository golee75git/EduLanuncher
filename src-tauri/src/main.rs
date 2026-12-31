// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if edulauncher_lib::run_helper() {
        return;
    }
    edulauncher_lib::run()
}
