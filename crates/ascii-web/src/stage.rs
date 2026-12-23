//! The canvas. [`crate::paint`] decides every pixel; this only hands them to
//! the browser.

use crate::app::App;
use crate::paint::{BACKGROUND, Layout, dots, layout};
use wasm_bindgen::{Clamped, JsCast, JsValue};
use web_sys::{CanvasPattern, CanvasRenderingContext2d, HtmlCanvasElement, ImageData};

/// Dot radius as a fraction of the distance between dots: large enough that a
/// line of dots reads as a line, small enough that single dots stay apart.
const DOT_RADIUS: f64 = 0.47;

pub struct Stage {
    canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    /// One pixel per dot; drawn enlarged onto the canvas.
    small: HtmlCanvasElement,
    small_ctx: CanvasRenderingContext2d,
    /// The background with a round hole per dot: turns squares into circles.
    mask: Option<CanvasPattern>,
    layout: Layout,
    dpr: f64,
}

fn new_canvas() -> Result<HtmlCanvasElement, JsValue> {
    let document = crate::browser::window().document().ok_or("no document")?;
    Ok(document.create_element("canvas")?.unchecked_into())
}

fn context(canvas: &HtmlCanvasElement) -> Result<CanvasRenderingContext2d, JsValue> {
    Ok(canvas.get_context("2d")?.ok_or("no 2d canvas")?.unchecked_into())
}

fn background() -> String {
    format!("#{BACKGROUND:06x}")
}

impl Stage {
    pub fn new(canvas: HtmlCanvasElement) -> Result<Stage, JsValue> {
        let small = new_canvas()?;
        let (ctx, small_ctx) = (context(&canvas)?, context(&small)?);
        let layout = Layout { pitch: 4, cols: 1, rows: 1 };
        Ok(Stage { canvas, ctx, small, small_ctx, mask: None, layout, dpr: 0.0 })
    }

    /// Whether the window moved to a screen with another pixel density.
    pub fn outdated(&self) -> bool {
        self.dpr != crate::browser::window().device_pixel_ratio()
    }

    /// Fits the grid of dots to the canvas's size on the page.
    pub fn fit(&mut self, app: &mut App, shape: f64) -> Result<(), JsValue> {
        self.dpr = crate::browser::window().device_pixel_ratio();
        let rect = self.canvas.get_bounding_client_rect();
        // Without the border.
        let width = ((rect.width() - 2.0 * f64::from(self.canvas.client_left())) * self.dpr).max(1.0) as u32;
        let height = ((rect.height() - 2.0 * f64::from(self.canvas.client_top())) * self.dpr).max(1.0) as u32;
        self.canvas.set_width(width);
        self.canvas.set_height(height);
        self.layout = layout(width as usize, height as usize, shape, self.dpr);
        let Layout { cols, rows, pitch } = self.layout;
        self.small.set_width(cols as u32 * 2);
        self.small.set_height(rows as u32 * 4);
        self.mask = self.make_mask(pitch as f64)?;
        app.try_resize(cols, rows, 0.5);
        Ok(())
    }

    fn make_mask(&self, pitch: f64) -> Result<Option<CanvasPattern>, JsValue> {
        let tile = new_canvas()?;
        tile.set_width(pitch as u32);
        tile.set_height(pitch as u32);
        let t = context(&tile)?;
        t.set_fill_style_str(&background());
        t.fill_rect(0.0, 0.0, pitch, pitch);
        t.set_global_composite_operation("destination-out")?;
        t.begin_path();
        t.arc(pitch / 2.0, pitch / 2.0, pitch * DOT_RADIUS, 0.0, std::f64::consts::TAU)?;
        t.fill();
        self.ctx.create_pattern_with_html_canvas_element(&tile, "repeat")
    }

    pub fn paint(&self, app: &App) -> Result<(), JsValue> {
        let Layout { cols, rows, pitch } = self.layout;
        let (w, h) = (cols * 2 * pitch, rows * 4 * pitch);
        let pixels = dots(app);
        let image = ImageData::new_with_u8_clamped_array(Clamped(&pixels), cols as u32 * 2)?;
        self.small_ctx.put_image_data(&image, 0.0, 0.0)?;

        let ctx = &self.ctx;
        let (width, height) = (self.canvas.width(), self.canvas.height());
        ctx.set_fill_style_str(&background());
        ctx.fill_rect(0.0, 0.0, width.into(), height.into());
        ctx.save();
        let middle = |outer: u32, inner: usize| f64::from(outer.saturating_sub(inner as u32) / 2);
        ctx.translate(middle(width, w), middle(height, h))?;
        ctx.set_image_smoothing_enabled(false);
        ctx.draw_image_with_html_canvas_element_and_dw_and_dh(&self.small, 0.0, 0.0, w as f64, h as f64)?;
        if let Some(mask) = self.mask.as_ref().filter(|_| app.mode() != "solid") {
            ctx.set_fill_style_canvas_pattern(mask);
            ctx.fill_rect(0.0, 0.0, w as f64, h as f64);
        }
        ctx.restore();
        Ok(())
    }
}
