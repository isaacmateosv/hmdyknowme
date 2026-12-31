// Evita la consola extra en Windows
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    cuanto_me_conoces_lib::run()
}
