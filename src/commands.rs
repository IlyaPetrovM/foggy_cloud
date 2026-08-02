use crate::group::{generate_qr_image, generate_signing_key, Group, QrPayload};
use crate::identity::Identity;
use log::{info, warn, error};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

#[derive(Serialize)]
pub struct CommandResponse<T: Serialize> {
  pub status: String,
  pub data: Option<T>,
  pub error: Option<String>,
}

impl<T: Serialize> CommandResponse<T> {
  pub fn ok(data: T) -> Self {
    CommandResponse {
      status: "ok".to_string(),
      data: Some(data),
      error: None,
    }
  }
}

fn error_response<T: Serialize>(message: String) -> CommandResponse<T> {
  CommandResponse {
    status: "error".to_string(),
    data: None,
    error: Some(message),
  }
}

#[derive(Serialize)]
pub struct NoData {}

#[derive(Serialize, Clone)]
pub struct GroupInfo {
  pub group_id: String,
  pub group_name: String,
  pub peer_id: String,
  pub display_name: String,
  pub pubkey: String,
  pub created_at: u64,
}

pub struct AppState {
  pub identity: Mutex<Option<Identity>>,
  pub group: Mutex<Option<Group>>,
}

#[derive(Deserialize)]
pub struct CreateGroupRequest {
  pub display_name: String,
  pub group_name: String,
}

#[derive(Deserialize)]
pub struct JoinGroupRequest {
  pub qr_json: String,
  pub display_name: String,
}

#[derive(Serialize)]
pub struct QrCodeResponse {
  pub image_png_base64: String,
}

#[tauri::command]
pub fn noop() -> CommandResponse<NoData> {
  info!("noop() called");
  CommandResponse {
    status: "ok".to_string(),
    data: Some(NoData {}),
    error: None,
  }
}

#[tauri::command]
pub fn create_group(
  req: CreateGroupRequest,
  state: tauri::State<'_, AppState>,
) -> CommandResponse<GroupInfo> {
  info!("create_group() called | group_name: '{}', display_name: '{}'", req.group_name, req.display_name);

  let identity = Identity::new(req.display_name.clone());
  let group_signing_key = generate_signing_key();
  let group = Group::create(&identity, req.group_name.clone(), group_signing_key);

  let response = GroupInfo {
    group_id: group.id.clone(),
    group_name: group.display_name.clone(),
    peer_id: identity.peer_id.to_string(),
    display_name: identity.display_name.clone(),
    pubkey: identity.pubkey_base64(),
    created_at: group.created_at,
  };

  info!("Group created successfully: {} (peer_id: {})", req.group_name, identity.peer_id);

  *state.identity.lock().unwrap() = Some(identity);
  *state.group.lock().unwrap() = Some(group);

  CommandResponse::ok(response)
}

#[tauri::command]
pub fn join_group(
  req: JoinGroupRequest,
  state: tauri::State<'_, AppState>,
) -> CommandResponse<GroupInfo> {
  info!("Joining group with QR payload");

  let payload: QrPayload = match serde_json::from_str(&req.qr_json) {
    Ok(p) => p,
    Err(e) => {
      error!("Failed to parse QR JSON: {}", e);
      return error_response::<GroupInfo>(format!("Invalid QR JSON: {}", e));
    }
  };

  let identity = Identity::new(req.display_name);
  let peer_id = identity.peer_id;

  info!("Joined group {} as peer {}", payload.group_id, peer_id);

  // Stub: In Stage 3, we'd validate the signature here
  let mut group = Group::create(&identity, payload.group_id.clone(), generate_signing_key());
  group.id = payload.group_id;
  group.group_pubkey = payload.group_pubkey;
  group.inviter_pubkey = payload.inviter_pubkey;

  let response = GroupInfo {
    group_id: group.id.clone(),
    group_name: group.display_name.clone(),
    peer_id: peer_id.to_string(),
    display_name: identity.display_name.clone(),
    pubkey: identity.pubkey_base64(),
    created_at: group.created_at,
  };

  *state.identity.lock().unwrap() = Some(identity);
  *state.group.lock().unwrap() = Some(group);

  CommandResponse::ok(response)
}

#[tauri::command]
pub fn generate_qr(
  state: tauri::State<'_, AppState>,
) -> CommandResponse<QrCodeResponse> {
  info!("Generating QR code");

  let identity_lock = state.identity.lock().unwrap();
  let group_lock = state.group.lock().unwrap();

  let identity = match identity_lock.as_ref() {
    Some(i) => i,
    None => {
      warn!("Cannot generate QR: no identity");
      return error_response::<QrCodeResponse>("No identity created yet".to_string());
    }
  };

  let group = match group_lock.as_ref() {
    Some(g) => g,
    None => {
      warn!("Cannot generate QR: no group");
      return error_response::<QrCodeResponse>("No group created yet".to_string());
    }
  };

  let invite_token = match group.generate_invite_token(86400) {
    // 1 day TTL
    Ok(t) => t,
    Err(e) => {
      error!("Failed to generate invite token: {}", e);
      return error_response::<QrCodeResponse>(e);
    }
  };

  let payload = group.to_qr_payload(
    &invite_token,
    vec!["127.0.0.1:9999".to_string()],
    identity.pubkey_base64(),
  );

  let payload_json = match payload.to_json_string() {
    Ok(j) => j,
    Err(e) => {
      error!("Failed to serialize QR payload: {}", e);
      return error_response::<QrCodeResponse>(format!("Failed to serialize QR payload: {}", e));
    }
  };

  let png_bytes = match generate_qr_image(&payload_json) {
    Ok(b) => b,
    Err(e) => {
      error!("Failed to generate QR image: {}", e);
      return error_response::<QrCodeResponse>(e);
    }
  };

  let image_base64 = {
    use base64::Engine;
    let engine = base64::engine::general_purpose::STANDARD;
    engine.encode(&png_bytes)
  };

  info!("QR code generated successfully ({}B)", png_bytes.len());

  CommandResponse::ok(QrCodeResponse {
    image_png_base64: image_base64,
  })
}

#[tauri::command]
pub fn get_group_info(state: tauri::State<'_, AppState>) -> CommandResponse<GroupInfo> {
  let identity_lock = state.identity.lock().unwrap();
  let group_lock = state.group.lock().unwrap();

  let identity = match identity_lock.as_ref() {
    Some(i) => i,
    None => {
      warn!("get_group_info: no identity");
      return error_response::<GroupInfo>("No identity created yet".to_string());
    }
  };

  let group = match group_lock.as_ref() {
    Some(g) => g,
    None => {
      warn!("get_group_info: no group");
      return error_response::<GroupInfo>("No group created yet".to_string());
    }
  };

  info!("Fetching group info: {}", group.id);

  CommandResponse::ok(GroupInfo {
    group_id: group.id.clone(),
    group_name: group.display_name.clone(),
    peer_id: identity.peer_id.to_string(),
    display_name: identity.display_name.clone(),
    pubkey: identity.pubkey_base64(),
    created_at: group.created_at,
  })
}

#[tauri::command]
pub fn get_albums() -> CommandResponse<Vec<String>> {
  CommandResponse::ok(vec![])
}
