//! WebAssembly bindings. All logic lives in [`app`] so it can be tested
//! natively; this file only forwards calls and converts errors.

pub mod app;

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct WebApp {
    inner: app::App,
}

#[wasm_bindgen]
impl WebApp {
    #[wasm_bindgen(constructor)]
    pub fn new(query: &str) -> Result<WebApp, JsError> {
        app::App::from_query(query).map(|inner| WebApp { inner }).map_err(|e| JsError::new(&e))
    }

    pub fn experiments_json() -> String {
        app::App::experiments_json()
    }

    pub fn params_json(&self) -> String {
        self.inner.params_json()
    }

    pub fn query(&self) -> String {
        self.inner.to_query()
    }

    /// Ignores sizes outside 1..=1024 instead of trapping.
    pub fn resize(&mut self, cols: usize, rows: usize, cell_aspect: f64) {
        if (1..=1024).contains(&cols) && (1..=1024).contains(&rows) && cell_aspect.is_finite() && cell_aspect > 0.0 {
            self.inner.resize(cols, rows, cell_aspect);
        }
    }

    pub fn frame(&mut self, real_dt: f64) -> u32 {
        self.inner.frame(real_dt)
    }

    pub fn redraw(&mut self) {
        self.inner.redraw();
    }

    pub fn chars(&self) -> Vec<u32> {
        self.inner.chars()
    }

    pub fn fg(&self) -> Vec<u32> {
        self.inner.fg()
    }

    pub fn bg(&self) -> Vec<u32> {
        self.inner.bg()
    }

    pub fn cols(&self) -> usize {
        self.inner.grid().cols()
    }

    pub fn rows(&self) -> usize {
        self.inner.grid().rows()
    }

    pub fn toggle_pause(&mut self) -> bool {
        self.inner.toggle_pause()
    }

    pub fn paused(&self) -> bool {
        self.inner.paused()
    }

    pub fn step_once(&mut self) {
        self.inner.step_once();
    }

    pub fn reset(&mut self) {
        self.inner.reset();
    }

    pub fn reseed(&mut self, seed: u64) {
        self.inner.reseed(seed);
    }

    pub fn set_speed(&mut self, speed: f64) -> f64 {
        self.inner.set_speed(speed)
    }

    pub fn speed(&self) -> f64 {
        self.inner.speed()
    }

    pub fn set_mode(&mut self, name: &str) -> Result<(), JsError> {
        self.inner.set_mode(name).map_err(|e| JsError::new(&e))
    }

    pub fn mode(&self) -> String {
        self.inner.mode().to_string()
    }

    pub fn set_param(&mut self, key: &str, text: &str) -> Result<(), JsError> {
        self.inner.set_param(key, text).map_err(|e| JsError::new(&e))
    }

    pub fn hud(&self) -> String {
        self.inner.hud()
    }

    pub fn tick(&self) -> u64 {
        self.inner.tick()
    }
}
