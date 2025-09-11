use ed25519_dalek::{Keypair, Signer, Verifier, Signature};
use rand::rngs::OsRng;
use hex;
use std::sync::Arc;

#[derive(Debug)]
pub struct Wallet {
    pub keypair: Arc<Keypair>,
    pub address: String,  // Hex-encoded public key
}

impl Clone for Wallet {
    fn clone(&self) -> Self {
        Wallet {
            keypair: self.keypair.clone(),
            address: self.address.clone(),
        }
    }
}

impl Wallet {
    pub fn new() -> Self {
        let mut csprng = OsRng {};
        let keypair = Keypair::generate(&mut csprng);
        let address = hex::encode(keypair.public.to_bytes());
        Wallet { 
            keypair: Arc::new(keypair), 
            address 
        }
    }

    pub fn sign(&self, message: &str) -> String {
        let signature = self.keypair.sign(message.as_bytes());
        hex::encode(signature.to_bytes())
    }

    #[allow(dead_code)]
    pub fn verify(&self, message: &str, signature_hex: &str) -> bool {
        let signature_bytes = hex::decode(signature_hex).unwrap();
        let signature = Signature::from_bytes(&signature_bytes).unwrap();
        self.keypair.public.verify(message.as_bytes(), &signature).is_ok()
    }

    // Helper method to get public key bytes
    #[allow(dead_code)]
    pub fn public_key_bytes(&self) -> Vec<u8> {
        self.keypair.public.to_bytes().to_vec()
    }

    // Helper method to get private key as hex
    pub fn private_key_hex(&self) -> String {
        hex::encode(self.keypair.secret.to_bytes())
    }

    // Helper method to get public key as hex
    pub fn public_key_hex(&self) -> String {
        hex::encode(self.keypair.public.to_bytes())
    }
    
    /// Get wallet address (same as address field)
    pub fn get_address(&self) -> String {
        self.address.clone()
    }
    
    /// Get public key as hex string (same as public_key_hex)
    pub fn get_public_key(&self) -> String {
        self.public_key_hex()
    }
}
