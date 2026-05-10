use chacha20poly1305::{
    aead::{Aead, KeyInit},
    ChaCha20Poly1305, Nonce,
};
use hkdf::Hkdf;
use sha2::Sha256;
use wasm_bindgen::prelude::*;
use x25519_dalek::{PublicKey, StaticSecret};

/// Generate a new X25519 keypair
/// Returns [public_key_hex, private_key_hex]
#[wasm_bindgen]
pub fn generate_keypair() -> Result<js_sys::Array, JsValue> {
    // Generate random 32 bytes for secret key
    let mut secret_bytes = [0u8; 32];
    getrandom::getrandom(&mut secret_bytes)
        .map_err(|e| JsValue::from_str(&format!("Failed to generate random bytes: {}", e)))?;
    
    let secret = StaticSecret::from(secret_bytes);
    let public = PublicKey::from(&secret);

    let secret_hex = hex::encode(secret_bytes);
    let public_hex = hex::encode(public.as_bytes());

    let result = js_sys::Array::new();
    result.push(&JsValue::from_str(&public_hex));
    result.push(&JsValue::from_str(&secret_hex));

    Ok(result)
}

/// Perform ECDH key exchange and derive encryption key
/// Returns derived key (hex-encoded)
#[wasm_bindgen]
pub fn derive_shared_key(their_public_key_hex: &str, our_private_key_hex: &str) -> Result<String, JsValue> {
    let their_public_bytes = hex::decode(their_public_key_hex)
        .map_err(|e| JsValue::from_str(&format!("Invalid public key hex: {}", e)))?;

    let our_private_bytes = hex::decode(our_private_key_hex)
        .map_err(|e| JsValue::from_str(&format!("Invalid private key hex: {}", e)))?;

    if their_public_bytes.len() != 32 {
        return Err(JsValue::from_str("Public key must be 32 bytes"));
    }

    if our_private_bytes.len() != 32 {
        return Err(JsValue::from_str("Private key must be 32 bytes"));
    }

    let their_public = PublicKey::from(
        <[u8; 32]>::try_from(their_public_bytes).map_err(|_| JsValue::from_str("Invalid public key"))?,
    );

    let our_private_array: [u8; 32] = <[u8; 32]>::try_from(our_private_bytes)
        .map_err(|_| JsValue::from_str("Invalid private key"))?;
    
    let our_private = StaticSecret::from(our_private_array);

    // Perform ECDH
    let shared_secret = our_private.diffie_hellman(&their_public);

    // Derive key using HKDF
    let hkdf = Hkdf::<Sha256>::new(None, shared_secret.as_bytes());
    let mut key = [0u8; 32];
    hkdf.expand(b"anonim-chat-e2ee-v1", &mut key)
        .map_err(|e| JsValue::from_str(&format!("HKDF expansion failed: {}", e)))?;

    Ok(hex::encode(key))
}

/// Encrypt message with derived key
/// Returns: nonce (24 hex chars) + ciphertext (hex)
#[wasm_bindgen]
pub fn encrypt_message_asymmetric(message: &str, key_hex: &str) -> Result<String, JsValue> {
    let key_bytes = hex::decode(key_hex)
        .map_err(|e| JsValue::from_str(&format!("Invalid key hex: {}", e)))?;

    if key_bytes.len() != 32 {
        return Err(JsValue::from_str("Key must be 32 bytes"));
    }

    let cipher = ChaCha20Poly1305::new_from_slice(&key_bytes)
        .map_err(|e| JsValue::from_str(&format!("Failed to create cipher: {}", e)))?;

    // Generate random nonce
    let mut nonce_bytes = [0u8; 12];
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

/// Decrypt message with derived key
#[wasm_bindgen]
pub fn decrypt_message_asymmetric(encrypted_hex: &str, key_hex: &str) -> Result<String, JsValue> {
    let key_bytes = hex::decode(key_hex)
        .map_err(|e| JsValue::from_str(&format!("Invalid key hex: {}", e)))?;

    if key_bytes.len() != 32 {
        return Err(JsValue::from_str("Key must be 32 bytes"));
    }

    let cipher = ChaCha20Poly1305::new_from_slice(&key_bytes)
        .map_err(|e| JsValue::from_str(&format!("Failed to create cipher: {}", e)))?;

    // Extract nonce (first 24 hex chars = 12 bytes)
    if encrypted_hex.len() < 24 {
        return Err(JsValue::from_str("Encrypted message too short"));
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
        .map_err(|e| JsValue::from_str(&format!("Decryption failed: {}", e)))?;

    String::from_utf8(plaintext)
        .map_err(|e| JsValue::from_str(&format!("Invalid UTF-8: {}", e)))
}
