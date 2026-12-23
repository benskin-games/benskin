//! Entry point for desktop and web.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> bevy::app::AppExit {
    benskin::app::main()
}
