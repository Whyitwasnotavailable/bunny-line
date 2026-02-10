use hmac::{Hmac, Mac};
use sha2::Sha256;
use base64::{engine::general_purpose, Engine as _};
use subtle::ConstantTimeEq;

type HmacSha256 = Hmac<Sha256>;

/// Verify LINE webhook signature (X-Line-Signature)
///
/// - channel_secret: LINE channel secret
/// - body: raw request body (bytes)
/// - signature: header value from `x-line-signature`
pub fn verify_signature(channel_secret: &str, body: &[u8], signature: &str,) -> bool {
    let mut mac = HmacSha256::new_from_slice(channel_secret.as_bytes()).expect("HMAC can take key of any size");

    mac.update(body);

    let expected = mac.finalize().into_bytes();
    let expected_b64 = general_purpose::STANDARD.encode(expected);

    expected_b64.as_bytes().ct_eq(signature.as_bytes()).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_signature_should_work() {
        let secret = "test_secret";
        let body = b"hello";

        // generate signature manually
        let mut mac =
            HmacSha256::new_from_slice(secret.as_bytes()).unwrap();
        mac.update(body);

        let sig = base64::engine::general_purpose::STANDARD
            .encode(mac.finalize().into_bytes());

        assert!(verify_signature(secret, body, &sig));
    }
}
