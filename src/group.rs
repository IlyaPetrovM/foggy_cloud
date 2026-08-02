use crate::identity::Identity;
use ed25519_dalek::{SigningKey, Signer};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

pub fn generate_signing_key() -> SigningKey {
  let mut seed = [0u8; 32];
  rand::rngs::OsRng.fill_bytes(&mut seed);
  SigningKey::from_bytes(&seed)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Group {
  pub id: String,
  pub group_pubkey: String,
  pub display_name: String,
  pub created_at: u64,
  pub inviter_pubkey: String,
  pub inviter_display_name: String,
  #[serde(skip)]
  group_signing_key: Option<SigningKey>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InviteToken {
  pub token: String,
  pub issued_at: u64,
  pub expires_at: u64,
  pub signature: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QrPayload {
  pub v: u32,
  pub group_id: String,
  pub group_pubkey: String,
  pub invite_token: String,
  pub bootstrap: Vec<String>,
  pub inviter_pubkey: String,
}

impl Group {
  pub fn create(
    creator: &Identity,
    group_name: String,
    group_signing_key: SigningKey,
  ) -> Self {
    let group_id = Uuid::new_v4().to_string();
    let created_at = SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .unwrap_or_default()
      .as_secs();

    let pubkey_b64 = {
      use base64::Engine;
      let engine = base64::engine::general_purpose::STANDARD;
      engine.encode(group_signing_key.verifying_key().to_bytes())
    };
    let group_pubkey = format!("ed25519:{}", pubkey_b64);

    Group {
      id: group_id,
      group_pubkey,
      display_name: group_name,
      created_at,
      inviter_pubkey: creator.pubkey_base64(),
      inviter_display_name: creator.display_name.clone(),
      group_signing_key: Some(group_signing_key),
    }
  }

  pub fn generate_invite_token(&self, ttl_secs: u64) -> Result<InviteToken, String> {
    let issued_at = SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .unwrap_or_default()
      .as_secs();
    let expires_at = issued_at + ttl_secs;

    let token_data = format!("{}:{}", self.id, issued_at);

    let signing_key = self
      .group_signing_key
      .as_ref()
      .ok_or("No group signing key available")?;

    let signature = signing_key.sign(token_data.as_bytes()).to_bytes().to_vec();
    let signature_hex = hex::encode(signature);

    let token_b64 = {
      use base64::Engine;
      let engine = base64::engine::general_purpose::STANDARD;
      engine.encode(&token_data)
    };
    Ok(InviteToken {
      token: token_b64,
      issued_at,
      expires_at,
      signature: signature_hex,
    })
  }

  pub fn to_qr_payload(
    &self,
    invite_token: &InviteToken,
    bootstrap: Vec<String>,
    inviter_pubkey: String,
  ) -> QrPayload {
    QrPayload {
      v: 1,
      group_id: self.id.clone(),
      group_pubkey: self.group_pubkey.clone(),
      invite_token: format!(
        "{}:{}:{}",
        invite_token.token, invite_token.issued_at, invite_token.signature
      ),
      bootstrap,
      inviter_pubkey,
    }
  }

  pub fn to_json_safe(&self) -> serde_json::Value {
    serde_json::json!({
      "id": self.id,
      "group_pubkey": self.group_pubkey,
      "display_name": self.display_name,
      "created_at": self.created_at,
      "inviter_pubkey": self.inviter_pubkey,
      "inviter_display_name": self.inviter_display_name,
    })
  }
}

impl QrPayload {
  pub fn to_json_string(&self) -> Result<String, serde_json::Error> {
    serde_json::to_string(self)
  }

  pub fn from_json_string(json: &str) -> Result<Self, serde_json::Error> {
    serde_json::from_str(json)
  }
}

pub fn generate_qr_image(data: &str) -> Result<Vec<u8>, String> {
  use image::{ImageBuffer, Rgba};
  use qrcode::QrCode;

  let code = QrCode::new(data).map_err(|e| format!("QR generation failed: {}", e))?;

  let size = code.width();
  let pixel_size = 8u32;
  let img_size = (size as u32) * pixel_size;

  let mut imgbuf: ImageBuffer<Rgba<u8>, Vec<u8>> =
    ImageBuffer::new(img_size, img_size);

  let white = Rgba([255, 255, 255, 255]);
  let black = Rgba([0, 0, 0, 255]);

  // Fill with white
  for pixel in imgbuf.pixels_mut() {
    *pixel = white;
  }

  let content = code.render::<char>().quiet_zone(false).build();

  for (y, line) in content.lines().enumerate() {
    for (x, ch) in line.chars().enumerate() {
      if ch == '█' {
        for py in 0..pixel_size {
          for px in 0..pixel_size {
            let img_x = (x as u32) * pixel_size + px;
            let img_y = (y as u32) * pixel_size + py;
            if img_x < img_size && img_y < img_size {
              imgbuf.put_pixel(img_x, img_y, black);
            }
          }
        }
      }
    }
  }

  let mut buffer = Vec::new();
  imgbuf
    .write_to(&mut std::io::Cursor::new(&mut buffer), image::ImageFormat::Png)
    .map_err(|e| format!("Image encoding failed: {}", e))?;

  Ok(buffer)
}
