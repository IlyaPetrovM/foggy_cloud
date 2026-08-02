#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

fn main() {
  tauri::Builder::default()
    .invoke_handler(tauri::generate_handler![
      commands::noop,
      commands::create_group,
      commands::join_group,
      commands::get_albums,
    ])
    .build(tauri::generate_context!())
    .expect("error while building tauri application")
    .run(|_, _| {});
}
