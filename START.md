# 🚀 Запуск Anonymous Chat с E2E шифрованием

## ✅ Что реализовано

- **X25519 (ECDH)** - обмен ключами
- **HKDF-SHA256** - деривация ключей
- **ChaCha20-Poly1305** - шифрование сообщений
- **Автоматическая генерация ключей** при входе
- **Обмен публичными ключами** через WebSocket
- **E2E шифрование** - сервер не может прочитать сообщения

## 🎯 Быстрый старт

### Терминал 1: Инфраструктура
```bash
cd /home/vladd/Git/anonim_chat
docker-compose up -d postgres nats
```

### Терминал 2: Backend
```bash
cd /home/vladd/Git/anonim_chat
cargo run --bin backend
```

### Терминал 3: Frontend
```bash
cd /home/vladd/Git/anonim_chat/frontend
python3 -m http.server 8000
```

### Браузер
Откройте: `http://localhost:8000`

## 🧪 Тестирование

1. **Откройте 2 вкладки** браузера
2. **Вкладка 1**: введите "Alice" → Join Chat
3. **Вкладка 2**: введите "Bob" → Join Chat
4. **Alice** отправляет: "Hello Bob!"
5. **Bob** видит расшифрованное: "Hello Bob!"

### Проверка шифрования

**Консоль браузера (F12 → Console):**
```
INFO Generated keypair. Public key: a1b2c3d4...
INFO Stored public key for Bob: f7e8d9c0...
INFO Derived shared key with Bob
```

**Network tab (F12 → Network → WS → Messages):**
```json
{"type":"message","content":"a1b2c3d4e5f6..."}
```
↑ Это зашифрованное сообщение!

**База данных:**
```bash
docker exec -it anonim_chat_postgres psql -U postgres -d anonim_chat -c \
  "SELECT username, substring(content, 1, 50) FROM messages ORDER BY timestamp DESC LIMIT 1;"
```

Результат:
```
 username |                    substring                     
----------+--------------------------------------------------
 Alice    | a1b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6q7r8s9t0u1v2w3x4
```

## 📊 Архитектура

```
Alice                          Bob
  │                             │
  ├─ Generate keypair           ├─ Generate keypair
  │  Private: a (32 bytes)      │  Private: b (32 bytes)
  │  Public:  A (32 bytes)      │  Public:  B (32 bytes)
  │                             │
  ├─ Send Public Key A ────────►│
  │◄──────────── Send Public Key B
  │                             │
  ├─ ECDH(a, B) = K             ├─ ECDH(b, A) = K
  │  HKDF(K) = encryption_key   │  HKDF(K) = encryption_key
  │                             │
  ├─ Encrypt("Hello", key) ────►│
  │                             ├─ Decrypt(cipher, key)
  │                             │  → "Hello"
```

## 🔒 Безопасность

### ✅ Защищено
- Сервер не может прочитать сообщения
- MITM затруднены (ECDH)
- Аутентифицированное шифрование (Poly1305 MAC)
- Уникальные nonce для каждого сообщения

### ⚠️ НЕ защищено
- Метаданные (кто, когда, кому)
- Размер сообщений
- Нет Perfect Forward Secrecy
- Нет верификации ключей (fingerprint)

## 📚 Документация

- `E2E_ENCRYPTION.md` - подробное описание шифрования
- `QUICKSTART_E2E.md` - детальная инструкция по тестированию
- `ENCRYPTION.md` - старая документация (симметричное шифрование)

## 🛠️ Troubleshooting

### Backend не запускается
```bash
# Проверьте что PostgreSQL и NATS запущены
docker-compose ps

# Перезапустите
docker-compose restart
```

### Frontend не собирается
```bash
cd frontend
cargo clean
wasm-pack build --target web --out-dir pkg
```

### Сообщения не расшифровываются
- Проверьте консоль браузера (F12)
- Должно быть: "Derived shared key with [username]"
- Перезагрузите страницу

### "Failed to generate keypair"
Проблема с `getrandom`. Проверьте `Cargo.toml`:
```toml
getrandom = { version = "0.2", features = ["js"] }
```

## 🎉 Готово!

Теперь у вас работает анонимный чат с настоящим E2E шифрованием!

**Что дальше:**
- Добавить Perfect Forward Secrecy (Double Ratchet)
- Реализовать верификацию ключей (QR-коды)
- Групповые чаты (MLS протокол)
- Хранение ключей в IndexedDB
