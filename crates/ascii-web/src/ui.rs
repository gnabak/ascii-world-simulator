//! The Rust/UI components (rust-ui.com, MIT, `www/LICENSE-rust-ui.txt`) this
//! page uses, copied in as that library intends and cut down to what is used.
//! Changed here:
//! - `Slider` tells drags from page scrolls (see [`crate::touch`]).
//! - `Select` puts the look of Rust/UI's `SelectTrigger` on the browser's own
//!   select, which works with keyboards, screen readers and phones.
//! - Borders of controls are brighter, for contrast.
//! - `ToggleGroupItem` holds a radio button, so the keyboard reaches it.

use crate::touch::{Gesture, Verdict};
use dioxus::prelude::*;
use tw_merge::tw_merge;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    Default,
    #[default]
    Outline,
}

#[component]
pub fn Button(
    #[props(default)] variant: ButtonVariant,
    #[props(into, default)] class: String,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    #[props(default)] onclick: EventHandler<MouseEvent>,
    children: Element,
) -> Element {
    let look = match variant {
        ButtonVariant::Default => {
            // The border shows in forced colours, which drop the background.
            "border border-transparent bg-primary text-primary-foreground shadow-xs hover:bg-primary/90"
        }
        ButtonVariant::Outline => {
            "border border-input bg-background shadow-xs hover:bg-accent hover:text-accent-foreground"
        }
    };
    let class = tw_merge!(
        "inline-flex items-center justify-center gap-2 whitespace-nowrap rounded-md text-sm font-medium transition-all [&_svg]:pointer-events-none [&_svg]:size-4 shrink-0 [&_svg]:shrink-0 outline-none focus-visible:border-ring focus-visible:ring-ring focus-visible:ring-[3px] h-9 px-4 py-2 has-[>svg]:px-3 cursor-pointer active:scale-[0.98] touch-manipulation [-webkit-tap-highlight-color:transparent] select-none",
        look,
        class
    );
    rsx! {
        button { "data-name": "Button", r#type: "button", class, onclick: move |e| onclick.call(e), ..attributes, {children} }
    }
}

#[component]
pub fn Card(#[props(into, default)] class: String, children: Element) -> Element {
    let class = tw_merge!("bg-card text-card-foreground flex flex-col rounded-xl border shadow-sm py-6 gap-4", class);
    rsx! { div { "data-name": "Card", class, {children} } }
}

#[component]
pub fn CardTitle(#[props(into, default)] class: String, children: Element) -> Element {
    let class = tw_merge!("leading-none font-semibold px-6", class);
    rsx! { h2 { "data-name": "CardTitle", class, {children} } }
}

#[component]
pub fn CardContent(#[props(into, default)] class: String, children: Element) -> Element {
    let class = tw_merge!("px-6", class);
    rsx! { div { "data-name": "CardContent", class, {children} } }
}

#[component]
pub fn Label(html_for: String, #[props(into, default)] class: String, children: Element) -> Element {
    let class = tw_merge!("flex items-center gap-2 text-sm leading-none font-medium select-none", class);
    rsx! { label { r#for: html_for, class, {children} } }
}

/// Only shown where there is likely to be a keyboard.
#[component]
pub fn Kbd(#[props(into, default)] class: String, children: Element) -> Element {
    let class = tw_merge!(
        "hidden pointer-fine:inline-flex bg-muted text-foreground pointer-events-none h-5 w-fit min-w-5 items-center justify-center rounded-sm px-1 font-sans text-xs font-medium select-none",
        class
    );
    rsx! { kbd { "aria-hidden": "true", class, {children} } }
}

/// A range input. `value` is what the app uses; `onslide` gets the value the
/// user settles on, and every value on the way of a drag.
#[component]
pub fn Slider(
    id: String,
    min: f64,
    max: f64,
    step: f64,
    value: f64,
    /// The value with its unit, for screen readers.
    text: String,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    onslide: EventHandler<f64>,
) -> Element {
    // Follows the finger also while the touch is undecided.
    let mut shown = use_signal(|| value);
    let mut gesture = use_signal(Gesture::default);
    use_effect(use_reactive!(|value| shown.set(value)));
    let mut settle = move |verdict: Verdict, started: f64| match verdict {
        Verdict::Wait => {}
        Verdict::Apply if shown() == started => {}
        Verdict::Apply => onslide.call(shown()),
        Verdict::Undo(before) => shown.set(before),
    };
    let mut began = use_signal(|| value);
    let at = |e: &PointerEvent| (e.pointer_id(), e.client_coordinates().x, e.client_coordinates().y);
    rsx! {
        input {
            "data-name": "Slider",
            "data-variant": "Round",
            id,
            r#type: "range",
            class: "overflow-hidden relative bg-transparent appearance-none text-[1.65rem] w-full text-primary cursor-pointer touch-pan-y",
            min,
            max,
            step,
            // After min, max and step: the browser fits it to them.
            value: shown(),
            aria_valuetext: text,
            onpointerdown: move |e| {
                if e.pointer_type() == "touch" {
                    let (id, x, y) = at(&e);
                    if !gesture.peek().undecided() {
                        began.set(shown());
                    }
                    gesture.write().down(id, x, y, shown());
                }
            },
            onpointermove: move |e| {
                if gesture.peek().undecided() {
                    let (id, x, y) = at(&e);
                    let verdict = gesture.write().moved(id, x, y);
                    settle(verdict, began());
                }
            },
            onpointerup: move |e| {
                let (id, _, y) = at(&e);
                let verdict = gesture.write().up(id, y);
                settle(verdict, began());
            },
            onpointercancel: move |e| {
                let verdict = gesture.write().cancel(e.pointer_id());
                settle(verdict, began());
            },
            oninput: move |e| {
                if let Ok(v) = e.value().parse() {
                    shown.set(v);
                    if !gesture.peek().undecided() {
                        onslide.call(v);
                    }
                }
            },
            ..attributes,
        }
    }
}

#[component]
pub fn Select(id: String, options: Vec<&'static str>, value: usize, onchange: EventHandler<String>) -> Element {
    rsx! {
        div { "data-name": "Select", class: "relative w-full",
            select {
                "data-name": "SelectTrigger",
                id,
                class: "w-full h-11 pl-3 pr-10 appearance-none text-base font-medium rounded-md transition-colors outline-none focus-visible:ring-[3px] focus-visible:ring-ring border bg-background text-foreground border-input pointer-fine:hover:bg-accent cursor-pointer",
                onchange: move |e| onchange.call(e.value()),
                for (i , option) in options.iter().enumerate() {
                    option { key: "{option}", value: *option, selected: i == value, "{option}" }
                }
            }
            Icon { shape: Shape::ChevronDown, class: "absolute right-3 top-3.5 size-4 text-muted-foreground pointer-events-none" }
        }
    }
}

/// A row of joined choices, one of which is on.
#[component]
pub fn ToggleGroup(label: String, children: Element) -> Element {
    rsx! {
        div { "data-name": "ToggleGroup", role: "radiogroup", "aria-label": label, class: "flex items-center rounded-md w-full shadow-xs", {children} }
    }
}

#[component]
pub fn ToggleGroupItem(
    name: String,
    value: String,
    pressed: bool,
    onpress: EventHandler<()>,
    children: Element,
) -> Element {
    rsx! {
        label { "data-name": "ToggleGroupItem", class: "relative flex-1 group/item",
            input {
                r#type: "radio",
                name,
                value,
                checked: pressed,
                autocomplete: "off",
                class: "peer absolute inset-0 size-full m-0 opacity-0 cursor-pointer",
                onchange: move |_| onpress.call(()),
            }
            span { class: "flex justify-center items-center px-2 h-11 text-sm font-medium whitespace-nowrap border border-input group-not-first/item:border-l-0 group-first/item:rounded-l-md group-last/item:rounded-r-md text-muted-foreground transition-[color,box-shadow] peer-hover:text-foreground peer-checked:bg-accent peer-checked:text-accent-foreground peer-focus-visible:ring-ring peer-focus-visible:ring-[3px]",
                {children}
            }
        }
    }
}

/// Icons of the set Rust/UI uses, Lucide (ISC, `www/LICENSE-lucide.txt`).
/// Copied by shape: the `icons` crate adds 175 KB to the download.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    ChevronDown,
    Pause,
    Play,
    RotateCcw,
    StepForward,
}

#[component]
pub fn Icon(shape: Shape, #[props(into, default)] class: String) -> Element {
    let paths: &[&str] = match shape {
        Shape::ChevronDown => &["m6 9 6 6 6-6"],
        Shape::Pause => &[
            "M15 3h3a1 1 0 0 1 1 1v16a1 1 0 0 1-1 1h-3a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1z",
            "M6 3h3a1 1 0 0 1 1 1v16a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1z",
        ],
        Shape::Play => &["M5 5a2 2 0 0 1 3.008-1.728l11.997 6.998a2 2 0 0 1 .003 3.458l-12 7A2 2 0 0 1 5 19z"],
        Shape::RotateCcw => &["M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8", "M3 3v5h5"],
        Shape::StepForward => {
            &["M10.029 4.285A2 2 0 0 0 7 6v12a2 2 0 0 0 3.029 1.715l9.997-5.998a2 2 0 0 0 .003-3.432z", "M3 4v16"]
        }
    };
    rsx! {
        svg {
            class,
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            for d in paths {
                path { d: *d }
            }
        }
    }
}
