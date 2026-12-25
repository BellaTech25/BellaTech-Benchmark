use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize)]
pub struct InstallationIdentity {
    pub installation_id: String,
    pub token: String,
}
impl InstallationIdentity {
    pub fn validate(&self) -> bool {
        self.installation_id.len() == 36
            && self.token.len() == 64
            && self
                .token
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    }
}
impl Drop for InstallationIdentity {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        self.token.zeroize();
    }
}
