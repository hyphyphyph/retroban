//! The small signs on the controls, and the patterns of the troughs.

use eframe::egui::{
    Color32, ColorImage, Id, Mesh, Painter, Rect, TextureHandle, TextureOptions, TextureWrapMode,
    pos2, vec2,
};

use super::widgets::{fill, line_width, snap};

/// The colours of the upper left line, the body and the lower right line of a sign.
pub type Tones = [Color32; 3];

const CLEAR: Color32 = Color32::TRANSPARENT;

/// Takes the pixels on a slanting side in on both halves of a sign, whatever the error
/// of the calculation.
const EDGE: f32 = 0.02;

/// Paints the shape that `inside` describes in points from the top left of `rect`, one
/// pixel of the screen at a time. Its sides are lines in their own tones.
pub fn sign(painter: &Painter, rect: Rect, inside: impl Fn(f32, f32) -> bool, tones: Tones) {
    let [lit, body, shaded] = tones;
    let scale = painter.pixels_per_point();
    let pixel = 1.0 / scale;
    let rect = snap(painter, rect);
    let line = (line_width(painter, 1.0) * scale).round() as i32;
    let columns = (rect.width() * scale).round() as i32;
    let rows = (rect.height() * scale).round() as i32;
    let at = |column: i32, row: i32| {
        (0..columns).contains(&column)
            && (0..rows).contains(&row)
            && inside((column as f32 + 0.5) * pixel, (row as f32 + 0.5) * pixel)
    };
    let tone = |column: i32, row: i32| {
        if !at(column, row) {
            CLEAR
        } else if !at(column - line, row) {
            lit
        } else if !at(column + line, row) {
            shaded
        } else if !at(column, row - line) {
            lit
        } else if !at(column, row + line) {
            shaded
        } else {
            body
        }
    };
    let mut mesh = Mesh::default();
    for row in 0..rows {
        let mut from = 0;
        while from < columns {
            let color = tone(from, row);
            let mut to = from + 1;
            while to < columns && tone(to, row) == color {
                to += 1;
            }
            if color != CLEAR {
                let min = rect.min + vec2(from as f32, row as f32) * pixel;
                let size = vec2((to - from) as f32, 1.0) * pixel;
                mesh.add_colored_rect(Rect::from_min_size(min, size), color);
            }
            from = to;
        }
    }
    painter.add(mesh);
}

/// A triangle that fills `rect`.
pub fn triangle(painter: &Painter, rect: Rect, up: bool, tones: Tones) {
    let rect = snap(painter, rect);
    let (half, high) = (rect.width() / 2.0, rect.height());
    let inside = |x: f32, y: f32| {
        let from_tip = if up { y } else { high - y };
        (x - half).abs() <= from_tip / high * half + EDGE
    };
    sign(painter, rect, inside, tones);
}

/// An arrow that fills `rect`, with a shaft of the given width. Its head is as high as
/// half its width.
pub fn arrow(painter: &Painter, rect: Rect, up: bool, shaft: f32, tones: Tones) {
    let rect = snap(painter, rect);
    let (half, high) = (rect.width() / 2.0, rect.height());
    let inside = |x: f32, y: f32| {
        let from_tip = if up { y } else { high - y };
        let reach = if from_tip <= half + EDGE {
            from_tip
        } else {
            shaft / 2.0
        };
        (x - half).abs() <= reach + EDGE
    };
    sign(painter, rect, inside, tones);
}

/// A thin angle that fills `rect`.
pub fn chevron(painter: &Painter, rect: Rect, up: bool, color: Color32) {
    let rect = snap(painter, rect);
    let (half, high) = (rect.width() / 2.0, rect.height());
    let thick = line_width(painter, 1.0) * 1.3;
    let inside = |x: f32, y: f32| {
        let from_tip = if up { y } else { high - y };
        let edge = (x - half).abs() / half * (high - thick);
        (edge..edge + thick).contains(&from_tip)
    };
    sign(painter, rect, inside, [color; 3]);
}

/// The size of the bent arrow of the return key.
pub const RETURN: eframe::egui::Vec2 = vec2(14.0, 9.0);

/// The bent arrow of the return key, engraved by its tones.
pub fn return_key(painter: &Painter, rect: Rect, tones: Tones) {
    let inside = |x: f32, y: f32| {
        let head = x < 5.0 && (y - 5.0).abs() <= x * 0.8;
        let bar = (4.0..14.0).contains(&x) && (3.0..7.0).contains(&y);
        let post = (10.0..14.0).contains(&x) && y < 7.0;
        head || bar || post
    };
    sign(painter, rect, inside, tones);
}

/// Pairs of lines across the middle of a thumb, where it has room for them.
pub fn ridges(painter: &Painter, rect: Rect, pairs: usize, width: f32, colors: [Color32; 2]) {
    let line = line_width(painter, 1.0);
    let high = 2.0 * pairs as f32 * line;
    if rect.height() < high + 4.0 {
        return;
    }
    let min = rect.center() - vec2(width, high) / 2.0;
    let place = snap(painter, Rect::from_min_size(min, vec2(width, high)));
    for row in 0..2 * pairs {
        let top = place.top() + row as f32 * line;
        let ridge = Rect::from_x_y_ranges(place.x_range(), top..=top + line);
        fill(painter, ridge, colors[row % 2]);
    }
}

/// How densely the second colour of a pattern is set on the first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Weave {
    /// Every other dot.
    Half,
    /// One dot in four.
    Quarter,
}

/// Fills `rect` with a pattern of dots as large as a thin line.
pub fn stipple(painter: &Painter, rect: Rect, weave: Weave, [ground, dots]: [Color32; 2]) {
    let rect = snap(painter, rect);
    let wide = match weave {
        Weave::Half => 2,
        Weave::Quarter => 4,
    };
    let ctx = painter.ctx();
    let id = Id::unique(("stipple", weave, ground, dots));
    let kept = ctx.data(|data| data.get_temp::<TextureHandle>(id));
    // One picture of the smallest part, which the screen repeats, instead of every dot.
    let texture = kept.unwrap_or_else(|| {
        let mut image = ColorImage::filled([wide, 2], ground);
        image[(0, 0)] = dots;
        image[(wide / 2, 1)] = dots;
        let options = TextureOptions {
            wrap_mode: TextureWrapMode::Repeat,
            ..TextureOptions::NEAREST
        };
        let texture = ctx.load_texture("stipple", image, options);
        ctx.data_mut(|data| data.insert_temp(id, texture.clone()));
        texture
    });
    let dot = line_width(painter, 1.0);
    let size = rect.size() / dot / vec2(wide as f32, 2.0);
    let mut mesh = Mesh::with_texture(texture.id());
    let uv = Rect::from_min_max(pos2(0.0, 0.0), size.to_pos2());
    mesh.add_rect_with_uv(rect, uv, Color32::WHITE);
    painter.add(mesh);
}
