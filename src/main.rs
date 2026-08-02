#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod identity;
mod group;
mod logger;

fn main() {
  if let Err(e) = logger::init_logger() {
    eprintln!("Failed to initialize logger: {}", e);
  }
  let app_state = commands::AppState {
    identity: std::sync::Mutex::new(None),
    group: std::sync::Mutex::new(None),
  };

  tauri::Builder::default()
    .manage(app_state)
    .invoke_handler(tauri::generate_handler![
      commands::noop,
      commands::create_group,
      commands::join_group,
      commands::generate_qr,
      commands::get_group_info,
      commands::get_albums,
    ])
    .build(tauri::generate_context!())
    .expect("error while building tauri application")
    .run(|_, _| {});
}
