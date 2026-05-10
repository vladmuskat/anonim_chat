use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Document, HtmlElement, HtmlInputElement};

mod models;
mod websocket;
mod crypto;
mod asymmetric_crypto;
mod password_crypto;

#[wasm_bindgen(start)]
pub fn main() -> Result<(), JsValue> {
    console_error_panic_hook::set_once();
    wasm_logger::init(wasm_logger::Config::default());
    
    log::info!("Starting Anonymous Chat frontend");
    
    let window = web_sys::window().expect("no global `window` exists");
    let document = window.document().expect("should have a document on window");
    
    render_app(&document)?;
    
    Ok(())
}

fn render_app(document: &Document) -> Result<(), JsValue> {
    let body = document.body().expect("document should have a body");
    
    // Create main container
    let container = document.create_element("div")?;
    container.set_class_name("container");
    
    // Create title
    let title = document.create_element("h1")?;
    title.set_text_content(Some("Anonymous Chat"));
    container.append_child(&title)?;
    
    // Create login form
    let login_form = create_login_form(document)?;
    container.append_child(&login_form)?;
    
    body.append_child(&container)?;
    
    Ok(())
}

fn create_login_form(document: &Document) -> Result<HtmlElement, JsValue> {
    let form_div = document.create_element("div")?;
    form_div.set_class_name("login-form");
    
    let heading = document.create_element("h2")?;
    heading.set_text_content(Some("Login or Register"));
    form_div.append_child(&heading)?;
    
    let info = document.create_element("p")?;
    info.set_text_content(Some("E2E encryption with password-protected keys"));
    info.set_attribute("style", "color: #27ae60; font-size: 14px; margin-bottom: 15px;")?;
    form_div.append_child(&info)?;
    
    let form = document.create_element("form")?;
    
    // Username input
    let input: HtmlInputElement = document
        .create_element("input")?
        .dyn_into::<HtmlInputElement>()?;
    input.set_type("text");
    input.set_placeholder("Username");
    input.set_id("username-input");
    input.set_max_length(50);
    input.set_required(true);
    
    // Password input
    let password_input: HtmlInputElement = document
        .create_element("input")?
        .dyn_into::<HtmlInputElement>()?;
    password_input.set_type("password");
    password_input.set_placeholder("Password");
    password_input.set_id("password-input");
    password_input.set_required(true);
    
    let button = document.create_element("button")?;
    button.set_attribute("type", "submit")?;
    button.set_text_content(Some("Join Chat"));
    
    let error_div = document.create_element("p")?;
    error_div.set_class_name("error");
    error_div.set_id("error-message");
    
    form.append_child(&input)?;
    form.append_child(&password_input)?;
    form.append_child(&button)?;
    form.append_child(&error_div)?;
    
    // Add submit handler
    let closure = Closure::wrap(Box::new(move |event: web_sys::Event| {
        event.prevent_default();
        
        let window = web_sys::window().unwrap();
        let document = window.document().unwrap();
        
        let input: HtmlInputElement = document
            .get_element_by_id("username-input")
            .unwrap()
            .dyn_into::<HtmlInputElement>()
            .unwrap();
        
        let password_input: HtmlInputElement = document
            .get_element_by_id("password-input")
            .unwrap()
            .dyn_into::<HtmlInputElement>()
            .unwrap();
        
        let username = input.value().trim().to_string();
        let password = password_input.value().trim().to_string();
        
        if username.is_empty() {
            show_error(&document, "Username cannot be empty");
            return;
        }
        
        if username.len() < 3 {
            show_error(&document, "Username must be at least 3 characters");
            return;
        }
        
        if password.is_empty() {
            show_error(&document, "Password cannot be empty");
            return;
        }
        
        if password.len() < 6 {
            show_error(&document, "Password must be at least 6 characters");
            return;
        }
        
        log::info!("Logging in as: {} (password-protected E2E)", username);
        
        // Create chat window with password
        if let Err(e) = create_chat_window(&document, &username, password) {
            log::error!("Failed to create chat window: {:?}", e);
            show_error(&document, "Failed to login. Please try again.");
        }
    }) as Box<dyn FnMut(_)>);
    
    form.add_event_listener_with_callback("submit", closure.as_ref().unchecked_ref())?;
    closure.forget();
    
    form_div.append_child(&form)?;
    
    Ok(form_div.dyn_into::<HtmlElement>()?)
}

fn show_error(document: &Document, message: &str) {
    if let Some(error_div) = document.get_element_by_id("error-message") {
        error_div.set_text_content(Some(message));
    }
}

fn create_chat_window(document: &Document, username: &str, password: String) -> Result<(), JsValue> {
    // Clear container
    let container = document
        .query_selector(".container")?
        .expect("container should exist");
    container.set_inner_html("");
    
    // Create title
    let title = document.create_element("h1")?;
    title.set_text_content(Some("Anonymous Chat"));
    container.append_child(&title)?;
    
    // Create chat window
    let chat_div = document.create_element("div")?;
    chat_div.set_class_name("chat-window");
    
    // Header
    let header = document.create_element("div")?;
    header.set_class_name("chat-header");
    
    let header_title = document.create_element("h2")?;
    header_title.set_text_content(Some("Chat Room"));
    
    let status = document.create_element("span")?;
    status.set_class_name("status");
    status.set_id("connection-status");
    status.set_text_content(Some("Connecting..."));
    
    header.append_child(&header_title)?;
    header.append_child(&status)?;
    
    // Messages container
    let messages_div = document.create_element("div")?;
    messages_div.set_class_name("messages");
    messages_div.set_id("messages-container");
    
    // Input form
    let input_form = document.create_element("form")?;
    input_form.set_class_name("message-input");
    
    let input: HtmlInputElement = document
        .create_element("input")?
        .dyn_into::<HtmlInputElement>()?;
    input.set_type("text");
    input.set_placeholder("Type a message...");
    input.set_id("message-input");
    
    let send_button = document.create_element("button")?;
    send_button.set_attribute("type", "submit")?;
    send_button.set_text_content(Some("Send"));
    
    input_form.append_child(&input)?;
    input_form.append_child(&send_button)?;
    
    chat_div.append_child(&header)?;
    chat_div.append_child(&messages_div)?;
    chat_div.append_child(&input_form)?;
    
    container.append_child(&chat_div)?;
    
    // Initialize WebSocket connection with password
    websocket::connect(username, password)?;
    
    Ok(())
}
