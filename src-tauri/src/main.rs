// Mencegah jendela konsol muncul di Windows pada versi rilis.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    cilukba_lib::run()
}
