pub mod codec;
pub mod config;
pub mod error;
pub mod modbus;
pub mod registers;
pub mod value;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    registers::validate().expect("Registertabelle ungültig");
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|_app, _args, _cwd| {}))
        .plugin(tauri_plugin_log::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
