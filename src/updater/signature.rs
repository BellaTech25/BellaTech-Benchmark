use ed25519_dalek::{Signature, VerifyingKey};
pub fn verify_signature(
    public_key: &[u8; 32],
    payload: &[u8],
    signature: &[u8; 64],
) -> Result<(), String> {
    let key = VerifyingKey::from_bytes(public_key).map_err(|e| e.to_string())?;
    let sig = Signature::from_bytes(signature);
    key.verify_strict(payload, &sig).map_err(|e| e.to_string())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn valid_signature() {
        let key: [u8; 32] =
            hex::decode("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a")
                .unwrap()
                .try_into()
                .unwrap();
        let sig: [u8;64] = hex::decode("e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b").unwrap().try_into().unwrap();
        assert!(verify_signature(&key, b"", &sig).is_ok());
        assert!(verify_signature(&key, b"tampered", &sig).is_err());
        let mut bad = sig;
        bad[0] ^= 1;
        assert!(verify_signature(&key, b"", &bad).is_err());
    }
}
