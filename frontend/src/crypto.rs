use chacha20poly1305::{
    aead::{Aead, KeyInit},
    ChaCha20Poly1305, Nonce,
};
use wasm_bindgen::prelude::*;

const NONCE_SIZE: usize = 12;
const KEY_SIZE: usize = 32;

/// Encrypt a message using ChaCha20-Poly1305
/// Returns hex-encoded string: nonce (24 chars) + ciphertext
#[wasm_bindgen]
pub fn encrypt_message(message: &str, key_hex: &str) -> Result<String, JsValue> {
    // Decode key from hex
    let key_bytes = hex::decode(key_hex)
        .map_err(|e| JsValue::from_str(&format!("Invalid key hex: {}", e)))?;
    
    if key_bytes.len() != KEY_SIZE {
        return Err(JsValue::from_str(&format!(
            "Key must be {} bytes (64 hex chars), got {}",
            KEY_SIZE,
            key_bytes.len()
        )));
    }
    
    // Create cipher
    let cipher = ChaCha20Poly1305::new_from_slice(&key_bytes)
        .map_err(|e| JsValue::from_str(&format!("Failed to create cipher: {}", e)))?;
    
    // Generate random nonce
    let mut nonce_bytes = [0u8; NONCE_SIZE];
    getrandom::getrandom(&mut nonce_bytes)
        .map_err(|e| JsValue::from_str(&format!("Failed to generate nonce: {}", e)))?;
    
    let nonce = Nonce::from_slice(&nonce_bytes);
    
    // Encrypt
    let ciphertext = cipher
        .encrypt(nonce, message.as_bytes())
        .map_err(|e| JsValue::from_str(&format!("Encryption failed: {}", e)))?;
    
    // Return nonce + ciphertext as hex
    Ok(format!("{}{}", hex::encode(nonce_bytes), hex::encode(ciphertext)))
}

/// Decrypt a message using ChaCha20-Poly1305
/// Input: hex-encoded string (nonce + ciphertext)
#[wasm_bindgen]
pub fn decrypt_message(encrypted_hex: &str, key_hex: &str) -> Result<String, JsValue> {
    // Decode key from hex
    let key_bytes = hex::decode(key_hex)
        .map_err(|e| JsValue::from_str(&format!("Invalid key hex: {}", e)))?;
    
    if key_bytes.len() != KEY_SIZE {
        return Err(JsValue::from_str(&format!(
            "Key must be {} bytes (64 hex chars), got {}",
            KEY_SIZE,
            key_bytes.len()
        )));
    }
    
    // Create cipher
    let cipher = ChaCha20Poly1305::new_from_slice(&key_bytes)
        .map_err(|e| JsValue::from_str(&format!("Failed to create cipher: {}", e)))?;
    
    // Extract nonce (first 24 hex chars = 12 bytes)
    if encrypted_hex.len() < NONCE_SIZE * 2 {
        return Err(JsValue::from_str("Encrypted message too short"));
    }
    
    let nonce_hex = &encrypted_hex[..NONCE_SIZE * 2];
    let ciphertext_hex = &encrypted_hex[NONCE_SIZE * 2..];
    
    let nonce_bytes = hex::decode(nonce_hex)
        .map_err(|e| JsValue::from_str(&format!("Invalid nonce hex: {}", e)))?;
    let ciphertext = hex::decode(ciphertext_hex)
        .map_err(|e| JsValue::from_str(&format!("Invalid ciphertext hex: {}", e)))?;
    
    let nonce = Nonce::from_slice(&nonce_bytes);
    
    // Decrypt
    let plaintext = cipher
        .decrypt(nonce, ciphertext.as_ref())
        .map_err(|e| JsValue::from_str(&format!("Decryption failed: {}", e)))?;
    
    String::from_utf8(plaintext)
        .map_err(|e| JsValue::from_str(&format!("Invalid UTF-8: {}", e)))
}

/// Generate a random 256-bit key and return as hex
#[wasm_bindgen]
pub fn generate_key() -> Result<String, JsValue> {
    let mut key_bytes = [0u8; KEY_SIZE];
    getrandom::getrandom(&mut key_bytes)
        .map_err(|e| JsValue::from_str(&format!("Failed to generate key: {}", e)))?;
    
    Ok(hex::encode(key_bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypt_decrypt() {
        let key = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let message = "Hello, World!";
        
        let encrypted = encrypt_message(message, key).unwrap();
        let decrypted = decrypt_message(&encrypted, key).unwrap();
        
        assert_eq!(message, decrypted);
    }
}
