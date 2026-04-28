use leptos::*;

#[component]
pub fn LoginForm(set_username: WriteSignal<Option<String>>) -> impl IntoView {
    let (input_value, set_input_value) = create_signal(String::new());
    let (error, set_error) = create_signal(None::<String>);

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let username = input_value.get().trim().to_string();
        
        if username.is_empty() {
            set_error.set(Some("Username cannot be empty".to_string()));
            return;
        }
        
        if username.len() < 3 {
            set_error.set(Some("Username must be at least 3 characters".to_string()));
            return;
        }
        
        set_username.set(Some(username));
    };

    view! {
        <div class="login-form">
            <h2>"Enter your username"</h2>
            <form on:submit=on_submit>
                <input
                    type="text"
                    placeholder="Username"
                    prop:value=input_value
                    on:input=move |ev| {
                        set_input_value.set(event_target_value(&ev));
                        set_error.set(None);
                    }
                    maxlength="50"
                />
                <button type="submit">"Join Chat"</button>
                {move || error.get().map(|err| view! {
                    <p class="error">{err}</p>
                })}
            </form>
        </div>
    }
}

#[component]
pub fn ChatWindow(
    username: ReadSignal<Option<String>>,
    messages: ReadSignal<Vec<crate::models::Message>>,
    set_messages: WriteSignal<Vec<crate::models::Message>>,
    connected: ReadSignal<bool>,
    set_connected: WriteSignal<bool>,
) -> impl IntoView {
    let (input_value, set_input_value) = create_signal(String::new());

    // WebSocket connection will be handled here
    create_effect(move |_| {
        if let Some(user) = username.get() {
            // TODO: Connect to WebSocket
            log::info!("Connecting as user: {}", user);
            set_connected.set(true);
        }
    });

    let send_message = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let content = input_value.get().trim().to_string();
        
        if !content.is_empty() {
            // TODO: Send message via WebSocket
            log::info!("Sending message: {}", content);
            set_input_value.set(String::new());
        }
    };

    view! {
        <div class="chat-window">
            <div class="chat-header">
                <h2>"Chat Room"</h2>
                <span class="status" class:connected=move || connected.get()>
                    {move || if connected.get() { "Connected" } else { "Disconnected" }}
                </span>
            </div>

            <div class="messages">
                <For
                    each=move || messages.get()
                    key=|msg| msg.id
                    children=move |msg: crate::models::Message| {
                        let is_own = username.get().map(|u| u == msg.username).unwrap_or(false);
                        view! {
                            <div class="message" class:own=is_own>
                                <span class="username">{msg.username.clone()}</span>
                                <span class="content">{msg.content.clone()}</span>
                                <span class="timestamp">
                                    {msg.timestamp.format("%H:%M").to_string()}
                                </span>
                            </div>
                        }
                    }
                />
            </div>

            <form class="message-input" on:submit=send_message>
                <input
                    type="text"
                    placeholder="Type a message..."
                    prop:value=input_value
                    on:input=move |ev| set_input_value.set(event_target_value(&ev))
                />
                <button type="submit">"Send"</button>
            </form>
        </div>
    }
}
