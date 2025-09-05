use serde::{Deserialize, Serialize};
use crate::crypto::wallet::Wallet;
use ed25519_dalek::{PublicKey, Signature};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Transaction {
    pub from: String,
    pub to: String,
    pub amount: u64,
    pub signature: Option<String>,
}

impl Transaction {
    pub fn new(from: String, to: String, amount: u64, signature: Option<String>) -> Self {
        Transaction { from, to, amount, signature }
    }

    pub fn sign(&mut self, wallet: &Wallet) {
        let data = format!("{}{}{}", self.from, self.to, self.amount);
        self.signature = Some(wallet.sign(&data));
    }

    pub fn verify(&self) -> bool {
        if let Some(sig) = &self.signature {
            let data = format!("{}{}{}", self.from, self.to, self.amount);
            // For simplicity, assume public key is derived from address (hex pubkey)
            let pubkey_bytes = hex::decode(&self.from).unwrap();
            let pubkey = PublicKey::from_bytes(&pubkey_bytes).unwrap();
            let sig_bytes = hex::decode(sig).unwrap();
            let signature = Signature::from_bytes(&sig_bytes).unwrap();
            use ed25519_dalek::Verifier;
            pubkey.verify(data.as_bytes(), &signature).is_ok()
        } else {
            false
        }
    }
}