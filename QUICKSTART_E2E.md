# Быстрый старт с E2E шифрованием

## Запуск проекта

### 1. Запустите инфраструктуру
```bash
cd /home/vladd/Git/anonim_chat
docker-compose up -d postgres nats
```

### 2. Запустите backend
```bash
cargo run --bin backend
```

### 3. Соберите frontend (в новом терминале)
```bash
cd /home/vladd/Git/anonim_chat/frontend
wasm-pack build --target web --out-dir pkg
```

### 4. Запустите frontend
```bash
cd /home/vladd/Git/anonim_chat/frontend
python3 -m http.server 8000
```

### 5. Откройте в браузере
```
http://localhost:8000
```

## Тестирование E2E шифрования

### Шаг 1: Откройте две вкладки
- Вкладка 1: `http://localhost:8000`
- Вкладка 2: `http://localhost:8000`

### Шаг 2: Войдите с разными именами
- Вкладка 1: введите "Alice" → Join Chat
- Вкладка 2: введите "Bob" → Join Chat

### Шаг 3: Проверьте логи (F12 → Console)

**Вкладка Alice:**
```
INFO Generated keypair. Public key: a1b2c3d4...
INFO Stored public key for Bob: f7e8d9c0...
INFO Derived shared key with Bob
```

**Вкладка Bob:**
```
INFO Generated keypair. Public key: f7e8d9c0...
INFO Stored public key for Alice: a1b2c3d4...
INFO Derived shared key with Alice
```

### Шаг 4: Отправьте сообщение
- Alice отправляет: "Hello Bob!"
- Bob видит: "Hello Bob!" (расшифрованное)

### Шаг 5: Проверьте что сообщение зашифровано

**В консоли браузера (Network → WS → Messages):**
```json
{
  "type": "message",
  "content": "a1b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6q7r8s9t0..."
}
```

**В базе данных:**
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

## Что проверить

✅ Логи содержат "Generated keypair"
✅ Логи содержат "Derived shared key with [username]"
✅ Сообщения в Network tab - это hex-строки
✅ В БД сообщения хранятся зашифрованными
✅ В UI сообщения отображаются расшифрованными

## Troubleshooting

### Backend не компилируется
```bash
# Очистите кэш
cargo clean
cargo build
```

### Frontend не компилируется
```bash
# Проверьте версии зависимостей
cd frontend
cargo update
wasm-pack build --target web --out-dir pkg
```

### "Failed to generate keypair"
Проблема с `getrandom` в WASM. Убедитесь что в `Cargo.toml`:
```toml
getrandom = { version = "0.2", features = ["js"] }
```

### "Failed to derive shared key"
Проверьте что оба пользователя успешно обменялись публичными ключами.
Смотрите логи в консоли браузера.

### Сообщения не расшифровываются
- Проверьте что оба пользователя в чате (обменялись ключами)
- Проверьте логи: должно быть "Derived shared key with [username]"
- Перезагрузите страницу и войдите заново

## Архитектура

```
┌─────────────┐                    ┌─────────────┐
│   Alice     │                    │     Bob     │
│             │                    │             │
│ Private: a  │                    │ Private: b  │
│ Public:  A  │◄──────────────────►│ Public:  B  │
└──────┬──────┘                    └──────┬──────┘
       │                                  │
       │ 1. Send Public Key A             │
       ├─────────────────────────────────►│
       │                                  │
       │ 2. Send Public Key B             │
       │◄─────────────────────────────────┤
       │                                  │
       │ 3. Derive: K = ECDH(a, B)        │
       │    K = HKDF(K, "anonim-chat")    │
       │                                  │
       │                                  │ 3. Derive: K = ECDH(b, A)
       │                                  │    K = HKDF(K, "anonim-chat")
       │                                  │
       │ 4. Encrypt("Hello", K)           │
       ├─────────────────────────────────►│
       │                                  │
       │                                  │ 5. Decrypt(cipher, K)
       │                                  │    → "Hello"
       │                                  │
```

## Следующие шаги

1. Прочитайте `E2E_ENCRYPTION.md` для подробностей
2. Изучите код в `frontend/src/asymmetric_crypto.rs`
3. Посмотрите протокол в `backend/src/protocol.rs`
4. Экспериментируйте с 3+ пользователями

## Полезные команды

```bash
# Просмотр логов backend
cargo run --bin backend

# Пересборка frontend
cd frontend && wasm-pack build --target web --out-dir pkg

# Очистка БД
docker-compose down -v
docker-compose up -d

# Просмотр сообщений в БД
docker exec -it anonim_chat_postgres psql -U postgres -d anonim_chat -c \
  "SELECT * FROM messages ORDER BY timestamp DESC LIMIT 5;"

# Просмотр логов Docker
docker-compose logs -f backend
```
