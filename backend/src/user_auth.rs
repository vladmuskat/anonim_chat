use pbkdf2::pbkdf2_hmac;
use sha2::Sha256;
use sqlx::PgPool;
use uuid::Uuid;
use aes_gcm::{Aes256Gcm, Nonce, aead::{Aead, KeyInit}};

const PBKDF2_ITERATIONS: u32 = 100_000;

#[derive(Debug, Clone)]
pub struct User {
    pub id: Uuid,
    pub username: String,
    pub password_hash: String,
    pub salt: String,
    pub encrypted_private_key: String,
    pub public_key: String,
}

#[derive(Debug, Clone)]
pub struct RegisterRequest {
    pub username: String,
    pub password_hash: String,
    pub salt: String,
    pub public_key: String,
}

#[derive(Debug, Clone)]
pub struct LoginRequest {
    pub username: String,
    pub password_hash: String,
}

#[derive(Debug, Clone)]
pub struct LoginResponse {
    pub user_id: Uuid,
    pub username: String,
    pub encrypted_private_key: String,
    pub public_key: String,
    pub salt: String,
}

/// Derive master key from password on server side
fn derive_master_key_server(password_hash: &str, salt: &str) -> anyhow::Result<[u8; 32]> {
    let salt_bytes = hex::decode(salt)?;
    let mut master_key = [0u8; 32];
    pbkdf2_hmac::<Sha256>(password_hash.as_bytes(), &salt_bytes, PBKDF2_ITERATIONS, &mut master_key);
    Ok(master_key)
}

/// Encrypt private key with master key (server-side)
fn encrypt_private_key_server(private_key: &str, master_key: &[u8; 32]) -> anyhow::Result<String> {
    let cipher = Aes256Gcm::new_from_slice(master_key)
        .map_err(|e| anyhow::anyhow!("Failed to create cipher: {}", e))?;
    
    let mut nonce_bytes = [0u8; 12];
    getrandom::getrandom(&mut nonce_bytes)?;
    let nonce = Nonce::from_slice(&nonce_bytes);
    
    let ciphertext = cipher.encrypt(nonce, private_key.as_bytes())
        .map_err(|e| anyhow::anyhow!("Encryption failed: {}", e))?;
    
    Ok(format!("{}{}", hex::encode(nonce_bytes), hex::encode(ciphertext)))
}

/// Decrypt private key with master key (server-side)
fn decrypt_private_key_server(encrypted_hex: &str, master_key: &[u8; 32]) -> anyhow::Result<String> {
    let cipher = Aes256Gcm::new_from_slice(master_key)
        .map_err(|e| anyhow::anyhow!("Failed to create cipher: {}", e))?;
    
    if encrypted_hex.len() < 24 {
        anyhow::bail!("Encrypted data too short");
    }
    
    let nonce_hex = &encrypted_hex[..24];
    let ciphertext_hex = &encrypted_hex[24..];
    
    let nonce_bytes = hex::decode(nonce_hex)?;
    let ciphertext = hex::decode(ciphertext_hex)?;
    
    let nonce = Nonce::from_slice(&nonce_bytes);
    let plaintext = cipher.decrypt(nonce, ciphertext.as_ref())
        .map_err(|e| anyhow::anyhow!("Decryption failed: {}", e))?;
    
    Ok(String::from_utf8(plaintext)?)
}

/// Register a new user
pub async fn register_user(pool: &PgPool, req: RegisterRequest) -> anyhow::Result<User> {
    // Check if username already exists
    let existing = sqlx::query!(
        "SELECT id FROM users WHERE username = $1",
        req.username
    )
    .fetch_optional(pool)
    .await?;

    if existing.is_some() {
        anyhow::bail!("Username already taken");
    }

    // Generate private key on server
    let mut private_key_bytes = [0u8; 32];
    getrandom::getrandom(&mut private_key_bytes)?;
    let private_key = hex::encode(private_key_bytes);

    // Derive master key from password on server
    let master_key = derive_master_key_server(&req.password_hash, &req.salt)?;

    // Encrypt private key with master key on server
    let encrypted_private_key = encrypt_private_key_server(&private_key, &master_key)?;

    // Insert new user
    let user = sqlx::query_as!(
        User,
        r#"
        INSERT INTO users (username, password_hash, salt, encrypted_private_key, public_key)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING id, username, password_hash, salt, encrypted_private_key, public_key
        "#,
        req.username,
        req.password_hash,
        req.salt,
        encrypted_private_key,
        req.public_key
    )
    .fetch_one(pool)
    .await?;

    Ok(user)
}

/// Login user and return encrypted private key
pub async fn login_user(pool: &PgPool, req: LoginRequest) -> anyhow::Result<LoginResponse> {
    // Get user from database
    let user = sqlx::query_as!(
        User,
        r#"
        SELECT id, username, password_hash, salt, encrypted_private_key, public_key
        FROM users
        WHERE username = $1
        "#,
        req.username
    )
    .fetch_optional(pool)
    .await?;

    let user = user.ok_or_else(|| anyhow::anyhow!("User not found"))?;

    // Verify password
    if !verify_password(&req.password_hash, &user.password_hash) {
        anyhow::bail!("Invalid password");
    }

    Ok(LoginResponse {
        user_id: user.id,
        username: user.username,
        encrypted_private_key: user.encrypted_private_key,
        public_key: user.public_key,
        salt: user.salt,
    })
}

/// Get user by username
pub async fn get_user_by_username(pool: &PgPool, username: &str) -> anyhow::Result<Option<User>> {
    let user = sqlx::query_as!(
        User,
        r#"
        SELECT id, username, password_hash, salt, encrypted_private_key, public_key
        FROM users
        WHERE username = $1
        "#,
        username
    )
    .fetch_optional(pool)
    .await?;

    Ok(user)
}

/// Verify password hash
fn verify_password(provided_hash: &str, stored_hash: &str) -> bool {
    // Simple comparison (in production, use constant-time comparison)
    provided_hash == stored_hash
}

/// Hash password for server verification
pub fn hash_password_for_server(password_hash: &[u8]) -> String {
    let mut server_hash = [0u8; 32];
    pbkdf2_hmac::<Sha256>(password_hash, b"server-verification", 1, &mut server_hash);
    hex::encode(server_hash)
}
