use ed25519_dalek::{SigningKey, VerifyingKey, SignatureError, Signer, Verifier};
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PeerId(Uuid);

impl PeerId {
  pub fn new() -> Self {
    PeerId(Uuid::new_v4())
  }

  pub fn to_string(&self) -> String {
    self.0.to_string()
  }
}

impl fmt::Display for PeerId {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}", self.0)
  }
}

impl Default for PeerId {
  fn default() -> Self {
    Self::new()
  }
}

#[derive(Debug, Clone)]
pub struct Identity {
  signing_key: Option<SigningKey>,
  pub verifying_key: VerifyingKey,
  pub peer_id: PeerId,
  pub display_name: String,
}

impl Identity {
  pub fn new(display_name: String) -> Self {
    let mut seed = [0u8; 32];
    use rand::RngCore;
    OsRng.fill_bytes(&mut seed);

    let signing_key = SigningKey::from_bytes(&seed);
    let verifying_key = signing_key.verifying_key();
    let peer_id = PeerId::new();

    Identity {
      signing_key: Some(signing_key),
      verifying_key,
      peer_id,
      display_name,
    }
  }

  pub fn from_keypair(signing_key: SigningKey, display_name: String) -> Self {
    let verifying_key = signing_key.verifying_key();
    let peer_id = PeerId::new();

    Identity {
      signing_key: Some(signing_key),
      verifying_key,
      peer_id,
      display_name,
    }
  }

  pub fn sign(&self, message: &[u8]) -> Result<Vec<u8>, String> {
    let signing_key = self.signing_key.as_ref().ok_or("No signing key available")?;
    Ok(signing_key.sign(message).to_bytes().to_vec())
  }

  pub fn verify(&self, message: &[u8], signature: &[u8]) -> Result<(), SignatureError> {
    use ed25519_dalek::Signature;
    let sig = Signature::from_bytes(&<[u8; 64]>::try_from(signature)
      .map_err(|_| SignatureError::new())?);
    self.verifying_key.verify(message, &sig)
  }

  pub fn pubkey_hex(&self) -> String {
    hex::encode(self.verifying_key.to_bytes())
  }

  pub fn pubkey_base64(&self) -> String {
    use base64::Engine;
    let engine = base64::engine::general_purpose::STANDARD;
    engine.encode(self.verifying_key.to_bytes())
  }

  pub fn to_json_safe(&self) -> serde_json::Value {
    serde_json::json!({
      "peer_id": self.peer_id.to_string(),
      "display_name": self.display_name,
      "pubkey": self.pubkey_base64(),
    })
  }
}
