// Hide the console window on Windows release builds. The app is a GUI.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    codeatlas_lib::run();
}
