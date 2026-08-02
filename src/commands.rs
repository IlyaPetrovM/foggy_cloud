use serde::Serialize;

#[derive(Serialize)]
pub struct CommandResponse {
  pub status: String,
}

#[tauri::command]
pub fn noop() -> CommandResponse {
  CommandResponse {
    status: "ok".to_string(),
  }
}

// Stubs for Stage 2+
#[tauri::command]
pub fn create_group() -> CommandResponse {
  CommandResponse {
    status: "not_implemented".to_string(),
  }
}

#[tauri::command]
pub fn join_group() -> CommandResponse {
  CommandResponse {
    status: "not_implemented".to_string(),
  }
}

#[tauri::command]
pub fn get_albums() -> CommandResponse {
  CommandResponse {
    status: "not_implemented".to_string(),
  }
}
