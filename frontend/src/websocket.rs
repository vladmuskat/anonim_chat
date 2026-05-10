use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{MessageEvent, WebSocket};
use crate::models::{ClientMessage, ServerMessage};
use crate::password_crypto;
use std::collections::HashMap;

static mut WS: Option<WebSocket> = None;
static mut CURRENT_USERNAME: Option<String> = None;
static mut USER_PUBLIC_KEYS: Option<HashMap<String, String>> = None;

pub fn connect(username: &str, password: String) -> Result<(), JsValue> {
    let ws_url = "ws://localhost:8080/ws";
    log::info!("Connecting to WebSocket: {}", ws_url);
    
    unsafe {
        CURRENT_USERNAME = Some(username.to_string());
        USER_PUBLIC_KEYS = Some(HashMap::new());
    }
    
    let ws = WebSocket::new(ws_url)?;
    
    let username_clone = username.to_string();
    let password_clone = password.clone();
    
    // onopen handler
    let onopen_callback = Closure::wrap(Box::new(move |_| {
        log::info!("WebSocket connected");
        update_status("Connected", true);
        
        // Send login request
        attempt_login(&username_clone, &password_clone);
    }) as Box<dyn FnMut(JsValue)>);
    
    ws.set_onopen(Some(onopen_callback.as_ref().unchecked_ref()));
    onopen_callback.forget();
    
    // onmessage handler
    let onmessage_callback = Closure::wrap(Box::new(move |e: MessageEvent| {
        if let Ok(txt) = e.data().dyn_into::<js_sys::JsString>() {
            let message_str: String = txt.into();
            log::debug!("Received message: {}", message_str);
            
            match serde_json::from_str::<ServerMessage>(&message_str) {
                Ok(server_msg) => handle_server_message(server_msg),
                Err(e) => log::error!("Failed to parse server message: {}", e),
            }
        }
    }) as Box<dyn FnMut(MessageEvent)>);
    
    ws.set_onmessage(Some(onmessage_callback.as_ref().unchecked_ref()));
    onmessage_callback.forget();
    
    // onerror handler
    let onerror_callback = Closure::wrap(Box::new(move |e: JsValue| {
        log::error!("WebSocket error: {:?}", e);
        update_status("Error", false);
    }) as Box<dyn FnMut(JsValue)>);
    
    ws.set_onerror(Some(onerror_callback.as_ref().unchecked_ref()));
    onerror_callback.forget();
    
    // onclose handler
    let onclose_callback = Closure::wrap(Box::new(move |_| {
        log::info!("WebSocket closed");
        update_status("Disconnected", false);
    }) as Box<dyn FnMut(JsValue)>);
    
    ws.set_onclose(Some(onclose_callback.as_ref().unchecked_ref()));
    onclose_callback.forget();
    
    unsafe {
        WS = Some(ws);
    }
    
    // Setup message input handler
    setup_message_input()?;
    
    Ok(())
}

fn handle_server_message(msg: ServerMessage) {
    match msg {
        ServerMessage::LoginSuccess {
            user_id,
            username,
            public_key,
        } => {
            log::info!("Login successful: {} ({})", username, user_id);
            add_system_message(&format!("✅ Logged in as {}", username));
            
            // Send Join message
            let join_msg = ClientMessage::Join {
                username: username.clone(),
                public_key: Some(public_key),
            };
            
            if let Ok(json) = serde_json::to_string(&join_msg) {
                if let Some(ws) = unsafe { WS.as_ref() } {
                    if let Err(e) = ws.send_with_str(&json) {
                        log::error!("Failed to send join message: {:?}", e);
                    }
                }
            }
        }
        ServerMessage::History { messages } => {
            log::info!("Received history: {} messages", messages.len());
            for message in messages {
                let is_own = unsafe {
                    CURRENT_USERNAME.as_ref().map(|u| u == &message.username).unwrap_or(false)
                };
                add_message_to_ui(&message.username, &message.content, &message.timestamp.format("%H:%M").to_string(), is_own);
            }
        }
        ServerMessage::Message(message) => {
            log::info!("New message from {}: {}", message.username, message.content);
            let is_own = unsafe {
                CURRENT_USERNAME.as_ref().map(|u| u == &message.username).unwrap_or(false)
            };
            add_message_to_ui(&message.username, &message.content, &message.timestamp.format("%H:%M").to_string(), is_own);
        }
        ServerMessage::UserJoined { username, public_key } => {
            log::info!("User joined: {}", username);
            
            if let Some(pk) = public_key {
                unsafe {
                    if let Some(keys) = USER_PUBLIC_KEYS.as_mut() {
                        keys.insert(username.clone(), pk);
                    }
                }
            }
            
            add_system_message(&format!("👤 {} joined the chat", username));
        }
        ServerMessage::UserLeft { username } => {
            log::info!("User left: {}", username);
            
            unsafe {
                if let Some(keys) = USER_PUBLIC_KEYS.as_mut() {
                    keys.remove(&username);
                }
            }
            
            add_system_message(&format!("👤 {} left the chat", username));
        }
        ServerMessage::PublicKeys { keys } => {
            log::info!("Received {} public keys", keys.len());
            
            unsafe {
                for user_key in keys {
                    if let Some(user_keys) = USER_PUBLIC_KEYS.as_mut() {
                        user_keys.insert(user_key.username, user_key.public_key);
                    }
                }
            }
        }
        ServerMessage::Error { message } => {
            log::error!("Server error: {}", message);
            add_system_message(&format!("❌ Error: {}", message));
        }
    }
}

fn update_status(text: &str, connected: bool) {
    let window = web_sys::window().unwrap();
    let document = window.document().unwrap();
    
    if let Some(status) = document.get_element_by_id("connection-status") {
        status.set_text_content(Some(text));
        if connected {
            status.set_class_name("status connected");
        } else {
            status.set_class_name("status");
        }
    }
}

fn add_message_to_ui(username: &str, content: &str, timestamp: &str, is_own: bool) {
    let window = web_sys::window().unwrap();
    let document = window.document().unwrap();
    
    if let Some(container) = document.get_element_by_id("messages-container") {
        let message_div = document.create_element("div").unwrap();
        message_div.set_class_name(if is_own { "message own" } else { "message" });
        
        let username_span = document.create_element("span").unwrap();
        username_span.set_class_name("username");
        username_span.set_text_content(Some(username));
        
        let content_span = document.create_element("span").unwrap();
        content_span.set_class_name("content");
        content_span.set_text_content(Some(content));
        
        let timestamp_span = document.create_element("span").unwrap();
        timestamp_span.set_class_name("timestamp");
        timestamp_span.set_text_content(Some(timestamp));
        
        message_div.append_child(&username_span).unwrap();
        message_div.append_child(&content_span).unwrap();
        message_div.append_child(&timestamp_span).unwrap();
        
        container.append_child(&message_div).unwrap();
        container.set_scroll_top(container.scroll_height());
    }
}

fn add_system_message(text: &str) {
    let window = web_sys::window().unwrap();
    let document = window.document().unwrap();
    
    if let Some(container) = document.get_element_by_id("messages-container") {
        let message_div = document.create_element("div").unwrap();
        message_div.set_class_name("message system");
        message_div.set_text_content(Some(text));
        
        container.append_child(&message_div).unwrap();
        container.set_scroll_top(container.scroll_height());
    }
}

fn setup_message_input() -> Result<(), JsValue> {
    let window = web_sys::window().unwrap();
    let document = window.document().unwrap();
    
    let form = document.query_selector(".message-input")?.unwrap();
    
    let closure = Closure::wrap(Box::new(move |event: web_sys::Event| {
        event.prevent_default();
        
        let window = web_sys::window().unwrap();
        let document = window.document().unwrap();
        
        let input: web_sys::HtmlInputElement = document
            .get_element_by_id("message-input")
            .unwrap()
            .dyn_into::<web_sys::HtmlInputElement>()
            .unwrap();
        
        let content = input.value().trim().to_string();
        
        if !content.is_empty() {
            let msg = ClientMessage::Message { content };
            
            if let Ok(json) = serde_json::to_string(&msg) {
                if let Some(ws) = unsafe { WS.as_ref() } {
                    if let Err(e) = ws.send_with_str(&json) {
                        log::error!("Failed to send message: {:?}", e);
                    } else {
                        input.set_value("");
                    }
                }
            }
        }
    }) as Box<dyn FnMut(_)>);
    
    form.add_event_listener_with_callback("submit", closure.as_ref().unchecked_ref())?;
    closure.forget();
    
    Ok(())
}

fn attempt_login(username: &str, password: &str) {
    // Generate salt
    let salt = match password_crypto::generate_salt() {
        Ok(s) => s,
        Err(e) => {
            log::error!("Failed to generate salt: {:?}", e);
            add_system_message("❌ Failed to generate salt");
            return;
        }
    };
    
    // Hash password for server verification
    let password_hash = match password_crypto::hash_password_for_server(password, &salt) {
        Ok(h) => h,
        Err(e) => {
            log::error!("Failed to hash password: {:?}", e);
            add_system_message("❌ Failed to hash password");
            return;
        }
    };
    
    log::info!("Attempting login for {}", username);
    
    // Send login request
    let login_msg = ClientMessage::Login {
        username: username.to_string(),
        password_hash,
    };
    
    if let Ok(json) = serde_json::to_string(&login_msg) {
        if let Some(ws) = unsafe { WS.as_ref() } {
            if let Err(e) = ws.send_with_str(&json) {
                log::error!("Failed to send login message: {:?}", e);
            } else {
                log::info!("Sent login request");
            }
        }
    }
}
