#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod identity;
mod group;
mod logger;

fn main() {
  if let Err(e) = logger::init_logger() {
    eprintln!("Failed to initialize logger: {}", e);
  }

  log::info!("[{}:{}] Foggy Cloud v0.1.4 START", file!(), line!());

  let app_state = commands::AppState {
    identity: std::sync::Mutex::new(None),
    group: std::sync::Mutex::new(None),
  };

  log::info!("[{}:{}] AppState initialized", file!(), line!());

  tauri::Builder::default()
    .manage(app_state)
    .invoke_handler(tauri::generate_handler![
      commands::noop,
      commands::create_group,
      commands::join_group,
      commands::get_albums,
    ])
    .build(tauri::generate_context!())
    .expect("error while building tauri application")
    .run(|_app, event| {
      match event {
        tauri::RunEvent::Ready => {
          log::info!("[{}:{}] Ready event | window available",
            file!(), line!());
        }
        tauri::RunEvent::ExitRequested { .. } => {
          log::info!("[{}:{}] Exit requested",
            file!(), line!());
        }
        _ => {}
      }
    });

  log::info!("[{}:{}] Application SHUTDOWN", file!(), line!());
}
