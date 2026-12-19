//! A scrolling list or text in a field, with the scroll bar of the theme.

use eframe::egui::{
    Color32, Context, Id, Painter, Rect, Role, ScrollArea, Sense, Ui, Vec2, WidgetInfo,
    containers::scroll_area::{DragScroll, ScrollBarVisibility, ScrollSource},
    emath::GuiRounding,
    pos2, vec2,
};

use super::buttons::{
    self, Grain, Part, State, bevel, graded_across, lights, mix, relief, rounded, shaded,
    small_arrow, soft, wedge,
};
use super::signs::{self, Weave, ridges, stipple};
use super::theme::{self, Desktop};
use super::title_bar::mac_line;
use super::widgets::{centred, edges_of, fill, line_width, outline, place, snap, sunken};

const MIN_THUMB: f32 = 18.0;
const STEP: f32 = 36.0;
const REPEAT_DELAY: f64 = 0.35;
const REPEAT_SPEED: f32 = 420.0;
/// The same for an arrow that scrolls by a page, in pages.
const PAGES_PER_SECOND: f32 = 4.0;

/// The room between a list and a scroll bar that stands beside it.
const APART: f32 = 4.0;

pub struct Pane<R> {
    pub inner: R,
    /// The field, with its outline.
    pub well: Rect,
    /// The part that shows the contents.
    pub view: Rect,
}

/// Scrolls a pane by `delta` from the next frame on.
pub fn scroll_by(ui: &Ui, id: Id, delta: f32) {
    let current = ui.data(|data| data.get_temp::<f32>(id.with("offset")));
    request(ui, id, current.unwrap_or(0.0) + delta);
}

/// Scrolls a pane back to its top from the next frame on.
pub fn scroll_to_top(ctx: &Context, id: Id) {
    ctx.data_mut(|data| data.insert_temp(id.with("request"), 0.0_f32));
    ctx.request_repaint();
}

fn request(ui: &Ui, id: Id, offset: f32) {
    ui.data_mut(|data| data.insert_temp(id.with("request"), offset));
    ui.ctx().request_repaint();
}

/// Shows `add` in a list that is filled with `color`.
pub fn pane<R>(
    ui: &mut Ui,
    rect: Rect,
    color: Color32,
    id: Id,
    name: &str,
    add: impl FnOnce(&mut Ui) -> R,
) -> Pane<R> {
    let look = theme::of(ui.ctx());
    let line = line_width(ui.painter(), look.line);
    let whole = snap(ui.painter(), rect);
    let wide = line_width(ui.painter(), look.scrollbar_width);
    let (well, view, bar) = if look.desktop == Desktop::Motif {
        // It stands beside the list.
        let apart = line_width(ui.painter(), APART);
        let bar = whole.with_min_x(whole.right() - wide);
        let well = whole.with_max_x(bar.left() - apart);
        (well, sunken(ui.painter(), well, color), bar)
    } else {
        let free = sunken(ui.painter(), whole, color);
        let (view, bar, between) = if look.desktop == Desktop::Next {
            let bar = free.with_max_x(free.left() + wide);
            let view = free.with_min_x(bar.right() + line);
            (
                view,
                bar,
                Rect::from_x_y_ranges(bar.right()..=view.left(), free.y_range()),
            )
        } else {
            let bar = free.with_min_x(free.right() - wide);
            let view = free.with_max_x(bar.left() - line);
            (
                view,
                bar,
                Rect::from_x_y_ranges(view.right()..=bar.left(), free.y_range()),
            )
        };
        let between_color = match look.desktop {
            Desktop::Warp => look.dark_edge,
            Desktop::Indigo => mix(look.button, look.light_edge, 0.5),
            Desktop::Plex => look.field,
            Desktop::Amiga => look.light_edge,
            // Their bars have no line beside them.
            Desktop::Windows2000 | Desktop::Luna => color,
            _ => look.outline,
        };
        fill(ui.painter(), between, between_color);
        (whole, view, bar)
    };

    let mut area = ScrollArea::vertical()
        .id_salt(id)
        .auto_shrink(false)
        .animated(false)
        .scroll_bar_visibility(ScrollBarVisibility::AlwaysHidden)
        .scroll_source(ScrollSource {
            scroll_bar: false,
            drag: DragScroll::Never,
            mouse_wheel: true,
        });
    if let Some(offset) = ui.data_mut(|data| data.remove_temp::<f32>(id.with("request"))) {
        area = area.vertical_scroll_offset(offset.max(0.0));
    }
    let output = place(ui, view, |ui| area.show(ui, add));

    let scroll = Scroll {
        offset: output.state.clamped_offset().y,
        shown: output.inner_rect.height(),
        max: (output.content_size.y - output.inner_rect.height()).max(0.0),
    };
    ui.data_mut(|data| data.insert_temp(id.with("offset"), scroll.offset));
    if let Some(offset) = scroll_bar(ui, bar, id, name, &scroll) {
        request(ui, id, offset.clamp(0.0, scroll.max));
    }
    Pane {
        inner: output.inner,
        well,
        view,
    }
}

struct Scroll {
    offset: f32,
    shown: f32,
    max: f32,
}

/// Whether both arrows stand together at the lower end.
fn paired_arrows(desktop: Desktop) -> bool {
    matches!(desktop, Desktop::Next | Desktop::Platinum)
}

/// Paints the scroll bar and returns the offset the user asked for.
fn scroll_bar(ui: &mut Ui, bar: Rect, id: Id, name: &str, scroll: &Scroll) -> Option<f32> {
    let look = theme::of(ui.ctx());
    let line = line_width(ui.painter(), look.line);
    let enabled = scroll.max > 0.5;
    trough(ui.painter(), bar, enabled);
    let bar = if look.desktop == Desktop::Motif {
        edges_of(ui.painter(), bar, line, look.dark_edge, look.light_edge);
        bar.shrink(line)
    } else {
        bar
    };
    if !enabled && paired_arrows(look.desktop) {
        // These show an empty trough when there is nothing to scroll.
        return None;
    }
    // A line divides the parts where they have no edge of their own.
    let divided = matches!(
        look.desktop,
        Desktop::Photon
            | Desktop::Windows3
            | Desktop::Macintosh
            | Desktop::Platinum
            | Desktop::Motif
            | Desktop::Next
            | Desktop::Be
            | Desktop::Compact
            | Desktop::Charcoal
            | Desktop::Kde
            | Desktop::Bluecurve
            | Desktop::Manager
    );
    let apart = if divided { line } else { 0.0 };
    let cell = bar.width();
    let down = bar.with_min_y(bar.bottom() - cell);
    let (up, room) = if paired_arrows(look.desktop) {
        let up = down.translate(vec2(0.0, -cell - apart));
        (up, bar.with_max_y(up.top() - apart))
    } else {
        // BeOS has a second arrow at each end, which scrolls by a page.
        let cells = if look.desktop == Desktop::Be {
            2.0
        } else {
            1.0
        };
        let ends = cells * (cell + apart);
        let room = Rect::from_x_y_ranges(bar.x_range(), bar.top() + ends..=bar.bottom() - ends);
        (bar.with_max_y(bar.top() + cell), room)
    };
    let mut arrows = vec![(up, -STEP, "up"), (down, STEP, "down")];
    if look.desktop == Desktop::Be {
        let step = vec2(0.0, cell + apart);
        arrows.push((up.translate(step), -scroll.shown, "page up"));
        arrows.push((down.translate(-step), scroll.shown, "page down"));
    }
    let outlined = divided && !matches!(look.desktop, Desktop::Motif | Desktop::Next);
    let divide = |painter: &Painter, rect: Rect| {
        if outlined {
            let around = rect.expand2(vec2(0.0, line));
            fill(painter, around.intersect(bar), look.outline);
            if look.desktop == Desktop::Be && look.dark {
                // In the dark the parts have a light outline of their own.
                fill(painter, rect, look.light_edge);
            }
        }
    };

    let scale = ui.pixels_per_point();
    let mut target = None;
    if enabled {
        let height = match look.desktop {
            // Their thumbs are boxes of one size.
            Desktop::Windows3 | Desktop::Macintosh | Desktop::Compact => cell,
            _ => (room.height() * scroll.shown / (scroll.shown + scroll.max)).max(MIN_THUMB),
        };
        let height = height.min(room.height()).round_to_pixels(scale);
        let travel = (room.height() - height).max(1.0);
        let top = room.top() + travel * (scroll.offset / scroll.max).clamp(0.0, 1.0);
        let thumb = Rect::from_min_size(
            pos2(room.left(), top.round_to_pixels(scale)),
            vec2(room.width(), height),
        );

        // Scroll bars take clicks and drags but stay out of the Tab order.
        let page = ui.interact(room, id.with("trough"), Sense::CLICK);
        if page.clicked()
            && let Some(pos) = page.interact_pointer_pos()
        {
            let direction = if pos.y < thumb.top() { -1.0 } else { 1.0 };
            target = Some(scroll.offset + direction * scroll.shown);
        }
        let grip = ui.interact(thumb, id.with("thumb"), Sense::CLICK | Sense::DRAG);
        if grip.dragged() {
            target = Some(scroll.offset + grip.drag_delta().y * scroll.max / travel);
        }
        divide(ui.painter(), thumb);
        thumb_face(ui.painter(), thumb, grip.hovered() || grip.dragged());
    } else if matches!(
        look.desktop,
        Desktop::Photon | Desktop::Indigo | Desktop::Motif
    ) {
        // With nothing to scroll, the thumb fills its trough.
        divide(ui.painter(), room);
        thumb_face(ui.painter(), room, false);
    }
    for (rect, step, part) in arrows {
        let page = step.abs() > STEP;
        let sense = if enabled {
            Sense::CLICK
        } else {
            Sense::hover()
        };
        let response = ui.interact(rect, id.with(part), sense);
        response.widget_info(|| {
            WidgetInfo::labeled(Role::Button, enabled, format!("Scroll {name} {part}"))
        });
        divide(ui.painter(), rect);
        let state = State::of(&response, enabled);
        arrow_face(ui.painter(), rect, step < 0.0, page, state);
        // The end of a long press is a click too, and is not to scroll once more.
        let repeated = response.id.with("repeated");
        if response.clicked() {
            if ui.data(|data| data.get_temp::<bool>(repeated)).is_none() {
                target = Some(scroll.offset + step);
            }
        } else if enabled && response.is_pointer_button_down_on() {
            ui.ctx().request_repaint();
            let held = ui.input(|i| i.pointer.press_start_time().map(|start| i.time - start));
            if held.is_some_and(|held| held > REPEAT_DELAY) {
                let speed = if page {
                    PAGES_PER_SECOND * step.abs()
                } else {
                    REPEAT_SPEED
                };
                let moved = speed * ui.input(|i| i.stable_dt.min(0.1));
                target = Some(scroll.offset + step.signum() * moved);
                ui.data_mut(|data| data.insert_temp(repeated, true));
            }
        } else {
            ui.data_mut(|data| data.remove::<bool>(repeated));
        }
    }
    target
}

fn trough(painter: &Painter, rect: Rect, enabled: bool) {
    let look = theme::of(painter.ctx());
    let line = line_width(painter, look.line);
    match look.desktop {
        Desktop::Next => {
            let colors = [look.panel, look.dark_edge];
            stipple(painter, rect, Weave::Half, colors);
        }
        Desktop::Charcoal if !enabled => fill(painter, rect, mix(look.trough, look.panel, 0.5)),
        Desktop::Macintosh if enabled => {
            let dots = look.pick(
                mix(look.panel, look.outline, 0.53),
                mix(look.trough, Color32::BLACK, 0.5),
            );
            stipple(painter, rect, Weave::Quarter, [look.trough, dots]);
        }
        Desktop::Macintosh => fill(painter, rect, mix(look.trough, look.panel, 0.5)),
        Desktop::Warp => {
            let dots = mix(look.trough, look.dark_edge, look.pick(0.2, 0.6));
            stipple(painter, rect, Weave::Half, [look.trough, dots]);
        }
        Desktop::Plex => {
            let (deep, light) = look.pick(
                (look.trough, look.field),
                (look.trough, mix(look.trough, look.light_edge, 0.45)),
            );
            graded_across(painter, rect, |at| mix(deep, light, (at * 1.4).min(1.0)));
        }
        Desktop::Platinum => {
            fill(painter, rect, look.trough);
            let (lit, dark) = (look.panel, look.dark_edge);
            edges_of(painter, rect, line, dark, lit);
        }
        Desktop::Compact => {
            stipple(painter, rect, Weave::Quarter, [look.trough, look.outline]);
        }
        Desktop::Windows2000 => {
            let pale = look.pick(Color32::WHITE, mix(look.trough, look.light_edge, 0.3));
            stipple(painter, rect, Weave::Half, [pale, look.trough]);
        }
        Desktop::Manager => {
            let dots = mix(look.trough, look.outline, look.pick(0.6, 0.45));
            stipple(painter, rect, Weave::Half, [look.trough, dots]);
        }
        _ => fill(painter, rect, look.trough),
    }
}

/// The lines on the thumbs of System 7.
const MAC_VIOLET: Color32 = Color32::from_rgb(0x66, 0x66, 0x99);

fn thumb_face(painter: &Painter, rect: Rect, hovered: bool) {
    let look = theme::of(painter.ctx());
    let line = line_width(painter, look.line);
    match look.desktop {
        Desktop::Photon => shaded(painter, rect, look, false, Grain::Left),
        Desktop::Indigo => {
            bevel(painter, rect, look, look.button, false);
            let colors = [look.light_edge, look.engraving()];
            ridges(painter, rect, 3, rect.width() - 4.0 * line, colors);
        }
        Desktop::Motif | Desktop::Next => {
            buttons::face(painter, rect, Part::Bar, State::default());
        }
        Desktop::Warp => {
            buttons::face(painter, rect, Part::Bar, State::default());
            ridges(painter, rect, 5, 5.0, [look.engraving(), look.light_edge]);
        }
        Desktop::Windows3 => raised_box(painter, rect, false),
        Desktop::Plex => {
            let body = rect.with_max_x(rect.right() - line);
            rounded(
                painter,
                body,
                look.corner,
                mix(look.outline, look.active, 0.3),
            );
            let inner = body.shrink(line);
            rounded(painter, inner, look.corner - 1.0, look.field);
            graded_across(painter, inner.shrink(line), |at| {
                mix(mix(look.panel, look.field, 0.2), look.field, at)
            });
            let lines = look.pick(
                mix(look.trough, look.outline, 0.4),
                mix(look.outline, look.ink, 0.4),
            );
            let colors = [lines, look.field];
            ridges(painter, rect, 2, 7.0, colors);
        }
        Desktop::Platinum => {
            let lavender = look.pick(
                Color32::from_rgb(0x99, 0x99, 0xBB),
                Color32::from_rgb(0x77, 0x77, 0xAA),
            );
            soft(painter, rect, 0.0, look, lavender, false);
            let colors = [
                look.pick(look.selection, mix(lavender, look.ink, 0.4)),
                mix(lavender, look.engraving(), 0.6),
            ];
            ridges(painter, rect, 4, 6.0, colors);
        }
        Desktop::Macintosh => {
            fill(painter, rect, mix(look.panel, look.outline, 0.34));
            let dark = look.pick(mac_line(look), look.dark_edge);
            edges_of(painter, rect, line, look.light_edge, dark);
            let below = look.pick(MAC_VIOLET, look.dark_edge);
            ridges(painter, rect, 5, 6.0, [look.light_edge, below]);
        }
        Desktop::Be if look.dark => fill(painter, rect.shrink(line), look.button),
        Desktop::Be | Desktop::Windows2000 | Desktop::Kde | Desktop::Manager => {
            relief(painter, rect, look, look.button, false);
        }
        Desktop::Compact => fill(painter, rect, look.button),
        Desktop::Charcoal => {
            let accent = look.pick(look.active, Color32::from_rgb(0x77, 0x77, 0xAA));
            soft(painter, rect, 0.0, look, accent, false);
            let colors = [
                mix(accent, Color32::WHITE, 0.6),
                mix(accent, Color32::BLACK, 0.35),
            ];
            ridges(painter, rect, 3, 6.0, colors);
        }
        Desktop::Amiga => {
            fill(painter, rect, look.button);
            outline(painter, rect, look.line, look.light_edge);
            let wide = rect.width() - 4.0 * line;
            ridges(painter, rect, 3, wide, [look.light_edge, look.button]);
        }
        Desktop::Bluecurve => {
            relief(painter, rect, look, look.button, false);
            // Three short diagonal lines, which fall by a pixel in each column.
            let grip = centred(painter, rect, 9.0);
            let diagonal = |x: f32, y: f32| {
                let along = x + y - 4.5;
                (0.0..9.0).contains(&along) && along.rem_euclid(3.0) < 1.0
            };
            if rect.height() > 13.0 {
                signs::sign(
                    painter,
                    grip,
                    diagonal,
                    [look.pick(look.dark_edge, look.faint); 3],
                );
            }
        }
        Desktop::Luna => {
            buttons::luna_box(painter, rect, State::default());
        }
    }
    if look.desktop == Desktop::Next {
        // A round dimple. Its far side catches the light.
        let center = rect.center();
        painter.circle_filled(center + Vec2::splat(0.75), 2.75, look.light_edge);
        painter.circle_filled(center - Vec2::splat(0.5), 2.75, look.outline);
        painter.circle_filled(center + Vec2::splat(0.25), 2.0, look.dark_edge);
    }
    if hovered {
        outline(painter, rect, look.line, look.active);
    }
}

/// The light box of the scroll bars of Windows 3.1.
fn raised_box(painter: &Painter, rect: Rect, pressed: bool) {
    let look = theme::of(painter.ctx());
    let line = line_width(painter, look.line);
    fill(painter, rect, look.button);
    if pressed {
        edges_of(painter, rect, line, look.dark_edge, look.button);
    } else {
        edges_of(painter, rect, 2.0 * line, look.button, look.dark_edge);
        edges_of(painter, rect, line, look.light_edge, look.dark_edge);
    }
}

/// A button with an arrow at an end of the scroll bar.
/// Two arrows on it tell that it scrolls by a page.
fn arrow_face(painter: &Painter, rect: Rect, up: bool, page: bool, state: State) {
    let look = theme::of(painter.ctx());
    let line = line_width(painter, look.line);
    let ink = if state.disabled { look.faint } else { look.ink };
    let shift = Vec2::splat(if state.pressed { line } else { 0.0 });
    let square = |size: f32| centred(painter, rect, size).translate(shift);
    let plain = State {
        hovered: false,
        ..state
    };
    match look.desktop {
        Desktop::Photon => {
            shaded(painter, rect, look, state.pressed, Grain::Down);
            let sign = small_arrow(painter, rect).translate(shift);
            signs::arrow(painter, sign, up, 4.0, [ink; 3]);
        }
        Desktop::Indigo => {
            bevel(painter, rect, look, look.button, state.pressed);
            let ink = if state.disabled {
                look.pick(look.dark_edge, look.faint)
            } else {
                look.pick(look.outline, look.ink)
            };
            signs::triangle(painter, square(8.0), up, [ink; 3]);
        }
        Desktop::Motif => {
            // The arrow is itself the raised part.
            let (lit, dark) = lights(look, state.pressed);
            let body = if state.hovered {
                mix(look.panel, look.light_edge, 0.5)
            } else {
                look.panel
            };
            signs::triangle(painter, rect, up, [lit, body, dark]);
            return;
        }
        Desktop::Next => {
            buttons::face(painter, rect, Part::Bar, plain);
            signs::triangle(painter, square(8.0), up, [ink; 3]);
        }
        Desktop::Warp => {
            buttons::face(painter, rect, Part::Bar, plain);
            let sign = square(7.0);
            let sign = snap(painter, sign.shrink2(vec2(0.0, 1.0)));
            signs::chevron(painter, sign, up, ink);
        }
        Desktop::Windows3 => {
            raised_box(painter, rect, state.pressed);
            signs::arrow(painter, square(8.0), up, 3.0, [ink; 3]);
        }
        Desktop::Plex => {
            // Only a hollow triangle in the trough.
            let edge = look.pick(
                mix(look.outline, look.active, 0.3),
                mix(look.active, look.ink, 0.4),
            );
            let body = if state.pressed || state.hovered {
                look.selection
            } else {
                look.field
            };
            let faded = look.pick(look.trough, look.outline);
            let edge = if state.disabled { faded } else { edge };
            let sign = square(11.0);
            let sign = snap(painter, sign.shrink2(vec2(0.0, 2.0)));
            signs::triangle(painter, sign, up, [edge, body, edge]);
            return;
        }
        Desktop::Platinum => {
            let pale = mix(look.panel, look.glow(), look.pick(0.6, 0.4));
            let color = if state.pressed { look.trough } else { pale };
            soft(painter, rect, 0.0, look, color, true);
            wedge(painter, square(8.0), up, ink);
        }
        Desktop::Macintosh => {
            let ground = if state.disabled {
                mix(look.trough, look.panel, 0.5)
            } else {
                look.trough
            };
            fill(painter, rect, ground);
            let (edge, body) = match (state.disabled, state.pressed) {
                (true, _) => (look.faint, look.panel),
                (_, true) => (mac_line(look), mac_line(look)),
                _ => (mac_line(look), look.dark_edge),
            };
            let sign = centred(painter, rect, 11.0);
            signs::arrow(painter, sign, up, 5.0, [edge, body, edge]);
        }
        Desktop::Be => {
            if look.dark {
                let body = if state.pressed {
                    look.trough
                } else {
                    look.button
                };
                fill(painter, rect.shrink(line), body);
            } else {
                relief(painter, rect, look, look.button, state.pressed);
            }
            if page {
                let apart = vec2(0.0, 2.0 * line);
                wedge(painter, square(7.0).translate(-apart), up, ink);
                wedge(painter, square(7.0).translate(apart), up, ink);
            } else {
                wedge(painter, square(7.0), up, ink);
            }
        }
        Desktop::Compact => {
            let (body, edge) = if state.pressed {
                (look.outline, look.outline)
            } else {
                (look.button, look.outline)
            };
            fill(painter, rect, look.button);
            let sign = centred(painter, rect, 11.0);
            signs::arrow(painter, sign, up, 5.0, [edge, body, edge]);
        }
        Desktop::Windows2000 | Desktop::Kde | Desktop::Bluecurve => {
            relief(painter, rect, look, look.button, state.pressed);
            wedge(painter, square(7.0), up, ink);
        }
        Desktop::Manager => {
            relief(painter, rect, look, look.button, state.pressed);
            // Grey, and still darker than that of a bar with nothing to scroll.
            let grey = if state.disabled {
                look.faint
            } else {
                mix(look.faint, look.ink, 0.5)
            };
            wedge(painter, square(7.0), up, grey);
        }
        Desktop::Charcoal => {
            let pale = mix(look.panel, look.glow(), look.pick(0.5, 0.15));
            let color = if state.pressed { look.trough } else { pale };
            soft(painter, rect, 0.0, look, color, state.disabled);
            wedge(painter, square(8.0), up, ink);
        }
        Desktop::Amiga => {
            let (body, frame) = if state.pressed {
                (look.active, look.light_edge)
            } else {
                (look.button, look.light_edge)
            };
            fill(painter, rect, body);
            outline(painter, rect, look.line, frame);
            let edge = if state.disabled { look.faint } else { look.ink };
            let sign = centred(painter, rect, 9.0);
            signs::arrow(painter, sign, up, 3.0, [edge, body, edge]);
        }
        Desktop::Luna => {
            let ink = buttons::luna_box(painter, rect, state);
            wedge(painter, square(7.0), up, ink);
        }
    }
    if state.hovered {
        outline(painter, rect, look.line, look.active);
    }
}
