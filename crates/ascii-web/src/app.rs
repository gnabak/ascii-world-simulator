//! Platform-independent state of the web page, tested natively. The
//! `wasm_bindgen` wrapper in `lib.rs` only forwards calls.

use ascii_contracts::{ensures, requires};
// `MAX_TICKS_PER_FRAME` is only used by a contract, which release builds leave out.
#[cfg_attr(not(debug_assertions), allow(unused_imports))]
use ascii_core::MAX_TICKS_PER_FRAME;
use ascii_core::json::{json_num, json_str};
use ascii_core::{ExperimentMeta, LIT, ParamKind, ParamValue, ParamValues, Runner, SPEED_MAX, SPEED_MIN};
use ascii_experiments::{REGISTRY, find, runner};
use ascii_render::{CELL_ASPECT_MAX, CELL_ASPECT_MIN, CellGrid, Mode, Raster, encode};

/// Colour sentinel for "no colour" in the flat arrays handed to JavaScript.
pub const NO_COLOR: u32 = 0xFFFF_FFFF;

/// Largest grid side, in cells, the page may ask for.
pub const MAX_GRID_SIDE: usize = 1024;

/// Packs a colour as `0xRRGGBB`, or [`NO_COLOR`] when there is none.
fn pack(c: Option<ascii_render::Rgb>) -> u32 {
    c.map_or(NO_COLOR, |c| (c.r as u32) << 16 | (c.g as u32) << 8 | c.b as u32)
}

/// Name of the solid style: the cells of braille, drawn as filled squares.
const SOLID: &str = "solid";

/// Render mode for a name, and whether it is drawn solid.
fn find_mode(name: &str) -> Option<(Mode, bool)> {
    if name == SOLID { Some((Mode::Braille, true)) } else { Mode::from_name(name).map(|m| (m, false)) }
}

/// Everything the page shows: the experiment's runner, the render mode and
/// the grid size, plus the last drawn frame.
pub struct App {
    exp_id: &'static str,
    runner: Runner,
    mode: Mode,
    /// The page fills each braille dot's whole square instead of a round dot.
    solid: bool,
    cols: usize,
    rows: usize,
    cell_aspect: f64,
    grid: CellGrid,
    raster: Raster,
}

fn query_get<'a>(query: &'a str, key: &str) -> Option<&'a str> {
    query.trim_start_matches('?').split('&').find_map(|p| p.split_once('=').filter(|(k, _)| *k == key).map(|(_, v)| v))
}

/// One number beside the picture, ready to show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Readout {
    pub name: &'static str,
    pub value: String,
    pub unit: &'static str,
}

/// A metric for the HUD: whole numbers without decimals, others with 3, or 4
/// below 0.1, and never "-0".
fn short(v: f64) -> String {
    let decimals = if v.fract() == 0.0 {
        0
    } else if v.abs() < 0.1 {
        4
    } else {
        3
    };
    let s = format!("{v:.decimals$}");
    match s.strip_prefix('-') {
        Some(zero) if zero.bytes().all(|b| b == b'0' || b == b'.') => zero.into(),
        _ => s,
    }
}

impl App {
    /// Build from a URL query such as `?exp=ball&seed=7&mode=braille&g=3`.
    /// Unknown experiments fall back to the first registered one; bad
    /// parameter values are reported as `Err`.
    pub fn from_query(query: &str) -> Result<App, String> {
        let reg = query_get(query, "exp").and_then(find).unwrap_or(&REGISTRY[0]);
        let seed = match query_get(query, "seed") {
            Some(s) => s.parse::<u64>().map_err(|_| format!("bad seed `{s}`"))?,
            None => 42,
        };
        let (mode, solid) = query_get(query, "mode").and_then(find_mode).unwrap_or((Mode::Braille, false));
        let params = ParamValues::from_query(reg.meta.params, query).map_err(|e| e.to_string())?;
        let mut app = App {
            exp_id: reg.meta.id,
            runner: runner(reg, params, seed),
            mode,
            solid,
            cols: 80,
            rows: 24,
            cell_aspect: 0.5,
            grid: CellGrid::new(80, 24),
            raster: Raster::new(1, 1),
        };
        app.redraw();
        Ok(app)
    }

    /// Whether `resize` accepts these values: each side in `1..=MAX_GRID_SIDE`
    /// and the cell aspect (width / height) in the renderer's range.
    pub fn valid_size(cols: usize, rows: usize, cell_aspect: f64) -> bool {
        (1..=MAX_GRID_SIDE).contains(&cols)
            && (1..=MAX_GRID_SIDE).contains(&rows)
            && (CELL_ASPECT_MIN..=CELL_ASPECT_MAX).contains(&cell_aspect)
    }

    /// `resize` for untrusted input: does nothing and returns `false` when
    /// [`App::valid_size`] rejects the values.
    pub fn try_resize(&mut self, cols: usize, rows: usize, cell_aspect: f64) -> bool {
        let ok = App::valid_size(cols, rows, cell_aspect);
        if ok {
            self.resize(cols, rows, cell_aspect);
        }
        ok
    }

    /// The query string that reproduces the current run.
    pub fn to_query(&self) -> String {
        let mut q = format!("exp={}&seed={}&mode={}", self.exp_id, self.runner.seed(), self.mode());
        let p = self.runner.params().to_query(self.runner.experiment().meta().params);
        if !p.is_empty() {
            q.push('&');
            q.push_str(&p);
        }
        q
    }

    /// Change the grid size and redraw at once (so a paused page is not blank).
    #[requires(App::valid_size(cols, rows, cell_aspect))]
    #[ensures(|_: &()| self.grid.cols() == cols && self.grid.rows() == rows)]
    pub fn resize(&mut self, cols: usize, rows: usize, cell_aspect: f64) {
        self.cols = cols;
        self.rows = rows;
        self.cell_aspect = cell_aspect;
        self.redraw();
    }

    /// Advance by wall-clock seconds (negative or non-finite input counts as 0,
    /// since browsers can report odd frame times) and redraw.
    /// Returns the number of ticks run.
    #[ensures(|n: &u32| *n <= MAX_TICKS_PER_FRAME && self.grid.cols() == self.cols && self.grid.rows() == self.rows)]
    pub fn frame(&mut self, real_dt: f64) -> u32 {
        let dt = if real_dt.is_finite() && real_dt > 0.0 { real_dt.min(1.0) } else { 0.0 };
        let n = self.runner.advance(dt);
        self.redraw();
        n
    }

    /// Draw the current state at the current size and mode.
    pub fn redraw(&mut self) {
        self.raster = self.runner.raster(self.cols, self.rows, self.mode, self.cell_aspect);
        self.grid = CellGrid::new(self.cols, self.rows);
        encode(&self.raster, self.mode, LIT, &mut self.grid);
    }

    /// The last drawn frame.
    pub fn grid(&self) -> &CellGrid {
        &self.grid
    }

    /// The pixels of the last drawn frame, each with its own colour.
    pub fn raster(&self) -> &Raster {
        &self.raster
    }

    /// Code points of the frame, row-major: index `row * cols + col`.
    pub fn chars(&self) -> Vec<u32> {
        self.grid.cells().iter().map(|c| c.ch as u32).collect()
    }

    /// Foreground colours, same layout as [`App::chars`], packed `0xRRGGBB` or [`NO_COLOR`].
    pub fn fg(&self) -> Vec<u32> {
        self.grid.cells().iter().map(|c| pack(c.fg)).collect()
    }

    /// Background colours, same layout and packing as [`App::fg`].
    pub fn bg(&self) -> Vec<u32> {
        self.grid.cells().iter().map(|c| pack(c.bg)).collect()
    }

    pub fn toggle_pause(&mut self) -> bool {
        self.runner.toggle_pause();
        self.runner.paused()
    }

    pub fn step_once(&mut self) {
        self.runner.step_once();
        self.redraw();
    }

    pub fn reset(&mut self) {
        self.runner.reset();
        self.redraw();
    }

    pub fn reseed(&mut self, seed: u64) {
        self.runner.reseed(seed);
        self.redraw();
    }

    /// Clamped into the allowed range, since this comes from user input.
    pub fn set_speed(&mut self, speed: f64) -> f64 {
        let s = if speed.is_finite() { speed.clamp(SPEED_MIN, SPEED_MAX) } else { 1.0 };
        self.runner.set_speed(s);
        s
    }

    pub fn speed(&self) -> f64 {
        self.runner.speed()
    }

    pub fn paused(&self) -> bool {
        self.runner.paused()
    }

    pub fn tick(&self) -> u64 {
        self.runner.tick()
    }

    pub fn set_mode(&mut self, name: &str) -> Result<(), String> {
        (self.mode, self.solid) = find_mode(name).ok_or(format!("unknown mode `{name}`"))?;
        self.redraw();
        Ok(())
    }

    pub fn mode(&self) -> &'static str {
        if self.solid { SOLID } else { self.mode.name() }
    }

    /// Set a parameter from its text form (as typed in a control).
    pub fn set_param(&mut self, key: &str, text: &str) -> Result<(), String> {
        let spec = self
            .runner
            .experiment()
            .meta()
            .params
            .iter()
            .find(|s| s.key == key)
            .ok_or(format!("unknown parameter `{key}`"))?;
        let value = spec.parse(text).map_err(|e| e.to_string())?;
        self.runner.set_param(key, value).map_err(|e| e.to_string())?;
        self.redraw();
        Ok(())
    }

    /// Experiments for the menu, as JSON.
    pub fn experiments_json() -> String {
        let items: Vec<String> = REGISTRY
            .iter()
            .map(|r| {
                format!(
                    "{{\"id\":{},\"title\":{},\"blurb\":{}}}",
                    json_str(r.meta.id),
                    json_str(r.meta.title),
                    json_str(r.meta.blurb)
                )
            })
            .collect();
        format!("[{}]", items.join(","))
    }

    /// Parameter specs and current values, as JSON, to build the controls.
    pub fn params_json(&self) -> String {
        let meta = self.runner.experiment().meta();
        let vals = self.runner.params();
        let items: Vec<String> = meta
            .params
            .iter()
            .map(|s| {
                let value = vals.get(s.key).map_or("null".to_string(), |v| match v {
                    ParamValue::Float(x) => json_num(x),
                    ParamValue::Int(x) => format!("{x}"),
                    ParamValue::Bool(x) => format!("{x}"),
                    ParamValue::Choice(i) => format!("{i}"),
                });
                let kind = match s.kind {
                    ParamKind::Float { min, max, step, .. } => format!(
                        "\"kind\":\"float\",\"min\":{},\"max\":{},\"step\":{}",
                        json_num(min),
                        json_num(max),
                        json_num(step)
                    ),
                    ParamKind::Int { min, max, .. } => {
                        format!("\"kind\":\"int\",\"min\":{min},\"max\":{max},\"step\":1")
                    }
                    ParamKind::Bool { .. } => "\"kind\":\"bool\"".to_string(),
                    ParamKind::Choice { options, .. } => {
                        let o: Vec<String> = options.iter().map(|x| json_str(x)).collect();
                        format!("\"kind\":\"choice\",\"options\":[{}]", o.join(","))
                    }
                };
                format!(
                    "{{\"key\":{},\"label\":{},\"unit\":{},{kind},\"value\":{value}}}",
                    json_str(s.key),
                    json_str(s.label),
                    json_str(s.unit)
                )
            })
            .collect();
        format!(
            "{{\"id\":{},\"title\":{},\"blurb\":{},\"params\":[{}]}}",
            json_str(meta.id),
            json_str(meta.title),
            json_str(meta.blurb),
            items.join(",")
        )
    }

    /// The experiment on the page.
    pub fn meta(&self) -> &'static ExperimentMeta {
        self.runner.experiment().meta()
    }

    /// Current value of a parameter of this experiment.
    pub fn param(&self, key: &str) -> Option<ParamValue> {
        self.runner.params().get(key)
    }

    /// The numbers beside the picture: tick and the experiment's metrics.
    pub fn readouts(&self) -> Vec<Readout> {
        let tick = Readout { name: "tick", value: self.runner.tick().to_string(), unit: "" };
        let metrics = self.runner.metrics().into_iter();
        std::iter::once(tick)
            .chain(metrics.map(|m| Readout { name: m.name, value: short(m.value), unit: m.unit }))
            .collect()
    }

    /// The readouts in one line, for screen readers and tests.
    pub fn hud(&self) -> String {
        let parts: Vec<String> = self
            .readouts()
            .iter()
            .map(|r| format!("{} {} {}", r.name, r.value, r.unit).trim_end().to_string())
            .collect();
        let mut s = parts.join("   ");
        if self.runner.paused() {
            s.push_str("   [paused]");
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::short;

    #[test]
    fn hud_numbers_are_short() {
        for (v, want) in [
            (14466.0, "14466"),
            (0.0, "0"),
            (-0.0, "0"),
            (-3.0, "-3"),
            (0.0545, "0.0545"),
            (-0.05, "-0.0500"),
            (-0.25, "-0.250"),
            (0.99996, "1.000"),
            (f64::INFINITY, "inf"),
            (-0.00001, "0.0000"),
            (59.4361, "59.436"),
            (-26.79, "-26.790"),
            (f64::NAN, "NaN"),
        ] {
            assert_eq!(short(v), want, "{v}");
        }
    }
}
