use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use pbkdf2::pbkdf2_hmac;
use sha2::Sha256;
use wasm_bindgen::prelude::*;

const PBKDF2_ITERATIONS: u32 = 100_000;
const SALT_SIZE: usize = 32;
const NONCE_SIZE: usize = 12;

/// Derive master key from password using PBKDF2
#[wasm_bindgen]
pub fn derive_master_key(password: &str, salt_hex: &str) -> Result<String, JsValue> {
    let salt = hex::decode(salt_hex)
        .map_err(|e| JsValue::from_str(&format!("Invalid salt hex: {}", e)))?;

    if salt.len() != SALT_SIZE {
        return Err(JsValue::from_str("Salt must be 32 bytes"));
    }

    let mut master_key = [0u8; 32];
    pbkdf2_hmac::<Sha256>(password.as_bytes(), &salt, PBKDF2_ITERATIONS, &mut master_key);

    Ok(hex::encode(master_key))
}

/// Generate random salt for PBKDF2
#[wasm_bindgen]
pub fn generate_salt() -> Result<String, JsValue> {
    let mut salt = [0u8; SALT_SIZE];
    getrandom::getrandom(&mut salt)
        .map_err(|e| JsValue::from_str(&format!("Failed to generate salt: {}", e)))?;

    Ok(hex::encode(salt))
}

/// Encrypt private key with master key using AES-256-GCM
#[wasm_bindgen]
pub fn encrypt_private_key(private_key_hex: &str, master_key_hex: &str) -> Result<String, JsValue> {
    let private_key = hex::decode(private_key_hex)
        .map_err(|e| JsValue::from_str(&format!("Invalid private key hex: {}", e)))?;

    let master_key = hex::decode(master_key_hex)
        .map_err(|e| JsValue::from_str(&format!("Invalid master key hex: {}", e)))?;

    if master_key.len() != 32 {
        return Err(JsValue::from_str("Master key must be 32 bytes"));
    }

    let cipher = Aes256Gcm::new_from_slice(&master_key)
        .map_err(|e| JsValue::from_str(&format!("Failed to create cipher: {}", e)))?;

    // Generate random nonce
    let mut nonce_bytes = [0u8; NONCE_SIZE];
    getrandom::getrandom(&mut nonce_bytes)
        .map_err(|e| JsValue::from_str(&format!("Failed to generate nonce: {}", e)))?;

    let nonce = Nonce::from_slice(&nonce_bytes);

    // Encrypt
    let ciphertext = cipher
        .encrypt(nonce, private_key.as_ref())
        .map_err(|e| JsValue::from_str(&format!("Encryption failed: {}", e)))?;

    // Return nonce + ciphertext as hex
    Ok(format!("{}{}", hex::encode(nonce_bytes), hex::encode(ciphertext)))
}

/// Decrypt private key with master key using AES-256-GCM
#[wasm_bindgen]
pub fn decrypt_private_key(encrypted_hex: &str, master_key_hex: &str) -> Result<String, JsValue> {
    let master_key = hex::decode(master_key_hex)
        .map_err(|e| JsValue::from_str(&format!("Invalid master key hex: {}", e)))?;

    if master_key.len() != 32 {
        return Err(JsValue::from_str("Master key must be 32 bytes"));
    }

    let cipher = Aes256Gcm::new_from_slice(&master_key)
        .map_err(|e| JsValue::from_str(&format!("Failed to create cipher: {}", e)))?;

    // Extract nonce (first 24 hex chars = 12 bytes)
    if encrypted_hex.len() < 24 {
        return Err(JsValue::from_str("Encrypted data too short"));
    }

    let nonce_hex = &encrypted_hex[..24];
    let ciphertext_hex = &encrypted_hex[24..];

    let nonce_bytes = hex::decode(nonce_hex)
        .map_err(|e| JsValue::from_str(&format!("Invalid nonce hex: {}", e)))?;
    let ciphertext = hex::decode(ciphertext_hex)
        .map_err(|e| JsValue::from_str(&format!("Invalid ciphertext hex: {}", e)))?;

    let nonce = Nonce::from_slice(&nonce_bytes);

    // Decrypt
    let plaintext = cipher
        .decrypt(nonce, ciphertext.as_ref())
        .map_err(|e| JsValue::from_str(&format!("Decryption failed (wrong password?): {}", e)))?;

    Ok(hex::encode(plaintext))
}

/// Hash password for server verification (not for encryption!)
#[wasm_bindgen]
pub fn hash_password_for_server(password: &str, salt_hex: &str) -> Result<String, JsValue> {
    let salt = hex::decode(salt_hex)
        .map_err(|e| JsValue::from_str(&format!("Invalid salt hex: {}", e)))?;

    let mut hash = [0u8; 32];
    pbkdf2_hmac::<Sha256>(password.as_bytes(), &salt, PBKDF2_ITERATIONS, &mut hash);

    // Hash again for server verification (double hashing)
    let mut server_hash = [0u8; 32];
    pbkdf2_hmac::<Sha256>(&hash, b"server-verification", 1, &mut server_hash);

    Ok(hex::encode(server_hash))
}
