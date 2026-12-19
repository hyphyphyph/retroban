//! The controls of the active theme. Each takes the rectangle it fills.

use std::sync::Arc;

use eframe::egui::emath::GuiRounding;
use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{
    Align2, Color32, FontId, Frame, Galley, Id, Mesh, Painter, Pos2, Rect, Response, Role, Sense,
    Stroke, StrokeKind, TextEdit, Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2,
};
use eframe::egui::{Label, RichText};

use super::buttons::{self, Grain, Part, RADIO_RADIUS, State};
use super::signs;
use super::theme::{self, CONTROL_HEIGHT, Desktop, LIGHT, Theme};
use super::title_bar;

const BUTTON_PADDING: f32 = 12.0;

/// `rect` with its sides on whole pixels of the screen.
///
/// The interface is measured in points, and on a screen with a scale like 175% these
/// fall between pixels. Without this, lines of one width differ by a pixel.
pub fn snap(painter: &Painter, rect: Rect) -> Rect {
    rect.round_to_pixels(painter.pixels_per_point())
}

/// The width of a line, as a whole number of pixels of the screen.
pub fn line_width(painter: &Painter, width: f32) -> f32 {
    let scale = painter.pixels_per_point();
    (width * scale).round().max(1.0) / scale
}

/// What is left of `rect` inside a line of `width` along its sides.
pub fn inside(painter: &Painter, rect: Rect, width: f32) -> Rect {
    snap(painter, rect).shrink(line_width(painter, width))
}

/// A rectangle in the middle of `rect`, as near to `size` as leaves whole pixels that
/// are equal on opposite sides.
pub fn centred(painter: &Painter, rect: Rect, size: f32) -> Rect {
    let scale = painter.pixels_per_point();
    let rect = snap(painter, rect);
    let margin = (rect.size() - Vec2::splat(size)) / 2.0;
    // A margin of half a pixel is to fall the same way on all sides, whatever the error
    // of the calculation.
    let pixels = (margin * scale - Vec2::splat(0.01)).round();
    rect.shrink2(pixels / scale)
}

pub fn fill(painter: &Painter, rect: Rect, color: Color32) {
    painter.rect_filled(snap(painter, rect), 0.0, color);
}

pub fn outline(painter: &Painter, rect: Rect, width: f32, color: Color32) {
    let stroke = Stroke::new(line_width(painter, width), color);
    painter.rect_stroke(snap(painter, rect), 0.0, stroke, StrokeKind::Inside);
}

/// Paints one line of text and returns the place of its row.
pub fn text(
    painter: &Painter,
    at: Pos2,
    anchor: Align2,
    text: &str,
    font: FontId,
    color: Color32,
) -> Rect {
    let row = painter.layout_no_wrap(text.to_owned(), font, color);
    let rect = anchor.anchor_size(at, row.size());
    galley(painter, rect.min, row);
    rect
}

pub fn galley(painter: &Painter, min: Pos2, galley: Arc<Galley>) {
    let min = min.round_to_pixels(painter.pixels_per_point());
    painter.galley(min, galley, theme::of(painter.ctx()).ink);
}

/// The thin edges of `rect`, lit or shadowed at the top left and the bottom right.
///
/// Where the two meet they are cut diagonally, a pixel of the screen at a time.
pub fn edges(painter: &Painter, rect: Rect, top_left: Color32, bottom_right: Color32) {
    let width = line_width(painter, theme::of(painter.ctx()).edge);
    edges_of(painter, rect, width, top_left, bottom_right);
}

/// The same for edges of any `width` in whole pixels.
pub fn edges_of(
    painter: &Painter,
    rect: Rect,
    width: f32,
    top_left: Color32,
    bottom_right: Color32,
) {
    let pixel = 1.0 / painter.pixels_per_point();
    let mut mesh = Mesh::default();
    let mut ring = snap(painter, rect);
    for _ in 0..(width / pixel).round() as usize {
        mesh.add_colored_rect(ring.with_max_y(ring.top() + pixel), top_left);
        mesh.add_colored_rect(ring.with_max_x(ring.left() + pixel), top_left);
        mesh.add_colored_rect(ring.with_min_y(ring.bottom() - pixel), bottom_right);
        mesh.add_colored_rect(ring.with_min_x(ring.right() - pixel), bottom_right);
        ring = ring.shrink(pixel);
    }
    painter.add(mesh);
}

/// The outlines and edges around a field, from the outside: the colour at the top left
/// and the one at the bottom right.
fn rims(look: &Theme) -> Vec<(Color32, Color32)> {
    let mix = buttons::mix;
    match look.desktop {
        Desktop::Photon => vec![(look.outline, look.outline), (look.dark_edge, look.field)],
        Desktop::Indigo => vec![
            (look.dark_edge, look.light_edge),
            (look.outline, look.panel),
            (Color32::BLACK, Color32::BLACK),
        ],
        // The bevel has the shades of the field itself.
        Desktop::Motif => vec![(
            mix(look.field, Color32::BLACK, 0.4),
            mix(look.field, Color32::BLACK, 0.2),
        )],
        Desktop::Next => vec![
            (look.dark_edge, look.light_edge),
            (look.outline, look.panel),
        ],
        Desktop::Warp => vec![
            (look.dark_edge, look.light_edge),
            // Its outline is a light line in the dark, and no shadow.
            (look.pick(look.outline, Color32::BLACK), look.panel),
        ],
        Desktop::Platinum => vec![(look.trough, look.light_edge), (look.outline, look.outline)],
        Desktop::Charcoal => vec![(look.trough, look.light_edge), (look.outline, look.outline)],
        Desktop::Be => vec![
            (look.outline, look.outline),
            (mix(look.field, look.dark_edge, 0.5), look.field),
        ],
        Desktop::Windows2000 => vec![
            (look.dark_edge, look.light_edge),
            (look.outline, look.panel),
        ],
        Desktop::Amiga => vec![(look.light_edge, look.light_edge)],
        Desktop::Luna => {
            let color = buttons::luna_outline(look);
            vec![(color, color)]
        }
        Desktop::Windows3
        | Desktop::Plex
        | Desktop::Macintosh
        | Desktop::Compact
        | Desktop::Kde
        | Desktop::Bluecurve
        | Desktop::Manager => {
            vec![(look.outline, look.outline)]
        }
    }
}

/// The width of the outlines and edges around a field.
pub fn rim_width(look: &Theme) -> f32 {
    rims(look).len() as f32 * look.line
}

/// A text field. Returns the part that is free for the contents.
pub fn field(painter: &Painter, rect: Rect) -> Rect {
    sunken(painter, rect, theme::of(painter.ctx()).field)
}

/// A surface in the manner of the fields of the theme, for fields and lists.
pub fn sunken(painter: &Painter, rect: Rect, color: Color32) -> Rect {
    let look = theme::of(painter.ctx());
    let line = line_width(painter, look.line);
    let mut free = snap(painter, rect);
    fill(painter, free, color);
    for (top_left, bottom_right) in rims(look) {
        edges_of(painter, free, line, top_left, bottom_right);
        free = free.shrink(line);
    }
    free
}

/// A raised panel surface, whose outline tells that it is hovered.
pub fn face(painter: &Painter, rect: Rect, corner: f32, hovered: bool) {
    let look = theme::of(painter.ctx());
    let rect = snap(painter, rect);
    let line = line_width(painter, look.line);
    let frame = if hovered { look.active } else { look.outline };
    match look.desktop {
        // Their raised parts have no outline.
        Desktop::Motif | Desktop::Next | Desktop::Warp => {
            fill(painter, rect, look.panel);
            if look.desktop == Desktop::Next {
                edges_of(painter, rect, line, look.light_edge, look.outline);
                let inner = rect.shrink(line);
                edges_of(painter, inner, line, look.panel, look.dark_edge);
            } else {
                edges(painter, rect, look.light_edge, look.dark_edge);
            }
            if hovered {
                outline(painter, rect, look.line, look.active);
            }
        }
        Desktop::Indigo => {
            fill(painter, rect, frame);
            buttons::bevel(painter, rect.shrink(line), look, look.panel, false);
        }
        Desktop::Platinum | Desktop::Charcoal => {
            fill(painter, rect, frame);
            buttons::soft(painter, rect.shrink(line), 0.0, look, look.panel, false);
        }
        Desktop::Macintosh => {
            fill(painter, rect, frame);
            fill(painter, rect.shrink(line), look.panel);
            if hovered {
                outline(
                    painter,
                    rect.shrink(line),
                    look.line,
                    buttons::lavender(look),
                );
            }
        }
        Desktop::Plex => {
            painter.rect_filled(rect, corner, frame);
            let inner = corner - look.line;
            painter.rect_filled(rect.shrink(line), inner, look.light_edge);
            painter.rect_filled(rect.shrink(2.0 * line), inner - look.line, look.panel);
        }
        Desktop::Photon | Desktop::Windows3 => {
            fill(painter, rect, frame);
            let inner = rect.shrink(line);
            fill(painter, inner, look.panel);
            edges(painter, inner, look.light_edge, look.dark_edge);
        }
        Desktop::Compact => {
            fill(painter, rect, frame);
            fill(painter, rect.shrink(line), look.panel);
        }
        Desktop::Windows2000 => {
            buttons::relief(painter, rect, look, look.panel, false);
            if hovered {
                outline(painter, rect, look.line, look.active);
            }
        }
        Desktop::Amiga => buttons::framed(painter, rect, look, frame, look.panel),
        Desktop::Be | Desktop::Kde | Desktop::Bluecurve | Desktop::Manager => {
            fill(painter, rect, frame);
            // Presentation Manager has white windows, and grey parts raised from them.
            let surface = match look.desktop {
                Desktop::Manager => look.button,
                _ => look.panel,
            };
            buttons::relief(painter, rect.shrink(line), look, surface, false);
        }
        Desktop::Luna => {
            let around = if hovered {
                frame
            } else {
                buttons::luna_outline(look)
            };
            fill(painter, rect, around);
            fill(painter, rect.shrink(line), look.field);
        }
    }
}

/// The panel of a menu and of the list of an option menu. Returns the place of its rows.
pub fn menu_panel(painter: &Painter, rect: Rect) -> Rect {
    let look = theme::of(painter.ctx());
    let rect = snap(painter, rect);
    if let Some(color) = look.shadow {
        let offset = Vec2::splat(line_width(painter, 1.0));
        fill(painter, rect.translate(offset), color);
    }
    face(painter, rect, 0.0, false);
    if look.desktop == Desktop::Amiga {
        buttons::framed(painter, rect, look, look.outline, look.field);
    } else if matches!(
        look.desktop,
        Desktop::Windows3 | Desktop::Plex | Desktop::Manager
    ) {
        // Their menus are as white as their fields.
        fill(painter, inside(painter, rect, look.line), look.field);
    }
    rect.shrink(menu_rim(painter, look))
}

/// From the outside of a menu to its rows.
pub fn menu_rim(painter: &Painter, look: &Theme) -> f32 {
    let lines = match look.desktop {
        Desktop::Windows3
        | Desktop::Macintosh
        | Desktop::Motif
        | Desktop::Warp
        | Desktop::Compact
        | Desktop::Luna
        | Desktop::Manager => 1.0,
        Desktop::Photon
        | Desktop::Plex
        | Desktop::Next
        | Desktop::Be
        | Desktop::Windows2000
        | Desktop::Amiga
        | Desktop::Kde
        | Desktop::Bluecurve => 2.0,
        Desktop::Indigo | Desktop::Platinum | Desktop::Charcoal => 3.0,
    };
    lines * line_width(painter, look.line)
}

/// Paints a row of a menu and returns the colour of its text. A row stands out when it
/// is the current one, or when it is under the pointer in a menu without one.
pub fn menu_row(painter: &Painter, row: Rect, on: bool) -> Color32 {
    let look = theme::of(painter.ctx());
    let line = line_width(painter, look.line);
    let row = snap(painter, row);
    match look.desktop {
        // Motif raises the row instead of colouring it.
        Desktop::Indigo | Desktop::Motif => {
            if on {
                edges_of(painter, row, line, look.light_edge, look.dark_edge);
            }
            look.ink
        }
        // Every row of a menu of NeXT is a raised part.
        Desktop::Next => {
            fill(painter, row, if on { look.selection } else { look.panel });
            edges_of(painter, row, line, look.light_edge, look.dark_edge);
            if on { look.selected_ink } else { look.ink }
        }
        _ if on => {
            fill(painter, row, look.selection);
            look.selected_ink
        }
        _ => look.ink,
    }
}

/// The bar above a list that names it. Returns the colour of its text.
pub fn header(painter: &Painter, rect: Rect) -> Color32 {
    let look = theme::of(painter.ctx());
    let rect = snap(painter, rect);
    let line = line_width(painter, look.line);
    match look.desktop {
        Desktop::Photon => {
            fill(painter, rect, look.outline);
            let inner = rect.shrink(line);
            buttons::shaded(painter, inner, look, false, Grain::Down);
            look.label
        }
        Desktop::Next => {
            fill(painter, rect, look.dark_edge);
            edges_of(painter, rect, line, look.dark_edge, look.light_edge);
            edges_of(
                painter,
                rect.shrink(line),
                line,
                look.outline,
                look.dark_edge,
            );
            LIGHT
        }
        Desktop::Platinum => {
            fill(painter, rect, look.outline);
            let inner = rect.shrink(line);
            fill(painter, inner, look.trough);
            let dark = buttons::mix(look.trough, look.shade(), look.pick(0.15, 0.5));
            edges_of(painter, inner, line, look.trough, dark);
            look.label
        }
        Desktop::Indigo => {
            fill(painter, rect, look.panel);
            edges_of(painter, rect, line, look.light_edge, look.dark_edge);
            look.label
        }
        Desktop::Luna => {
            buttons::relief(painter, rect, look, look.panel, false);
            look.label
        }
        Desktop::Charcoal => {
            fill(painter, rect, look.outline);
            let color = look.pick(buttons::hex(0xEEEEEE), look.button);
            fill(painter, rect.shrink(line), color);
            look.label
        }
        Desktop::Compact | Desktop::Amiga => {
            // A plain bar closed by a line.
            fill(painter, rect, look.panel);
            let below = rect.with_min_y(rect.bottom() - line);
            fill(painter, below, plain_line(look).unwrap_or(look.outline));
            look.label
        }
        _ => {
            face(painter, rect, look.corner, false);
            look.label
        }
    }
}

/// Whether the name on a header stands in its middle.
pub fn centred_headers(look: &Theme) -> bool {
    matches!(
        look.desktop,
        Desktop::Photon | Desktop::Next | Desktop::Platinum
    )
}

/// The colour of the single line that divides a flat window, where the theme has those.
pub fn plain_line(look: &Theme) -> Option<Color32> {
    match look.desktop {
        Desktop::Windows3 | Desktop::Macintosh | Desktop::Compact | Desktop::Manager => {
            Some(look.outline)
        }
        Desktop::Amiga => Some(look.light_edge),
        _ => None,
    }
}

/// The line between the toolbar and the board.
pub fn groove(painter: &Painter, rect: Rect) {
    let look = theme::of(painter.ctx());
    let rect = snap(painter, rect);
    if let Some(color) = plain_line(look) {
        // These have flat windows, divided by plain lines.
        fill(painter, rect, look.panel);
        let line = line_width(painter, look.line);
        return fill(painter, rect.with_max_y(rect.top() + line), color);
    }
    let dark = line_width(painter, look.groove / 2.0);
    fill(painter, rect, look.light_edge);
    fill(painter, rect.with_max_y(rect.top() + dark), look.dark_edge);
}

/// Keyboard focus, just inside an outline of `line` pixels around `rect`, whose
/// corners are rounded by `corner`.
pub fn focus_outline(painter: &Painter, rect: Rect, corner: f32, line: f32, color: Color32) {
    let look = theme::of(painter.ctx());
    painter.rect_stroke(
        inside(painter, rect, line),
        (corner - line).max(0.0),
        Stroke::new(line_width(painter, look.line), color),
        StrokeKind::Inside,
    );
}

/// The panel of a dialog. Returns the area below its title bar.
///
/// `covered` tells that another dialog stands above it.
pub fn dialog_panel(ui: &Ui, rect: Rect, title: &str, covered: bool) -> Rect {
    let look = theme::of(ui.ctx());
    let painter = ui.painter();
    // Unlike the window, a dialog has no border from the desktop.
    let ground = match look.desktop {
        // Its requesters are dark.
        Desktop::Amiga => look.field,
        _ => look.panel,
    };
    fill(painter, rect, ground);
    outline(painter, rect, look.line, look.outline);
    let border = inside(painter, rect, look.line);
    let active = !covered && ui.input(|i| i.focused);
    let (lit, dark) = title_bar::frame(look, active);
    edges(painter, border, lit, dark);
    let inner = inside(painter, border, look.edge);
    title_bar::paint(painter, inner, title, active, false).body
}

/// The height that the frame and the title bar add to the body of a dialog.
pub fn dialog_frame(look: &Theme) -> f32 {
    2.0 * look.frame() + look.title_bar_height()
}

/// The width of one line of text.
pub fn width_of(ui: &Ui, text: &str, font: FontId) -> f32 {
    let painter = ui.painter();
    let row = painter.layout_no_wrap(text.to_owned(), font, Color32::PLACEHOLDER);
    row.size().x.ceil()
}

pub fn button_width(ui: &Ui, label: &str) -> f32 {
    let font = theme::of(ui.ctx()).button();
    width_of(ui, label, font) + 2.0 * BUTTON_PADDING
}

/// A push button in the style of the theme.
pub fn button(ui: &mut Ui, rect: Rect, label: &str, enabled: bool) -> Response {
    push_button(ui, rect, label, enabled, State::default())
}

/// The push button of a dialog that Enter stands for.
pub fn default_button(ui: &mut Ui, rect: Rect, label: &str, enabled: bool) -> Response {
    let state = State {
        default: true,
        ..State::default()
    };
    push_button(ui, rect, label, enabled, state)
}

/// A push button of the toolbar, which some desktops keep flat.
pub fn toolbar_button(ui: &mut Ui, rect: Rect, label: &str, enabled: bool) -> Response {
    let state = State {
        flat: true,
        ..State::default()
    };
    push_button(ui, rect, label, enabled, state)
}

/// Shows a push button of the kind that `kind` tells.
fn push_button(ui: &mut Ui, rect: Rect, label: &str, enabled: bool, kind: State) -> Response {
    let look = theme::of(ui.ctx());
    let response = control(ui, rect, label, enabled);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label));
    let painter = ui.painter();
    let state = State {
        default: kind.default,
        flat: kind.flat,
        ..State::of(&response, enabled)
    };
    let face = buttons::face(painter, rect, Part::Push, state);
    let ink = face.ink;
    let mut center = rect.center() + face.shift;
    if kind.default && look.desktop == Desktop::Next {
        center.x -= signs::RETURN.x / 2.0 + 2.0;
        let right = rect.right_center() + face.shift - vec2(7.0, 0.0);
        let min = right - vec2(signs::RETURN.x, signs::RETURN.y / 2.0);
        let dark = if enabled { look.outline } else { look.faint };
        let tones = [dark, look.button, look.light_edge];
        signs::return_key(painter, Rect::from_min_size(min, signs::RETURN), tones);
    }
    let anchor = Align2::CENTER_CENTER;
    if !enabled && look.desktop == Desktop::Photon {
        // A disabled label is engraved.
        let below = center + Vec2::splat(line_width(painter, 1.0));
        text(
            painter,
            below,
            anchor,
            label,
            look.button(),
            look.light_edge,
        );
    }
    if !enabled && look.desktop == Desktop::Compact {
        // With black and white alone, grey is every other dot of the label.
        let row = text(painter, center, anchor, label, look.button(), look.ink);
        let colors = [Color32::TRANSPARENT, look.button];
        signs::stipple(painter, row, signs::Weave::Half, colors);
        return response;
    }
    text(painter, center, anchor, label, look.button(), ink);
    response
}

pub fn control(ui: &mut Ui, rect: Rect, name: &str, enabled: bool) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    ui.interact(rect, ui.scope_id().with(("control", name)), sense)
}

/// Lays a radio group out side by side and returns the choice that was clicked.
pub fn radio_group<T: Copy + PartialEq>(
    ui: &mut Ui,
    min: Pos2,
    options: &[T],
    selected: T,
    label: impl Fn(T) -> &'static str,
    name: impl Fn(T) -> String,
) -> Option<T> {
    const PADDING: f32 = 5.0;
    const LABEL_GAP: f32 = 6.0;
    const GAP: f32 = 12.0;
    let look = theme::of(ui.ctx());
    let mut clicked = None;
    let mut min = min - vec2(PADDING, 0.0);
    for option in options {
        let (on, label, name) = (*option == selected, label(*option), name(*option));
        let label_left = PADDING + 2.0 * RADIO_RADIUS + LABEL_GAP;
        let width = label_left + width_of(ui, label, look.button()) + PADDING;
        let rect = Rect::from_min_size(min, vec2(width, CONTROL_HEIGHT));
        min.x = rect.right() + GAP;

        let response = control(ui, rect, &name, true);
        response.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, on, &name));
        let painter = ui.painter();
        let center = rect.left_center() + vec2(PADDING + RADIO_RADIUS, 0.0);
        buttons::radio_mark(painter, center, on, State::of(&response, true));
        text(
            painter,
            rect.left_center() + vec2(label_left, 0.0),
            Align2::LEFT_CENTER,
            label,
            look.button(),
            look.ink,
        );
        if response.clicked() {
            clicked = Some(*option);
        }
    }
    clicked
}

/// A single-line field.
pub fn text_field(
    ui: &mut Ui,
    rect: Rect,
    id: Id,
    text: &mut String,
    hint: &str,
    name: &str,
) -> Response {
    let look = theme::of(ui.ctx());
    field(ui.painter(), rect);
    // Any lower and egui makes the editor taller than this, which moves the text down.
    let inner = rect.shrink2(vec2(7.0, look.line));
    let response = place(ui, inner, |ui| {
        sharpen_cursor(ui);
        ui.add(
            TextEdit::singleline(text)
                .id(id)
                .text_color(look.ink)
                .frame(Frame::NONE)
                .hint_text(RichText::new(hint).color(look.faint))
                .desired_width(inner.width())
                .min_size(inner.size())
                .align(Align2::LEFT_CENTER),
        )
    });
    set_name(ui, id, name);
    field_marks(ui, rect, &response);
    response
}

pub fn set_name(ui: &Ui, id: Id, name: &str) {
    ui.ctx()
        .accesskit_node_builder(id, |node| node.set_label(name));
}

/// Marks a field that is under the pointer or has keyboard focus, beside its cursor.
pub fn field_marks(ui: &Ui, rect: Rect, response: &Response) {
    let look = theme::of(ui.ctx());
    if response.hovered() {
        outline(ui.painter(), rect, look.line, look.active);
    }
    if !response.has_focus() {
        return;
    }
    match look.desktop {
        Desktop::Platinum => {
            // A broad ring around the field.
            let width = 2.0 * line_width(ui.painter(), look.line);
            let around = snap(ui.painter(), rect).expand(width / 2.0);
            buttons::ring(ui.painter(), around, 2.0, width, look.active);
        }
        Desktop::Charcoal => {
            let width = 2.0 * line_width(ui.painter(), look.line);
            let around = snap(ui.painter(), rect).expand(width / 2.0);
            let color = look.pick(look.active, buttons::hex(0x9999CC));
            buttons::ring(ui.painter(), around, 2.0, width, color);
        }
        Desktop::Motif | Desktop::Be => outline(ui.painter(), rect, look.line, look.active),
        Desktop::Photon
        | Desktop::Amiga
        | Desktop::Kde
        | Desktop::Bluecurve
        | Desktop::Luna
        | Desktop::Manager => focus_outline(ui.painter(), rect, 0.0, look.line, look.active),
        // The others show no more than the text cursor.
        _ => {}
    }
}

/// Gives the text cursor of the fields in `ui` a sharp line.
pub fn sharpen_cursor(ui: &mut Ui) {
    let width = line_width(ui.painter(), 1.0);
    ui.visuals_mut().text_cursor.stroke.width = width;
}

/// Runs `add` in a child of `ui` that fills `rect`.
pub fn place<R>(ui: &mut Ui, rect: Rect, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.scope_builder(UiBuilder::new().max_rect(rect), add).inner
}

/// Text that a screen reader reads too, centred on the left edge of `rect`.
pub fn label(ui: &mut Ui, rect: Rect, text: &str, font: FontId, color: Color32) {
    let galley = wrapped(ui, text, font, color, rect.width(), usize::MAX);
    let top = rect.center().y - galley.size().y / 2.0;
    paint_label(ui, pos2(rect.left(), top), galley);
}

pub fn paint_label(ui: &mut Ui, min: Pos2, galley: Arc<Galley>) {
    let min = min.round_to_pixels(ui.pixels_per_point());
    let rect = Rect::from_min_size(min, galley.size());
    place(ui, rect, |ui| ui.add(Label::new(galley).extend()));
}

/// Lays text out in at most `rows` rows, ending a cut text with an ellipsis.
pub fn wrapped(
    ui: &Ui,
    text: &str,
    font: FontId,
    color: Color32,
    width: f32,
    rows: usize,
) -> Arc<Galley> {
    let mut job = LayoutJob::simple(text.to_owned(), font, color, width);
    job.wrap.max_rows = rows;
    ui.painter().layout_job(job)
}

/// Lays the text of a menu out like a name.
pub fn menu_text(ui: &Ui, text: &str, color: Color32, width: f32) -> Arc<Galley> {
    let look = theme::of(ui.ctx());
    let mut format = TextFormat::simple(look.menu(), color);
    format.italics = look.slanted_menus();
    let mut job = LayoutJob::single_section(text.to_owned(), format);
    job.wrap.max_width = width;
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    ui.painter().layout_job(job)
}

/// Lays a name out in one row, cut at any letter where there is no more room.
pub fn cut(ui: &Ui, text: &str, font: FontId, color: Color32, width: f32) -> Arc<Galley> {
    let mut job = LayoutJob::simple(text.to_owned(), font, color, width);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    ui.painter().layout_job(job)
}
