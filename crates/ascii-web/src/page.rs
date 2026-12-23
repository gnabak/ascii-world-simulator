//! The page: what is on it and what the controls do. Everything that can be
//! decided without a browser is in [`crate::app`], [`crate::paint`] and
//! [`crate::touch`].

use crate::app::{App, Readout};
use crate::browser;
use crate::stage::Stage;
use crate::ui::*;
use ascii_core::{ParamKind, ParamSpec, ParamValue, SPEED_MAX, SPEED_MIN};
use ascii_experiments::REGISTRY;
use dioxus::prelude::*;
use dioxus_web::WebEventExt;
use wasm_bindgen::JsCast;

const SOURCE: &str = "https://github.com/gnabak/ascii-world-simulator";

/// Width over height of each simulation's world, to give the canvas its shape
/// when the page is one column.
fn shape(id: &str) -> f64 {
    match id {
        "ball" => 2.0,
        "pendulum" => 1.0,
        "lorenz" => 4.0 / 3.0,
        _ => 1.6,
    }
}

/// A slider's value as text: at most 4 decimals, or as many as the step has,
/// without trailing zeros. 8/3 reads 2.6667 and 9.81 stays 9.81 on a 0.1 step.
pub fn tidy(value: f64, step: f64) -> String {
    let digits = step.to_string().split_once('.').map_or(0, |(_, d)| d.len()).max(4);
    let s = format!("{value:.digits$}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}

fn with_unit(number: &str, unit: &str) -> String {
    match unit {
        "" => number.into(),
        "°" => format!("{number}°"),
        _ => format!("{number} {unit}"),
    }
}

fn describe(app: &App) -> String {
    format!("{}. {}", app.meta().title, app.hud())
}

/// The running simulation and what the page shows of it. A handle: copies
/// share one simulation.
#[derive(Clone, Copy, PartialEq)]
struct Sim {
    app: CopyValue<App>,
    stage: CopyValue<Option<Stage>>,
    readouts: Signal<Vec<Readout>>,
    /// What a screen reader hears of the picture.
    label: Signal<String>,
    paused: Signal<bool>,
    speed: Signal<f64>,
    mode: Signal<&'static str>,
    error: Signal<Option<String>>,
    /// Counts changes, so that only the last of a burst rewrites the address.
    changes: Signal<u32>,
}

impl Sim {
    fn use_new(query: &str) -> Sim {
        let app = use_hook(|| {
            let (mut app, error) = match App::from_query(query) {
                Ok(app) => (app, None),
                Err(e) => (
                    App::from_query("").expect("the defaults are valid"),
                    Some(format!("This link has a bad value ({e}). Showing the defaults.")),
                ),
            };
            // The page has two styles; old links may ask for another mode.
            if !["braille", "solid"].contains(&app.mode()) {
                _ = app.set_mode("braille");
            }
            (CopyValue::new(app), error)
        });
        let (app, error) = app;
        Sim {
            app,
            stage: use_hook(|| CopyValue::new(None)),
            readouts: use_signal(|| app.read().readouts()),
            label: use_signal(|| describe(&app.read())),
            paused: use_signal(|| app.read().paused()),
            speed: use_signal(|| app.read().speed()),
            mode: use_signal(|| app.read().mode()),
            error: use_signal(|| error),
            changes: use_signal(|| 0),
        }
    }

    /// Shows the app's current frame and numbers.
    fn show(mut self) {
        let app = self.app.read();
        if let Some(stage) = self.stage.read().as_ref() {
            _ = stage.paint(&app);
        }
        let now = app.readouts();
        if *self.readouts.peek() != now {
            self.readouts.set(now);
        }
    }

    /// Changes the run in a way that a link to it carries.
    fn change<T>(mut self, f: impl FnOnce(&mut App) -> T) -> T {
        let out = f(&mut self.app.write());
        self.error.set(None);
        self.show();
        self.sync_address();
        out
    }

    /// Once the changes pause: Safari refuses many in a row.
    fn sync_address(mut self) {
        *self.changes.write() += 1;
        let mine = *self.changes.peek();
        spawn(async move {
            browser::sleep(150).await;
            if *self.changes.peek() == mine {
                browser::replace_query(&self.app.read().to_query());
            }
        });
    }

    fn toggle_pause(mut self) {
        let paused = self.app.write().toggle_pause();
        self.paused.set(paused);
    }

    fn step(mut self) {
        self.app.write().step_once();
        self.show();
    }

    fn restart(mut self) {
        self.app.write().reset();
        self.show();
    }

    fn reseed(self) {
        self.change(|app| app.reseed(browser::random_seed()));
    }

    fn set_speed(mut self, speed: f64) {
        let speed = self.app.write().set_speed(speed);
        self.speed.set(speed);
    }

    fn set_mode(mut self, name: &'static str) {
        _ = self.change(|app| app.set_mode(name));
        self.mode.set(name);
    }

    /// Fits the picture to its place on the page.
    fn fit(mut self) {
        {
            let mut app = self.app.write();
            let shape = shape(app.meta().id);
            if let Some(stage) = self.stage.write().as_mut() {
                _ = stage.fit(&mut app, shape);
            }
        }
        self.show();
    }

    /// Runs for as long as the page is open.
    async fn run(mut self) {
        let mut last = browser::next_frame().await;
        let mut described = last;
        loop {
            let now = browser::next_frame().await;
            if self.stage.read().as_ref().is_some_and(Stage::outdated) {
                self.fit();
            }
            self.app.write().frame((now - last) / 1000.0);
            last = now;
            self.show();
            // Once a second is enough for a screen reader. By the clock, not by
            // ticks: the page can change while the simulation is paused.
            if now - described >= 1000.0 {
                described = now;
                let label = describe(&self.app.read());
                if *self.label.peek() != label {
                    self.label.set(label);
                }
            }
        }
    }

    fn key(self, key: &str) -> bool {
        let speed = *self.speed.peek();
        match key {
            " " => self.toggle_pause(),
            "." => self.step(),
            "+" | "=" => self.set_speed(speed * 1.25),
            "-" => self.set_speed(speed / 1.25),
            "r" => self.restart(),
            "s" => self.reseed(),
            _ => return false,
        }
        true
    }

    /// Shortcuts, for the whole window.
    fn listen(self) {
        // Whether the focus last moved by keyboard, not by a click.
        let mut tabbed = CopyValue::new(false);
        browser::on_window("pointerdown", move |_: web_sys::Event| tabbed.set(false));
        browser::on_window("keydown", move |e: web_sys::KeyboardEvent| {
            if e.key() == "Tab" {
                tabbed.set(true);
            }
            let on = |css: &str| {
                let target = e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok());
                target.is_some_and(|t| t.matches(css).unwrap_or(false))
            };
            // Leave browser shortcuts (Ctrl+R, Cmd+=, ...) alone, and Space to
            // a button reached by keyboard.
            if e.ctrl_key()
                || e.meta_key()
                || e.alt_key()
                || on("input:not([type=radio]), select, textarea")
                || (e.key() == " " && *tabbed.read() && on("button, a"))
            {
                return;
            }
            if self.key(&e.key()) {
                e.prevent_default();
            }
        });
    }

    /// The canvas is on the page: start.
    fn start(mut self, canvas: web_sys::HtmlCanvasElement) {
        match Stage::new(canvas) {
            Ok(stage) => self.stage.set(Some(stage)),
            Err(e) => return self.error.set(Some(format!("The picture cannot be drawn ({e:?})."))),
        }
        browser::set_title(&format!("{} · ascii-world-simulator", self.app.read().meta().title));
        self.fit();
        self.listen();
        if browser::matches("(prefers-reduced-motion: reduce)") && !*self.paused.peek() {
            self.toggle_pause();
        }
        if self.error.peek().is_none() {
            // A link with a bad value stays as it is.
            self.sync_address();
        }
        spawn(self.run());
    }
}

/// `query` is the address's part from the question mark on.
#[component]
pub fn Page(query: String) -> Element {
    let sim = Sim::use_new(&query);
    let meta = use_hook(|| sim.app.read().meta());
    let error = sim.error;
    rsx! {
        header {
            a { class: "brand", href: "./", "ascii-world-simulator" }
            Menu { current: meta.id, sim }
            a { class: "source", href: SOURCE, "GitHub" }
        }
        main {
            section { class: "intro",
                h1 { id: "title", {meta.title} }
                p { id: "blurb", class: "text-muted-foreground", {meta.blurb} }
                if let Some(message) = error() {
                    p { id: "error", role: "alert", {message} }
                }
            }
            section { class: "stage", "aria-label": "Simulation",
                Picture { sim }
                Readouts { sim }
                Transport { sim }
            }
            section { class: "controls", "aria-label": "Controls",
                Card { class: "py-5 gap-3",
                    CardTitle { class: "px-5", "Playback" }
                    CardContent { class: "fields px-5",
                        Speed { sim }
                        Style { sim }
                    }
                }
                Card { class: "py-5 gap-3",
                    CardTitle { class: "px-5", "Settings" }
                    CardContent { class: "fields px-5",
                        for spec in meta.params {
                            Setting { key: "{spec.key}", spec, sim }
                        }
                    }
                }
                Share { sim }
                p { class: "text-sm text-muted-foreground max-w-[52ch]",
                    "Physics and maths, drawn as text. Written in Rust and run in your browser as WebAssembly."
                }
            }
        }
    }
}

/// The experiments. On a narrow screen it scrolls sideways, and fades on the
/// side where there is more.
#[component]
fn Menu(current: &'static str, sim: Sim) -> Element {
    let mut nav = use_signal(|| None::<web_sys::Element>);
    let mut more = use_signal(|| (false, false));
    let mut look = move || {
        if let Some(n) = nav.peek().as_ref() {
            more.set((n.scroll_left() > 4, n.scroll_left() < n.scroll_width() - n.client_width() - 4));
        }
    };
    let style = if (sim.mode)() == "solid" { "&mode=solid" } else { "" };
    let centre = |link: &web_sys::Element| {
        let options = web_sys::ScrollIntoViewOptions::new();
        options.set_block(web_sys::ScrollLogicalPosition::Nearest);
        options.set_inline(web_sys::ScrollLogicalPosition::Center);
        link.scroll_into_view_with_scroll_into_view_options(&options);
    };
    rsx! {
        nav {
            id: "experiments",
            "aria-label": "Experiments",
            "data-more-left": more().0,
            "data-more-right": more().1,
            onmounted: move |e| {
                nav.set(Some(e.as_web_event()));
                if let Ok(Some(link)) = e.as_web_event().query_selector("[aria-current]") {
                    centre(&link);
                }
                look();
            },
            onscroll: move |_| look(),
            onresize: move |_| look(),
            for e in REGISTRY {
                a {
                    key: "{e.meta.id}",
                    href: "?exp={e.meta.id}{style}",
                    "aria-current": if e.meta.id == current { "page" },
                    class: "flex-none inline-flex items-center h-11 pointer-fine:h-9 px-3 rounded-md text-[15px] font-medium whitespace-nowrap text-muted-foreground transition-colors hover:text-foreground aria-[current]:bg-accent aria-[current]:text-accent-foreground outline-none focus-visible:ring-inset focus-visible:ring-ring focus-visible:ring-[3px]",
                    // Not for a press: the link would move away before the
                    // release, and no click would follow.
                    onfocus: move |e| {
                        let link = e.as_web_event().target().and_then(|t| t.dyn_into::<web_sys::Element>().ok());
                        if let Some(link) = link.filter(|l| l.matches(":focus-visible").unwrap_or(false)) {
                            centre(&link);
                        }
                    },
                    {e.meta.title}
                }
            }
        }
    }
}

#[component]
fn Picture(sim: Sim) -> Element {
    let shape = shape(sim.app.read().meta().id);
    rsx! {
        canvas {
            id: "screen",
            role: "img",
            "aria-label": (sim.label)(),
            style: "--shape: {shape}",
            onmounted: move |e| sim.start(e.as_web_event().unchecked_into()),
            onresize: move |_| sim.fit(),
        }
    }
}

/// Fixed cells: a number that grows never moves its neighbours.
#[component]
fn Readouts(sim: Sim) -> Element {
    let readouts = sim.readouts.read();
    rsx! {
        dl { id: "hud",
            for r in readouts.iter() {
                div { key: "{r.name}", class: if r.name.len() > 12 { "wide" },
                    dt { {r.name} }
                    dd { class: if r.value.starts_with('-') { "minus" },
                        "{r.value}"
                        small { {r.unit} }
                    }
                }
            }
        }
    }
}

#[component]
fn Transport(sim: Sim) -> Element {
    let (shape, text) = if (sim.paused)() { (Shape::Play, "Play") } else { (Shape::Pause, "Pause") };
    let class = "h-11 text-[15px]";
    rsx! {
        div { class: "transport",
            Button {
                id: "pause",
                variant: ButtonVariant::Default,
                class,
                aria_keyshortcuts: "Space",
                onclick: move |_| sim.toggle_pause(),
                Icon { shape, class: "fill-current" }
                span { {text} }
                Kbd { class: "bg-black/10 text-inherit", "space" }
            }
            Button { id: "step", class, aria_keyshortcuts: ".", onclick: move |_| sim.step(),
                Icon { shape: Shape::StepForward }
                span { "Step" }
                Kbd { "." }
            }
            Button { id: "reset", class, aria_keyshortcuts: "r", onclick: move |_| sim.restart(),
                Icon { shape: Shape::RotateCcw }
                span { "Restart" }
                Kbd { "R" }
            }
        }
    }
}

/// A slider with its name and value above it.
#[component]
fn SliderField(
    id: String,
    name: String,
    min: f64,
    max: f64,
    step: f64,
    value: f64,
    text: String,
    #[props(default)] keys: &'static [&'static str],
    shortcuts: Option<&'static str>,
    onslide: EventHandler<f64>,
) -> Element {
    rsx! {
        div { class: "field",
            Label { html_for: id.clone(), class: "text-[15px]",
                {name}
                for k in keys {
                    Kbd { key: "{k}", {*k} }
                }
            }
            output { "for": id.clone(), class: "text-[15px] leading-none tabular-nums text-muted-foreground", {text.clone()} }
            Slider { id: id.clone(), min, max, step, value, text: text.clone(), aria_keyshortcuts: shortcuts, onslide }
        }
    }
}

#[component]
fn Speed(sim: Sim) -> Element {
    let speed = (sim.speed)();
    rsx! {
        SliderField {
            id: "speed",
            name: "Speed",
            min: SPEED_MIN,
            max: SPEED_MAX,
            step: 0.1,
            value: speed,
            text: format!("{speed:.1}×"),
            keys: &["−", "+"],
            shortcuts: "- +",
            onslide: move |v| sim.set_speed(v),
        }
    }
}

/// Braille or solid: the same dots, round or as whole squares that join up.
#[component]
fn Style(sim: Sim) -> Element {
    rsx! {
        div { class: "field",
            span { class: "text-[15px] leading-none font-medium", "Dots" }
            div { class: "wide mt-2 mb-1", id: "style",
                ToggleGroup { label: "Dots",
                    for (name , title) in [("braille", "Braille"), ("solid", "Solid")] {
                        ToggleGroupItem {
                            key: "{name}",
                            name: "style",
                            value: name,
                            pressed: (sim.mode)() == name,
                            onpress: move |_| sim.set_mode(name),
                            {title}
                        }
                    }
                }
            }
        }
    }
}

/// One of the experiment's parameters, with the control its kind asks for.
#[component]
fn Setting(spec: &'static ParamSpec, sim: Sim) -> Element {
    let mut value = use_signal(|| sim.app.read().param(spec.key).unwrap_or(spec.default_value()));
    let id = format!("p-{}", spec.key);
    let set = use_callback(move |text: String| {
        // The controls only offer values that the parameter allows.
        if sim.change(|app| app.set_param(spec.key, &text)).is_ok()
            && let Some(v) = sim.app.read().param(spec.key)
        {
            value.set(v);
        }
    });
    let name = || spec.label.to_string();
    let slider = |min: f64, max: f64, step: f64, v: f64| {
        let text = with_unit(&tidy(v, step), spec.unit);
        rsx! {
            SliderField { id: id.clone(), name: name(), min, max, step, value: v, text, onslide: move |v: f64| set(v.to_string()) }
        }
    };
    match (spec.kind, value()) {
        (ParamKind::Float { min, max, step, .. }, ParamValue::Float(v)) => slider(min, max, step, v),
        (ParamKind::Int { min, max, .. }, ParamValue::Int(v)) => slider(min as f64, max as f64, 1.0, v as f64),
        (ParamKind::Choice { options, .. }, ParamValue::Choice(i)) => {
            rsx! {
                div { class: "field",
                    Label { html_for: id.clone(), class: "text-[15px]", {with_unit_in_brackets(spec)} }
                    div { class: "wide mt-2 mb-1",
                        Select { id, options: options.to_vec(), value: i, onchange: set }
                    }
                }
            }
        }
        (_, v) => {
            rsx! {
                div { class: "field items-center",
                    Label { html_for: id.clone(), class: "text-[15px]", {with_unit_in_brackets(spec)} }
                    input {
                        id,
                        r#type: "checkbox",
                        class: "size-11 accent-primary",
                        checked: v == ParamValue::Bool(true),
                        onchange: move |e| set(if e.checked() { "1" } else { "0" }.into()),
                    }
                }
            }
        }
    }
}

fn with_unit_in_brackets(spec: &ParamSpec) -> String {
    if spec.unit.is_empty() { spec.label.into() } else { format!("{} ({})", spec.label, spec.unit) }
}

#[component]
fn Share(sim: Sim) -> Element {
    let mut copied = use_signal(|| "Copy link");
    let class = "h-11 text-[15px] flex-auto";
    rsx! {
        div { class: "flex flex-wrap gap-2",
            Button { id: "reseed", class, aria_keyshortcuts: "s", onclick: move |_| sim.reseed(),
                "New random start"
                Kbd { "S" }
            }
            Button {
                id: "copy",
                class,
                onclick: move |_| async move {
                    // Built from the app: the address may lag a moment behind.
                    let link = format!("{}?{}", browser::address(), sim.app.read().to_query());
                    copied.set(if browser::copy(&link).await { "Copied" } else { "Copy failed" });
                    browser::sleep(1500).await;
                    copied.set("Copy link");
                },
                {copied()}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{tidy, with_unit};

    #[test]
    fn slider_values_are_short_and_exact() {
        for (value, step, want) in [
            (8.0 / 3.0, 0.01, "2.6667"),
            (9.81, 0.1, "9.81"),
            (5.0, 1.0, "5"),
            (0.0, 0.05, "0"),
            (-0.00001, 0.1, "0"),
            (0.1 + 0.2, 0.1, "0.3"),
            (0.03, 0.001, "0.03"),
            (120.0, 1.0, "120"),
        ] {
            assert_eq!(tidy(value, step), want, "{value}");
        }
        assert_eq!(
            (with_unit("3", "cm"), with_unit("90", "°"), with_unit("2", "")),
            ("3 cm".into(), "90°".into(), "2".into())
        );
    }
}
