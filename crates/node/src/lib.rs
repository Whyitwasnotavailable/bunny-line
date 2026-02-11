use base64::{Engine as _};
use hmac::{Hmac, Mac};
use napi::bindgen_prelude::*;
use napi_derive::napi;
use sha2::Sha256;
use subtle::ConstantTimeEq;
use base64::engine::general_purpose::STANDARD;

type HmacSha256 = Hmac<Sha256>;

fn verify_core(channel_secret: &str, body: &[u8], signature: &str) -> bool {
  let mut mac = match HmacSha256::new_from_slice(channel_secret.as_bytes()) {
    Ok(m) => m,
    Err(_) => return false,
  };

  mac.update(body);

  let expected = mac.finalize().into_bytes();

  let decoded = match STANDARD.decode(signature) {
    Ok(v) => v,
    Err(_) => return false,
  };

  if expected.len() != decoded.len() {
    return false;
  }

  bool::from(expected.ct_eq(&decoded))
}

#[napi(js_name = "verifySignature")]
pub fn verify_signature(channel_secret: String, body: Buffer, signature: String) -> bool {
  verify_core(&channel_secret, body.as_ref(), &signature)
}

#[napi(js_name = "verifyAndParseJson")]
pub fn verify_and_parse_json(
  channel_secret: String,
  body: Buffer,
  signature: String,
) -> Result<String> {
  if !verify_core(&channel_secret, body.as_ref(), &signature) {
    return Err(Error::from_reason("invalid signature"));
  }

  // parse ใน Rust แล้ว serialize กลับ string
  // (ถ้าคุณอยากเร็วสุดในฝั่ง Node: ให้ JS parse เอง)
  let v: serde_json::Value =
    serde_json::from_slice(body.as_ref()).map_err(|_| Error::from_reason("invalid json"))?;

  serde_json::to_string(&v).map_err(|_| Error::from_reason("serialization error"))
}
