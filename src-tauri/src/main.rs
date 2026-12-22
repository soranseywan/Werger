#![cfg_attr(all(windows, feature = "desktop"), windows_subsystem = "windows")]

fn main() {
    #[cfg(feature = "desktop")]
    werger_lib::run();
}
