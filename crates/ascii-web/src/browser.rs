//! The few browser calls the page needs beyond what Dioxus covers.

use dioxus::core::Runtime;
use dioxus::prelude::*;
use js_sys::Promise;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

/// Only called from event handlers and tasks, which run in a browser.
pub fn window() -> web_sys::Window {
    web_sys::window().unwrap_throw()
}

/// Waits for the next frame; its time in milliseconds.
pub async fn next_frame() -> f64 {
    let p = Promise::new(&mut |resolve, _| _ = window().request_animation_frame(&resolve));
    JsFuture::from(p).await.ok().and_then(|t| t.as_f64()).unwrap_or(0.0)
}

pub async fn sleep(ms: i32) {
    let p = Promise::new(&mut |resolve, _| {
        _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms);
    });
    _ = JsFuture::from(p).await;
}

/// Calls `f` for every event of this kind on the window, for as long as the
/// page is open.
pub fn on_window<E: JsCast + 'static>(kind: &str, mut f: impl FnMut(E) + 'static) {
    let runtime = Runtime::current();
    let handler = Closure::<dyn FnMut(web_sys::Event)>::new(move |e: web_sys::Event| {
        runtime.in_scope(ScopeId::ROOT, || f(e.unchecked_into()));
    });
    _ = window().add_event_listener_with_callback_and_bool(kind, handler.as_ref().unchecked_ref(), true);
    handler.forget();
}

pub fn matches(query: &str) -> bool {
    window().match_media(query).ok().flatten().is_some_and(|m| m.matches())
}

/// Browsers limit how often a page may rewrite its address, and Safari
/// refuses with an error: then the old one stays.
pub fn replace_query(query: &str) {
    if let Ok(history) = window().history() {
        _ = history.replace_state_with_url(&JsValue::NULL, "", Some(&format!("?{query}")));
    }
}

/// The page's address without its query.
pub fn address() -> String {
    let l = window().location();
    format!("{}{}", l.origin().unwrap_or_default(), l.pathname().unwrap_or_default())
}

/// Whether it worked. Browsers have no clipboard on pages without https.
pub async fn copy(text: &str) -> bool {
    window().is_secure_context() && JsFuture::from(window().navigator().clipboard().write_text(text)).await.is_ok()
}

pub fn random_seed() -> u64 {
    (js_sys::Math::random() * 4_294_967_296.0) as u64
}

pub fn set_title(title: &str) {
    if let Some(document) = window().document() {
        document.set_title(title);
    }
}
