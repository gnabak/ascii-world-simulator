//! The website: a Dioxus page with Rust/UI components around a canvas. What
//! can be tested without a browser is in [`app`], [`paint`] and [`touch`].

pub mod app;
pub mod browser;
pub mod page;
pub mod paint;
pub mod stage;
pub mod touch;
pub mod ui;

use dioxus::prelude::*;
use wasm_bindgen::prelude::*;

/// Runs when the browser has loaded the module.
#[wasm_bindgen(start)]
pub fn start() {
    let query = browser::window().location().search().unwrap_or_default();
    let page = VirtualDom::new_with_props(page::Page, page::PageProps { query });
    dioxus_web::launch::launch_virtual_dom(page, dioxus_web::Config::new());
}
