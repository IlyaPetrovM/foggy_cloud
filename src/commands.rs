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
  info!("[noop:{}] Test command invoked", line!());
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
  info!("[create_group:{}] ▶ STARTED | group_name='{}' | display_name='{}'",
    line!(), req.group_name, req.display_name);

  let identity = Identity::new(req.display_name.clone());
  let peer_id_str = identity.peer_id.to_string();
  info!("[create_group:{}] Generated new identity | peer_id={}", line!(), peer_id_str);

  let group_signing_key = generate_signing_key();
  let group = Group::create(&identity, req.group_name.clone(), group_signing_key);
  let group_id = group.id.clone();
  info!("[create_group:{}] Generated signing key and group | group_id={}", line!(), group_id);

  let response = GroupInfo {
    group_id: group.id.clone(),
    group_name: group.display_name.clone(),
    peer_id: peer_id_str.clone(),
    display_name: identity.display_name.clone(),
    pubkey: identity.pubkey_base64(),
    created_at: group.created_at,
  };

  *state.identity.lock().unwrap() = Some(identity);
  *state.group.lock().unwrap() = Some(group);

  info!("[create_group:{}] ✓ COMPLETE | group='{}' | peer={} | pubkey_len={}",
    line!(), req.group_name, peer_id_str, response.pubkey.len());

  CommandResponse::ok(response)
}

#[tauri::command]
pub fn join_group(
  req: JoinGroupRequest,
  state: tauri::State<'_, AppState>,
) -> CommandResponse<GroupInfo> {
  info!("[join_group:{}] ▶ STARTED | display_name='{}' | qr_len={}",
    line!(), req.display_name, req.qr_json.len());

  let payload: QrPayload = match serde_json::from_str(&req.qr_json) {
    Ok(p) => p,
    Err(e) => {
      error!("[join_group:{}] ✗ QR parse failed: {}", line!(), e);
      return error_response::<GroupInfo>(format!("Invalid QR JSON: {}", e));
    }
  };

  info!("[join_group:{}] QR parsed | group_id={}", line!(), payload.group_id);

  let identity = Identity::new(req.display_name);
  let peer_id = identity.peer_id;

  info!("[join_group:{}] New identity created | peer_id={}", line!(), peer_id);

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

  info!("[join_group:{}] ✓ COMPLETE | peer={} | group={}",
    line!(), peer_id, response.group_id);

  CommandResponse::ok(response)
}

#[tauri::command]
pub fn generate_qr(
  state: tauri::State<'_, AppState>,
) -> CommandResponse<QrCodeResponse> {
  info!("[generate_qr:{}] ▶ STARTED", line!());

  let identity_lock = state.identity.lock().unwrap();
  let group_lock = state.group.lock().unwrap();

  let identity = match identity_lock.as_ref() {
    Some(i) => i,
    None => {
      warn!("[generate_qr:{}] ✗ No identity in state", line!());
      return error_response::<QrCodeResponse>("No identity created yet".to_string());
    }
  };

  let group = match group_lock.as_ref() {
    Some(g) => g,
    None => {
      warn!("[generate_qr:{}] ✗ No group in state", line!());
      return error_response::<QrCodeResponse>("No group created yet".to_string());
    }
  };

  info!("[generate_qr:{}] Generating invite token (TTL=86400s)", line!());

  let invite_token = match group.generate_invite_token(86400) {
    Ok(t) => t,
    Err(e) => {
      error!("[generate_qr:{}] ✗ Token generation failed: {}", line!(), e);
      return error_response::<QrCodeResponse>(e);
    }
  };

  let payload = group.to_qr_payload(
    &invite_token,
    vec!["127.0.0.1:9999".to_string()],
    identity.pubkey_base64(),
  );

  info!("[generate_qr:{}] Serializing payload to JSON", line!());

  let payload_json = match payload.to_json_string() {
    Ok(j) => j,
    Err(e) => {
      error!("[generate_qr:{}] ✗ JSON serialization failed: {}", line!(), e);
      return error_response::<QrCodeResponse>(format!("Failed to serialize QR payload: {}", e));
    }
  };

  info!("[generate_qr:{}] Encoding JSON to QR PNG | json_len={}", line!(), payload_json.len());

  let png_bytes = match generate_qr_image(&payload_json) {
    Ok(b) => b,
    Err(e) => {
      error!("[generate_qr:{}] ✗ QR image generation failed: {}", line!(), e);
      return error_response::<QrCodeResponse>(e);
    }
  };

  info!("[generate_qr:{}] PNG generated | size={}B", line!(), png_bytes.len());

  let image_base64 = {
    use base64::Engine;
    let engine = base64::engine::general_purpose::STANDARD;
    engine.encode(&png_bytes)
  };

  info!("[generate_qr:{}] ✓ COMPLETE | base64_len={}", line!(), image_base64.len());

  CommandResponse::ok(QrCodeResponse {
    image_png_base64: image_base64,
  })
}

#[tauri::command]
pub fn get_group_info(state: tauri::State<'_, AppState>) -> CommandResponse<GroupInfo> {
  info!("[get_group_info:{}] ▶ STARTED", line!());

  let identity_lock = state.identity.lock().unwrap();
  let group_lock = state.group.lock().unwrap();

  let identity = match identity_lock.as_ref() {
    Some(i) => i,
    None => {
      warn!("[get_group_info:{}] ✗ No identity in state", line!());
      return error_response::<GroupInfo>("No identity created yet".to_string());
    }
  };

  let group = match group_lock.as_ref() {
    Some(g) => g,
    None => {
      warn!("[get_group_info:{}] ✗ No group in state", line!());
      return error_response::<GroupInfo>("No group created yet".to_string());
    }
  };

  info!("[get_group_info:{}] ✓ COMPLETE | group_id={} | peer={} | created_at={}",
    line!(), group.id, identity.peer_id, group.created_at);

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
  info!("[get_albums:{}] ▶ STARTED", line!());
  info!("[get_albums:{}] ✓ COMPLETE | albums_count=0 (stub)", line!());
  CommandResponse::ok(vec![])
}
