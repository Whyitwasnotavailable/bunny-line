use wasm_bindgen::prelude::*;
use bunny_line_core::verify_signature as core_verify;

#[wasm_bindgen]
pub fn verify_signature(
    channel_secret: &str,
    body: &[u8],
    signature: &str,
) -> bool {
    core_verify(channel_secret, body, signature)
}
