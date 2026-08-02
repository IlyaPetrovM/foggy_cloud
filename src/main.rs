#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod identity;
mod group;
mod logger;

fn main() {
  if let Err(e) = logger::init_logger() {
    eprintln!("Failed to initialize logger: {}", e);
  }

  log::info!("═════════════════════════════════════════════════════");
  log::info!("Foggy Cloud v0.1.3 [{}:{}] START", file!(), line!());
  log::info!("═════════════════════════════════════════════════════");
  log::info!("Available commands: create_group, join_group, generate_qr, get_group_info, get_albums, noop");

  let app_state = commands::AppState {
    identity: std::sync::Mutex::new(None),
    group: std::sync::Mutex::new(None),
  };

  log::info!("[main:{}] AppState initialized", line!());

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
    .run(|_app, event| {
      match event {
        tauri::RunEvent::Ready => {
          log::info!("[main:{}] Ready event | window available [{}:{}]",
            line!(), file!(), line!());
        }
        tauri::RunEvent::ExitRequested { .. } => {
          log::info!("[main:{}] Exit requested [{}:{}]",
            line!(), file!(), line!());
        }
        _ => {}
      }
    });

  log::info!("[main:{}] Application SHUTDOWN", line!());
}
