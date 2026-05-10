# E2E Асимметричное Шифрование

## Описание

Проект теперь использует **настоящее E2E (end-to-end) асимметричное шифрование** с использованием:
- **X25519** (ECDH) - для обмена ключами
- **HKDF** (SHA-256) - для деривации ключей
- **ChaCha20-Poly1305** - для шифрования сообщений

## Как это работает

### 1. Генерация ключей
При входе в чат каждый пользователь автоматически генерирует пару ключей:
- **Приватный ключ** (32 байта) - хранится локально в браузере
- **Публичный ключ** (32 байта) - отправляется на сервер

### 2. Обмен публичными ключами
- При присоединении пользователь отправляет свой публичный ключ серверу
- Сервер рассылает этот публичный ключ всем остальным пользователям
- Новый пользователь получает публичные ключи всех уже подключенных

### 3. Деривация общего секрета (ECDH)
Для каждой пары пользователей (Alice ↔ Bob):
```
shared_secret = ECDH(Alice_private, Bob_public)
encryption_key = HKDF-SHA256(shared_secret, "anonim-chat-e2ee-v1")
```

Оба пользователя получают **один и тот же** encryption_key, но сервер его не знает!

### 4. Шифрование сообщений
```
plaintext = "Hello Bob!"
nonce = random(12 bytes)
ciphertext = ChaCha20-Poly1305.encrypt(plaintext, encryption_key, nonce)
send_to_server(nonce + ciphertext)
```

### 5. Расшифровка
```
receive_from_server(encrypted_message)
nonce = encrypted_message[0..12]
ciphertext = encrypted_message[12..]
plaintext = ChaCha20-Poly1305.decrypt(ciphertext, encryption_key, nonce)
```

## Безопасность

### Что защищено
✅ **Сервер не может прочитать сообщения** - у него нет приватных ключей
✅ **MITM атаки затруднены** - используется ECDH с проверкой ключей
✅ **Аутентифицированное шифрование** - Poly1305 MAC защищает от подделки
✅ **Уникальные nonce** - каждое сообщение шифруется с новым nonce

### Что НЕ защищено
⚠️ **Метаданные** - сервер видит кто, когда и кому отправил сообщение
⚠️ **Размер сообщений** - сервер видит длину зашифрованных сообщений
⚠️ **Нет Perfect Forward Secrecy** - если приватный ключ скомпрометирован, все сообщения расшифруются
⚠️ **Нет верификации ключей** - нет защиты от подмены ключей сервером (нужен fingerprint/QR)

## Использование

### Запуск проекта

```bash
# 1. Запустите инфраструктуру
docker-compose up -d postgres nats

# 2. Запустите backend
cargo run --bin backend

# 3. Соберите frontend
cd frontend
wasm-pack build --target web --out-dir pkg

# 4. Запустите frontend
python3 -m http.server 8000
```

### Тестирование

1. Откройте `http://localhost:8000` в двух вкладках
2. Введите разные имена пользователей
3. Нажмите "Join Chat"
4. Отправьте сообщение из первой вкладки
5. Сообщение автоматически расшифруется во второй вкладке

### Проверка шифрования

Откройте консоль браузера (F12) и посмотрите логи:

```
INFO frontend/src/asymmetric_crypto.rs: Generated keypair. Public key: a1b2c3d4e5f6...
INFO frontend/src/websocket.rs: Stored public key for Bob: f7e8d9c0b1a2...
INFO frontend/src/websocket.rs: Derived shared key with Bob
DEBUG frontend/src/websocket.rs: Received message: {"type":"message","content":"a1b2c3d4e5f6..."}
```

Обратите внимание - `content` это hex-строка (зашифрованное сообщение)!

### Проверка в базе данных

```bash
docker exec -it anonim_chat_postgres psql -U postgres -d anonim_chat -c \
  "SELECT username, substring(content, 1, 50) as encrypted FROM messages ORDER BY timestamp DESC LIMIT 3;"
```

Вы увидите зашифрованные сообщения в БД:

```
 username |                    encrypted                     
----------+--------------------------------------------------
 Alice    | a1b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6q7r8s9t0u1v2w3x4
 Bob      | f7e8d9c0b1a2s3t4u5v6w7x8y9z0a1b2c3d4e5f6g7h8i9j0
```

## Технические детали

### Зависимости (frontend)

```toml
# Asymmetric encryption
x25519-dalek = "2.0"
curve25519-dalek = { version = "4.1", default-features = false, features = ["zeroize"] }
hkdf = "0.12"
sha2 = "0.10"
rand = "0.8"

# Symmetric encryption
chacha20poly1305 = "0.10"
hex = "0.4"
getrandom = { version = "0.2", features = ["js"] }
```

### API функции

```rust
// Генерация пары ключей
let keypair = generate_keypair()?;
let public_key = keypair.get(0).as_string().unwrap();
let private_key = keypair.get(1).as_string().unwrap();

// Деривация общего ключа
let shared_key = derive_shared_key(&their_public_key, &my_private_key)?;

// Шифрование
let encrypted = encrypt_message_asymmetric("Hello", &shared_key)?;

// Расшифровка
let decrypted = decrypt_message_asymmetric(&encrypted, &shared_key)?;
```

### Формат зашифрованного сообщения

```
[24 hex chars: nonce][остальное: ciphertext + MAC]
```

Пример:
```
a1b2c3d4e5f6g7h8i9j0k1l2  ← nonce (12 bytes = 24 hex)
m3n4o5p6q7r8s9t0u1v2w3x4... ← ciphertext + Poly1305 MAC
```

## Ограничения текущей реализации

1. **Broadcast encryption** - сообщение шифруется одним ключом для всех
   - В реальном мессенджере нужно шифровать отдельно для каждого получателя
   
2. **Нет групповых чатов** - текущая реализация для 1-на-1 общения
   - Для групп нужен протокол типа MLS (Messaging Layer Security)

3. **Нет ротации ключей** - ключи генерируются один раз при входе
   - Для PFS нужен ratcheting (как в Signal Protocol)

4. **Нет верификации ключей** - пользователи не могут проверить fingerprint
   - Нужен QR-код или Safety Numbers

## Будущие улучшения

- [ ] **Signal Protocol** - полноценный Double Ratchet
- [ ] **Perfect Forward Secrecy** - ротация ключей после каждого сообщения
- [ ] **Key verification** - QR-коды и fingerprints
- [ ] **Групповые чаты** - MLS протокол
- [ ] **Offline messages** - Pre-keys для асинхронной доставки
- [ ] **Хранение ключей** - IndexedDB вместо памяти
- [ ] **Backup ключей** - экспорт/импорт приватных ключей

## Сравнение с другими протоколами

| Протокол | Наш | Signal | Matrix (Olm) | WhatsApp |
|----------|-----|--------|--------------|----------|
| Key Exchange | X25519 | X25519 | Curve25519 | X25519 |
| Encryption | ChaCha20 | ChaCha20 | AES-256 | AES-256 |
| MAC | Poly1305 | Poly1305 | HMAC-SHA256 | HMAC-SHA256 |
| Forward Secrecy | ❌ | ✅ | ✅ | ✅ |
| Group Chat | ❌ | ✅ (Sender Keys) | ✅ (Megolm) | ✅ |
| Key Verification | ❌ | ✅ (Safety Numbers) | ✅ (SAS) | ✅ |

## Ссылки

- [X25519 RFC 7748](https://datatracker.ietf.org/doc/html/rfc7748)
- [ChaCha20-Poly1305 RFC 8439](https://datatracker.ietf.org/doc/html/rfc8439)
- [Signal Protocol](https://signal.org/docs/)
- [MLS Protocol](https://messaginglayersecurity.rocks/)
