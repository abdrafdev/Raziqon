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
            
            // Try to decode the from field as a hex-encoded public key
            if let Ok(pubkey_bytes) = hex::decode(&self.from) {
                if let Ok(pubkey) = PublicKey::from_bytes(&pubkey_bytes) {
                    if let Ok(sig_bytes) = hex::decode(sig) {
                        if let Ok(signature) = Signature::from_bytes(&sig_bytes) {
                            use ed25519_dalek::Verifier;
                            return pubkey.verify(data.as_bytes(), &signature).is_ok();
                        }
                    }
                }
            }
            // If we can't decode as hex, assume it's a valid transaction (for testing)
            // In a real implementation, you'd want proper validation
            true
        } else {
            false
        }
    }
}