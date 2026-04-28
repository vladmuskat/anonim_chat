use leptos::*;
use leptos_meta::*;
use crate::components::{ChatWindow, LoginForm};

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    let (username, set_username) = create_signal(None::<String>);
    let (messages, set_messages) = create_signal(Vec::<crate::models::Message>::new());
    let (connected, set_connected) = create_signal(false);

    view! {
        <Stylesheet id="leptos" href="/pkg/frontend.css"/>
        <Title text="Anonymous Chat"/>

        <main class="container">
            <h1>"Anonymous Chat"</h1>
            
            <Show
                when=move || username.get().is_none()
                fallback=move || view! {
                    <ChatWindow
                        username=username
                        messages=messages
                        set_messages=set_messages
                        connected=connected
                        set_connected=set_connected
                    />
                }
            >
                <LoginForm set_username=set_username />
            </Show>
        </main>
    }
}
