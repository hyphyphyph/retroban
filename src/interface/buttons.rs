//! The shapes that the themes give to push buttons, option menus and radio buttons.

use eframe::egui::epaint::PathShape;
use eframe::egui::{
    Color32, Mesh, Painter, Pos2, Rect, Response, Shape, Stroke, StrokeKind, Vec2, pos2, vec2,
};

use super::signs;
use super::theme::{self, Desktop, Theme};
use super::widgets::{centred, edges_of, fill, line_width, outline, snap};

/// What a button belongs to. Those of bars are plainer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Push,
    Menu,
    /// Of the title bar or of an option menu.
    Bar,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct State {
    pub hovered: bool,
    pub pressed: bool,
    pub focused: bool,
    pub disabled: bool,
    /// Whether it is the default button of a dialog.
    pub default: bool,
    /// Whether it has no edge until the pointer is on it, where the desktop has such.
    pub flat: bool,
}

impl State {
    pub fn of(response: &Response, enabled: bool) -> Self {
        Self {
            hovered: enabled && response.hovered(),
            pressed: enabled && response.is_pointer_button_down_on(),
            focused: response.has_focus(),
            disabled: !enabled,
            default: false,
            flat: false,
        }
    }
}

/// How the label on a painted face looks.
pub struct Face {
    /// How far a press moves it.
    pub shift: Vec2,
    pub ink: Color32,
}

/// Paints the face of a button in the style of the active theme.
pub fn face(painter: &Painter, rect: Rect, part: Part, state: State) -> Face {
    let look = theme::of(painter.ctx());
    let panel = look.button;
    let rect = snap(painter, rect);
    let line = line_width(painter, look.line);
    let frame = if state.hovered {
        look.active
    } else {
        look.outline
    };
    let outlined = if state.default { 2.0 * line } else { line };
    let mut shift = if state.pressed { line } else { 0.0 };
    let mut ink = if state.disabled { look.faint } else { look.ink };
    match look.desktop {
        Desktop::Photon => {
            fill(painter, rect, frame);
            shaded(
                painter,
                rect.shrink(outlined),
                look,
                state.pressed,
                Grain::Down,
            );
            if state.focused {
                ring(painter, rect.shrink(outlined), 0.0, line, look.active);
            }
        }
        Desktop::Indigo => {
            if state.default {
                rim(painter, rect, look);
            }
            // The desktop of SGI lights a control up under the pointer.
            let surface = match (state.pressed, state.hovered) {
                (true, _) => mix(panel, look.dark_edge, 0.3),
                (_, true) => mix(panel, look.light_edge, 0.35),
                _ => panel,
            };
            let deep = mix(look.outline, Color32::BLACK, 0.5);
            edges_of(painter, rect, line, look.outline, deep);
            bevel(painter, rect.shrink(line), look, surface, state.pressed);
            if state.hovered {
                outline(painter, rect, look.line, look.active);
            }
            if state.focused {
                ring(painter, rect.shrink(line), 0.0, line, look.active);
            }
        }
        Desktop::Motif => {
            if state.default {
                rim(painter, rect, look);
            }
            // Motif keeps a margin around a control for its highlight.
            let margin = if state.focused {
                2.0 * line
            } else if state.hovered {
                line
            } else {
                0.0
            };
            fill(painter, rect, look.active);
            let body = rect.shrink(margin);
            let surface = if state.pressed { look.trough } else { panel };
            fill(painter, body, surface);
            let (lit, dark) = lights(look, state.pressed);
            edges_of(painter, body, line, lit, dark);
            shift = 0.0;
        }
        Desktop::Next => {
            let surface = match (state.pressed, state.hovered) {
                (true, _) => look.selection,
                (_, true) => mix(panel, look.light_edge, 0.3),
                _ => panel,
            };
            fill(painter, rect, surface);
            if state.pressed {
                ink = look.selected_ink;
                edges_of(painter, rect, line, look.outline, look.light_edge);
            } else {
                edges_of(painter, rect, line, look.light_edge, look.outline);
                edges_of(painter, rect.shrink(line), line, surface, look.dark_edge);
            }
            if state.focused {
                ring(painter, rect.shrink(2.0 * line), 0.0, line, look.active);
            }
        }
        Desktop::Warp => {
            let body = match part {
                _ if state.default => {
                    outline(painter, rect, 2.0 * look.line, look.outline);
                    rect.shrink(2.0 * line)
                }
                Part::Push => {
                    edges_of(painter, rect, line, look.dark_edge, look.light_edge);
                    rect.shrink(line)
                }
                _ => rect,
            };
            fill(painter, body, panel);
            let (lit, dark) = lights(look, state.pressed);
            edges_of(painter, body, 2.0 * line, lit, dark);
            if state.hovered {
                outline(painter, rect, look.line, look.active);
            }
            if state.focused {
                dotted(painter, body.shrink(3.0 * line), look.ink);
            }
        }
        Desktop::Windows3 => {
            if state.default || part != Part::Push {
                fill(painter, rect, frame);
            } else {
                notched(painter, rect, line, frame);
            }
            let inner = rect.shrink(outlined);
            fill(painter, inner, panel);
            if state.pressed {
                // A pressed button loses its light and keeps a thin shadow.
                edges_of(painter, inner, line, look.dark_edge, panel);
            } else {
                let lit = if part == Part::Push { 2.0 } else { 1.0 };
                edges_of(painter, inner, 2.0 * line, panel, look.dark_edge);
                let dark = look.dark_edge;
                edges_of(painter, inner, lit * line, look.light_edge, dark);
            }
            if state.focused {
                dotted(painter, inner.shrink(3.0 * line), look.ink);
            }
        }
        Desktop::Plex => {
            let corner = 3.0;
            if part == Part::Push {
                // A pale rim sets the button off from the panel.
                let rim = mix(look.panel, look.glow(), look.pick(0.75, 0.35));
                rounded(painter, rect.expand(line), corner + 1.0, rim);
            }
            let inner = rect.shrink(line);
            if state.disabled {
                let faint = look.pick(Color32::WHITE, look.panel);
                rounded(painter, rect, corner, mix(look.outline, faint, 0.6));
                rounded(painter, inner, corner - 1.0, faint);
                rounded(painter, inner.shrink(line), corner - 2.0, panel);
            } else {
                rounded(painter, rect, corner, look.outline);
                let tinted = state.default || state.hovered;
                let stops = plex_stops(look, tinted);
                let mut body = inner;
                if tinted {
                    let (pale, deep) = (hex(0xB1CEFF), hex(0x5498FF));
                    graded(painter, inner, corner - 1.0, |at| mix(pale, deep, at));
                    let width = if state.default { 2.0 * line } else { line };
                    body = inner.shrink(width);
                }
                graded(painter, body, corner - 1.0, |at| {
                    gloss(stops, if state.pressed { 1.0 - at } else { at })
                });
            }
            if state.focused {
                dotted(painter, rect.shrink(3.0 * line), look.ink);
            }
            shift = 0.0;
        }
        Desktop::Platinum => {
            let corner = 3.0;
            if state.default {
                let around = rect.expand(3.0 * line);
                let edge = if state.disabled {
                    look.faint
                } else {
                    look.outline
                };
                rounded(painter, around, corner + 3.0, edge);
                let inner = around.shrink(line);
                rounded(painter, inner, corner + 2.0, look.dark_edge);
                let lit = Rect::from_min_max(inner.min, inner.max - Vec2::splat(line));
                rounded(painter, lit, corner + 2.0, panel);
                rounded(painter, inner.shrink(line), corner + 1.0, look.trough);
            }
            let frame = if state.disabled { look.faint } else { frame };
            rounded(painter, rect, corner, frame);
            let inner = rect.shrink(line);
            if state.pressed {
                let dark = look.pick(
                    mix(look.dark_edge, look.outline, 0.5),
                    mix(panel, look.dark_edge, 0.6),
                );
                rounded(painter, inner, corner - 1.0, dark);
                ink = Color32::WHITE;
            } else {
                soft(painter, inner, corner - 1.0, look, panel, state.disabled);
            }
            if state.focused {
                ring(painter, inner, corner - 1.0, line, look.active);
            }
            shift = 0.0;
        }
        Desktop::Macintosh => {
            let corner = if part == Part::Push { 6.0 } else { 0.0 };
            if state.default {
                let around = rect.expand(4.0 * line);
                ring(painter, around, corner + 4.0, 3.0 * line, look.outline);
            }
            rounded(painter, rect, corner, look.outline);
            let inner = rect.shrink(line);
            if state.pressed {
                ink = look.selected_ink;
            } else {
                rounded(painter, inner, corner - 1.0, panel);
            }
            if state.hovered && !state.pressed {
                ring(painter, inner, corner - 1.0, line, lavender(look));
            }
            if state.focused {
                let color = if state.pressed {
                    look.selected_ink
                } else {
                    look.active
                };
                ring(painter, inner.shrink(line), corner - 2.0, line, color);
            }
            shift = 0.0;
        }
        Desktop::Be => {
            if state.default {
                ring(painter, rect.expand(2.0 * line), 4.0, line, look.outline);
            }
            let surface = match part {
                _ if state.pressed => mix(panel, look.dark_edge, 0.5),
                Part::Menu => mix(panel, look.glow(), look.pick(0.6, 0.15)),
                _ => mix(panel, look.glow(), look.pick(0.3, 0.1)),
            };
            rounded(painter, rect, 2.0, frame);
            relief(painter, rect.shrink(line), look, surface, state.pressed);
            if state.focused {
                ring(painter, rect.shrink(line), 0.0, line, look.active);
            }
        }
        Desktop::Compact => {
            let corner = if part == Part::Push { 6.0 } else { 0.0 };
            if state.default {
                let around = rect.expand(4.0 * line);
                ring(painter, around, corner + 4.0, 3.0 * line, look.outline);
            }
            rounded(painter, rect, corner, look.outline);
            if state.pressed {
                ink = look.selected_ink;
            } else {
                rounded(painter, rect.shrink(line), corner - 1.0, panel);
            }
            if state.focused {
                let color = if state.pressed { ink } else { look.active };
                let inner = rect.shrink(2.0 * line);
                ring(painter, inner, corner - 2.0, line, color);
            }
            shift = 0.0;
        }
        Desktop::Windows2000 => {
            if state.default {
                outline(painter, rect.expand(line), look.line, look.outline);
            }
            if !state.flat || state.hovered || state.pressed {
                relief(painter, rect, look, panel, state.pressed);
            }
            if state.hovered && !state.flat {
                outline(painter, rect, look.line, look.active);
            }
            if state.focused {
                dotted(painter, rect.shrink(3.0 * line), look.ink);
            }
        }
        Desktop::Charcoal => {
            let corner = 3.0;
            if state.default {
                let dark = mix(look.dark_edge, look.outline, look.pick(0.3, 0.4));
                let around = rect.expand(3.0 * line);
                ring(painter, around, corner + 3.0, 2.0 * line, dark);
            }
            rounded(painter, rect, corner, frame);
            let inner = rect.shrink(line);
            if state.pressed {
                let dark = mix(panel, look.dark_edge, 0.6);
                rounded(painter, inner, corner - 1.0, dark);
            } else {
                soft(painter, inner, corner - 1.0, look, panel, state.disabled);
            }
            if state.focused {
                ring(painter, inner, corner - 1.0, line, look.active);
            }
        }
        Desktop::Amiga => {
            if state.default {
                outline(painter, rect.expand(2.0 * line), look.line, look.light_edge);
            }
            let surface = if state.pressed {
                ink = look.selected_ink;
                look.active
            } else {
                panel
            };
            framed(painter, rect, look, frame, surface);
            if state.focused {
                let color = if state.pressed { ink } else { look.active };
                ring(painter, rect.shrink(2.0 * line), 0.0, line, color);
            }
            shift = 0.0;
        }
        Desktop::Kde | Desktop::Bluecurve | Desktop::Manager => {
            // The default button of Presentation Manager has the one black outline.
            let around = match look.desktop {
                Desktop::Manager if state.default && !state.hovered => look.ink,
                _ => frame,
            };
            fill(painter, rect, around);
            let surface = if state.pressed && look.desktop == Desktop::Bluecurve {
                mix(panel, look.dark_edge, 0.35)
            } else {
                panel
            };
            let inner = rect.shrink(outlined);
            relief(painter, inner, look, surface, state.pressed);
            if state.focused {
                dotted(painter, inner.shrink(2.0 * line), look.ink);
            }
            if look.desktop == Desktop::Kde {
                shift = 0.0;
            }
        }
        Desktop::Luna => {
            let corner = 3.0;
            let around = look.pick(look.outline, hex(0x003C74));
            let around = if state.disabled { look.faint } else { around };
            rounded(painter, rect, corner, around);
            let inner = rect.shrink(line);
            let light = mix(panel, look.glow(), look.pick(0.9, 0.3));
            let low = mix(panel, look.dark_edge, look.pick(0.25, 0.3));
            graded(painter, inner, corner - 1.0, |at| match at {
                _ if state.pressed => mix(low, panel, at),
                // A light band along the top.
                _ if at < 0.25 => light,
                _ => mix(panel, low, (at - 0.25) / 0.75),
            });
            let glow = if state.hovered {
                Some(look.pick(hex(0xF0A040), hex(0xB07830)))
            } else if state.default {
                Some(look.pick(hex(0x3A7BE0), hex(0x4A7AC8)))
            } else {
                None
            };
            if let Some(color) = glow.filter(|_| !state.disabled && !state.pressed) {
                ring(painter, inner, corner - 1.0, 2.0 * line, color);
            }
            if state.focused {
                dotted(painter, rect.shrink(4.0 * line), look.ink);
            }
            shift = 0.0;
        }
    }
    Face {
        shift: Vec2::splat(shift),
        ink,
    }
}

/// The way in which a shaded part gets darker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grain {
    Down,
    /// From right to left, as the thumb of a vertical scroll bar.
    Left,
}

/// The soft shading of Photon, with a white edge at the top left.
pub fn shaded(painter: &Painter, rect: Rect, look: &Theme, pressed: bool, grain: Grain) {
    let line = line_width(painter, 1.0);
    let (light, dark) = (
        mix(look.button, look.glow(), 0.5),
        mix(look.button, look.shade(), look.pick(0.09, 0.4)),
    );
    let (from, to) = if pressed {
        (dark, light)
    } else {
        (light, dark)
    };
    match grain {
        Grain::Down => graded(painter, rect, 0.0, |at| mix(from, to, at)),
        Grain::Left => graded_across(painter, rect, |at| mix(to, from, at)),
    }
    let (lit, shade) = lights(look, pressed);
    edges_of(painter, rect, line, lit, shade);
}

/// The deep bevel of IRIX in two steps.
pub fn bevel(painter: &Painter, rect: Rect, look: &Theme, surface: Color32, pressed: bool) {
    let line = line_width(painter, 1.0);
    fill(painter, rect, surface);
    let soft = mix(surface, look.glow(), 0.5);
    let steps = [(look.light_edge, look.outline), (soft, look.dark_edge)];
    for (step, (lit, dark)) in steps.into_iter().enumerate() {
        let (lit, dark) = if pressed { (dark, lit) } else { (lit, dark) };
        edges_of(painter, rect.shrink(step as f32 * line), line, lit, dark);
    }
}

/// The bevel of a raised part in the newer themes, inside its outline where it has one.
pub fn relief(painter: &Painter, rect: Rect, look: &Theme, surface: Color32, pressed: bool) {
    let line = line_width(painter, 1.0);
    fill(painter, rect, surface);
    let steps: &[(Color32, Color32)] = match look.desktop {
        Desktop::Windows2000 => &[
            (look.light_edge, look.outline),
            (mix(surface, look.light_edge, 0.4), look.dark_edge),
        ],
        // Its shade is hardly darker than its face.
        Desktop::Bluecurve => &[(look.light_edge, mix(surface, look.dark_edge, 0.5))],
        _ => &[(look.light_edge, look.dark_edge)],
    };
    for (step, &(lit, dark)) in steps.iter().enumerate() {
        let (lit, dark) = if pressed { (dark, lit) } else { (lit, dark) };
        edges_of(painter, rect.shrink(step as f32 * line), line, lit, dark);
    }
}

/// A flat part of the Amiga: a white line inside a dark outline.
pub fn framed(painter: &Painter, rect: Rect, look: &Theme, around: Color32, surface: Color32) {
    let line = line_width(painter, look.line);
    fill(painter, rect, around);
    fill(painter, rect.shrink(line), look.light_edge);
    fill(painter, rect.shrink(2.0 * line), surface);
}

/// The line around the fields, the lists and the cards of Windows XP.
pub fn luna_outline(look: &Theme) -> Color32 {
    look.pick(hex(0x7F9DB9), look.outline)
}

/// A blue box of Windows XP with a rim. Returns the colour of the sign on it.
pub fn luna_box(painter: &Painter, rect: Rect, state: State) -> Color32 {
    let look = theme::of(painter.ctx());
    let line = line_width(painter, look.line);
    let body = look.pick(hex(0xC4D6F0), hex(0x2C4470));
    let body = match (state.pressed, state.hovered) {
        (true, _) => mix(body, look.active, 0.4),
        (_, true) => mix(body, look.glow(), look.pick(0.4, 0.3)),
        _ => body,
    };
    let rim = mix(body, look.active, look.pick(0.35, 0.5));
    rounded(painter, rect, 2.0, rim);
    rounded(painter, rect.shrink(line), 1.0, body);
    if state.disabled {
        look.faint
    } else {
        look.outline
    }
}

/// The low relief of the Macintosh, in the light or the dark of `surface`.
pub fn soft(
    painter: &Painter,
    rect: Rect,
    corner: f32,
    look: &Theme,
    surface: Color32,
    flat: bool,
) {
    let line = line_width(painter, 1.0);
    let dark = |share: f32| {
        mix(
            surface,
            look.shade(),
            if flat { share / 3.0 } else { share },
        )
    };
    rounded(painter, rect, corner, dark(look.pick(0.46, 0.9)));
    let lit = Rect::from_min_max(rect.min, rect.max - Vec2::splat(line));
    rounded(painter, lit, corner, surface);
    let inner = rect.shrink(line);
    fill(painter, inner, surface);
    let white = mix(surface, look.glow(), if flat { 0.5 } else { 1.0 });
    edges_of(painter, inner, line, white, dark(look.pick(0.23, 0.5)));
}

/// The room at the right of an option menu for its arrow.
pub const ARROW_ROOM: f32 = 22.0;

/// Paints the button of an option menu with its arrow.
pub fn menu_face(painter: &Painter, rect: Rect, state: State) -> Face {
    let look = theme::of(painter.ctx());
    let rect = snap(painter, rect);
    let line = line_width(painter, look.line);
    let room = snap(painter, rect.with_min_x(rect.right() - ARROW_ROOM));
    let frame = if state.hovered {
        look.active
    } else {
        look.outline
    };
    let plain = State {
        focused: false,
        ..state
    };
    // The face of the sign on it, and what is left of the field for the value.
    let mut value = Rect::from_min_max(rect.min, pos2(room.left(), rect.bottom()));
    let mut still = Face {
        shift: Vec2::ZERO,
        ink: look.ink,
    };
    match look.desktop {
        Desktop::Windows3 => {
            fill(painter, rect, look.field);
            outline(painter, rect, look.line, frame);
            let face = face(painter, room, Part::Bar, plain);
            // The arrow stands on a line.
            let sign = centred(painter, room, 8.0).translate(face.shift);
            let under = sign.with_min_y(sign.bottom() - line);
            fill(painter, under, face.ink);
            let arrow = sign.with_max_y(sign.bottom() - 2.0 * line);
            signs::arrow(painter, arrow, false, 3.0, [face.ink; 3]);
            if state.focused {
                value = value.shrink(2.0 * line);
                fill(painter, value, look.selection);
                dotted(painter, value, look.selected_ink);
                still.ink = look.selected_ink;
            }
            still
        }
        Desktop::Warp => {
            let inner = super::widgets::field(painter, rect);
            let room = inner.with_min_x(room.left());
            fill(painter, room.with_max_x(room.left() + line), look.dark_edge);
            let room = room.with_min_x(room.left() + line);
            let face = face(painter, room, Part::Bar, plain);
            let sign = centred(painter, room, 7.0).translate(face.shift);
            wedge(painter, sign, false, face.ink);
            if state.hovered {
                outline(painter, rect, look.line, look.active);
            }
            if state.focused {
                let value = Rect::from_min_max(inner.min, pos2(room.left() - line, inner.bottom()));
                dotted(painter, value.shrink(line), look.ink);
            }
            still
        }
        Desktop::Plex => {
            fill(painter, rect, look.field);
            outline(painter, rect, look.line, frame);
            // The arrow has a small button of its own inside the field.
            let button = room.with_min_x(room.left() + 2.0 * line);
            face(painter, snap(painter, button), Part::Bar, plain);
            let ink = look.pick(
                mix(look.outline, look.active, 0.35),
                mix(look.active, look.ink, 0.4),
            );
            wedge(painter, centred(painter, button, 9.0), false, ink);
            if state.focused {
                value = value.shrink(2.0 * line);
                fill(painter, value, look.selection);
                still.ink = look.selected_ink;
            }
            still
        }
        Desktop::Macintosh => {
            // It casts a short hard shadow.
            let offset = Vec2::splat(line);
            fill(
                painter,
                rect.translate(offset),
                look.shadow.unwrap_or(look.outline),
            );
            let face = face(painter, rect, Part::Menu, state);
            wedge(painter, centred(painter, room, 11.0), false, face.ink);
            face
        }
        Desktop::Platinum | Desktop::Charcoal => {
            let face = face(painter, rect, Part::Menu, state);
            let room = room.translate(face.shift);
            let groove = room.shrink2(vec2(0.0, line)).translate(vec2(-line, 0.0));
            let dark = groove.with_max_x(groove.left() + line);
            fill(
                painter,
                dark,
                mix(look.button, look.shade(), look.pick(0.23, 0.6)),
            );
            fill(painter, dark.translate(vec2(line, 0.0)), look.light_edge);
            let (up, down) = centred(painter, room, 9.0).split_top_bottom_at_fraction(0.5);
            let apart = vec2(0.0, line);
            wedge(painter, up.translate(-apart), true, face.ink);
            wedge(painter, down.translate(apart), false, face.ink);
            face
        }
        Desktop::Photon => {
            let face = face(painter, rect, Part::Menu, state);
            let groove = room.shrink2(vec2(0.0, line));
            let dark = groove.with_max_x(groove.left() + line);
            let line_color = look.pick(mix(look.dark_edge, look.outline, 0.3), look.dark_edge);
            fill(painter, dark, line_color);
            fill(painter, dark.translate(vec2(line, 0.0)), look.light_edge);
            let sign = small_arrow(painter, room).translate(face.shift);
            signs::arrow(painter, sign, false, 4.0, [face.ink; 3]);
            face
        }
        Desktop::Indigo | Desktop::Motif | Desktop::Next => {
            let face = face(painter, rect, Part::Menu, state);
            // A small raised bar tells that the button opens a list.
            let square = centred(painter, room, 12.0).translate(face.shift);
            let height = line_width(painter, 6.0);
            let top = square.center().y - height / 2.0;
            let bar = Rect::from_min_size(pos2(square.left(), top), vec2(square.width(), height));
            let bar = snap(painter, bar);
            fill(painter, bar, look.button);
            let shade = match look.desktop {
                Desktop::Next => look.outline,
                _ => look.dark_edge,
            };
            edges_of(painter, bar, line, look.light_edge, shade);
            face
        }
        Desktop::Be | Desktop::Compact => {
            let face = face(painter, rect, Part::Menu, state);
            let size = if look.desktop == Desktop::Be {
                7.0
            } else {
                11.0
            };
            let sign = centred(painter, room, size).translate(face.shift);
            wedge(painter, sign, false, face.ink);
            face
        }
        Desktop::Amiga | Desktop::Kde | Desktop::Bluecurve => {
            let face = face(painter, rect, Part::Menu, state);
            let divider = room.shrink2(vec2(0.0, 2.0 * line));
            let divider = divider.with_max_x(divider.left() + line);
            let color = match look.desktop {
                Desktop::Amiga => look.light_edge,
                _ => look.dark_edge,
            };
            fill(painter, divider, color);
            if look.desktop == Desktop::Kde {
                // It is a groove.
                fill(painter, divider.translate(vec2(line, 0.0)), look.light_edge);
            }
            let sign = centred(painter, room, 7.0).translate(face.shift);
            wedge(painter, sign, false, face.ink);
            face
        }
        Desktop::Windows2000 | Desktop::Luna | Desktop::Manager => {
            // A field with a button joined to its right.
            let inner = super::widgets::field(painter, rect);
            let button = inner.with_min_x(inner.right() - inner.height());
            let button = snap(painter, button);
            let (ink, shift) = if look.desktop == Desktop::Luna {
                let button = button.shrink(line);
                (luna_box(painter, button, plain), Vec2::ZERO)
            } else {
                let button = match look.desktop {
                    // It shares the outline of the field.
                    Desktop::Manager => {
                        Rect::from_min_max(pos2(button.left(), rect.top()), rect.right_bottom())
                    }
                    _ => button,
                };
                let unlit = State {
                    hovered: false,
                    ..plain
                };
                let face = self::face(painter, button, Part::Bar, unlit);
                (face.ink, face.shift)
            };
            let sign = centred(painter, button, 7.0).translate(shift);
            wedge(painter, sign, false, ink);
            if state.hovered {
                outline(painter, rect, look.line, look.active);
            }
            if state.focused {
                let value = inner.with_max_x(button.left());
                dotted(painter, value.shrink(2.0 * line), look.ink);
            }
            still
        }
    }
}

/// The place of the short arrow of Photon in the middle of `rect`.
pub fn small_arrow(painter: &Painter, rect: Rect) -> Rect {
    let square = centred(painter, rect, 8.0);
    snap(painter, square.shrink2(vec2(0.0, 1.0)))
}

/// The distance from the centre of a radio button to its edge.
pub const RADIO_RADIUS: f32 = 6.5;

pub fn radio_mark(painter: &Painter, center: Pos2, on: bool, state: State) {
    let look = theme::of(painter.ctx());
    let line = look.line;
    let frame = if state.hovered || state.focused {
        look.active
    } else {
        look.outline
    };
    let disc = |offset: f32, radius: f32, color: Color32| {
        painter.circle_filled(center + Vec2::splat(offset), radius, color);
    };
    match look.desktop {
        Desktop::Indigo => {
            // A diamond that lights up with a blue corner while it is on.
            let size = Vec2::splat(2.0 * RADIO_RADIUS + 2.0);
            let place = snap(painter, Rect::from_center_size(center, size));
            let half = place.width() / 2.0;
            let within = |reach: f32| {
                move |x: f32, y: f32| (x - half).abs() + (y - half).abs() <= half - reach
            };
            signs::sign(painter, place, within(0.0), [frame; 3]);
            let body = if on {
                mix(look.panel, look.glow(), 0.4)
            } else {
                mix(look.button, look.glow(), 0.15)
            };
            signs::sign(painter, place, within(1.2), [look.light_edge, body, body]);
            if on {
                let core = within(3.0);
                let right = |x: f32, y: f32| x >= half && core(x, y);
                signs::sign(
                    painter,
                    place,
                    right,
                    [hex(look.pick(0x0000FF, 0x5C7CFF)); 3],
                );
            }
        }
        Desktop::Motif => {
            // A raised ring that is pressed in and filled while it is on.
            if state.focused {
                disc(0.0, RADIO_RADIUS + 2.0, look.active);
                disc(0.0, RADIO_RADIUS + 1.0, look.panel);
            }
            let (mut lit, mut dark) = lights(look, on);
            if state.hovered {
                (lit, dark) = (look.active, look.active);
            }
            lit_ring(painter, center, RADIO_RADIUS - 0.5, line, lit, dark);
            if on {
                disc(0.0, RADIO_RADIUS - 2.0, look.active);
            }
        }
        Desktop::Next | Desktop::Warp => {
            // A round hole, lit from the top left.
            disc(0.75, RADIO_RADIUS - 0.25, look.light_edge);
            disc(-0.25, RADIO_RADIUS - 0.25, frame);
            disc(0.0, RADIO_RADIUS - line, look.dark_edge);
            disc(0.25, RADIO_RADIUS - 2.0 * line, look.field);
            if on {
                disc(0.25, 2.5, look.ink);
            }
        }
        Desktop::Photon => {
            disc(0.5, RADIO_RADIUS, look.light_edge);
            disc(0.0, RADIO_RADIUS, frame);
            disc(0.0, RADIO_RADIUS - line, look.dark_edge);
            disc(0.4, RADIO_RADIUS - 1.5 * line, look.field);
            if on {
                disc(0.2, 2.75, look.pick(look.outline, look.ink));
            }
        }
        Desktop::Platinum => {
            // A shaded button that is pressed in while it is on.
            disc(0.0, RADIO_RADIUS, frame);
            let inner = RADIO_RADIUS - line;
            if on {
                disc(
                    0.0,
                    inner,
                    mix(look.trough, look.shade(), look.pick(0.2, 0.6)),
                );
                disc(0.7, inner - 0.9, look.panel);
                disc(0.0, 3.0, look.ink);
            } else {
                disc(0.0, inner, look.panel);
                let lit = mix(look.panel, look.light_edge, look.pick(1.0, 0.5));
                disc(-0.5, inner - 0.7, lit);
            }
        }
        Desktop::Plex => {
            disc(0.0, RADIO_RADIUS, frame);
            disc(0.0, RADIO_RADIUS - line, look.button);
            disc(0.4, RADIO_RADIUS - 1.6 * line, look.field);
            if on {
                disc(0.0, 3.0, look.active);
            }
        }
        Desktop::Windows3 | Desktop::Macintosh | Desktop::Compact => {
            disc(0.0, RADIO_RADIUS, look.outline);
            let mut radius = RADIO_RADIUS - line;
            if state.focused || state.hovered {
                let ring = if state.focused {
                    look.active
                } else {
                    lavender(look)
                };
                disc(0.0, radius, ring);
                radius -= line;
            }
            disc(0.0, radius, look.field);
            if on {
                disc(0.0, 3.0, look.ink);
            }
        }
        Desktop::Amiga => {
            let around = if state.hovered || state.focused {
                look.active
            } else {
                look.light_edge
            };
            disc(0.0, RADIO_RADIUS, around);
            disc(0.0, RADIO_RADIUS - line, look.button);
            if on {
                disc(0.0, 3.0, look.active);
            }
        }
        Desktop::Be
        | Desktop::Windows2000
        | Desktop::Charcoal
        | Desktop::Kde
        | Desktop::Bluecurve
        | Desktop::Luna
        | Desktop::Manager => {
            // Flat, with a broader line while it has the focus.
            let width = if state.focused { 2.0 * line } else { line };
            disc(0.0, RADIO_RADIUS, frame);
            let (body, dot) = match look.desktop {
                Desktop::Charcoal => (look.button, look.ink),
                Desktop::Bluecurve | Desktop::Luna => (look.field, look.active),
                _ => (look.field, look.ink),
            };
            disc(0.0, RADIO_RADIUS - width, body);
            if on {
                disc(0.0, 3.0, dot);
            }
        }
    }
}

/// A thin ring with its upper left half in one colour and the rest in another.
fn lit_ring(painter: &Painter, center: Pos2, radius: f32, width: f32, lit: Color32, dark: Color32) {
    const STEPS: usize = 24;
    let quarter = std::f32::consts::FRAC_PI_4;
    for (start, color) in [(3.0 * quarter, lit), (-quarter, dark)] {
        let points = (0..=STEPS).map(|step| {
            let angle = start + std::f32::consts::PI * step as f32 / STEPS as f32;
            center + Vec2::angled(angle) * radius
        });
        let stroke = Stroke::new(width, color);
        painter.add(Shape::Path(PathShape::line(points.collect(), stroke)));
    }
}

/// The colours of the top left and the bottom right edge.
pub fn lights(look: &Theme, sunken: bool) -> (Color32, Color32) {
    if sunken {
        (look.dark_edge, look.light_edge)
    } else {
        (look.light_edge, look.dark_edge)
    }
}

/// The sunken frame that Motif puts around the default button.
fn rim(painter: &Painter, rect: Rect, look: &Theme) {
    let line = line_width(painter, look.line);
    let around = rect.expand(3.0 * line);
    fill(painter, around, look.panel);
    edges_of(painter, around, line, look.dark_edge, look.light_edge);
}

/// The line inside a control of System 7 under the pointer. Elsewhere it is a shade.
pub fn lavender(look: &Theme) -> Color32 {
    if look.desktop == Desktop::Macintosh {
        look.pick(look.dark_edge, look.light_edge)
    } else {
        look.dark_edge
    }
}

/// The shades of a button of Plex from its top to its bottom, with a light band.
fn plex_stops(look: &Theme, tinted: bool) -> [Color32; 4] {
    if !look.dark {
        return if tinted {
            [0xF2F5F9, 0xFFFFFF, 0xDFE7F9, 0xD0E3FB].map(hex)
        } else {
            [0xF6F7F9, 0xFFFFFF, 0xE2E9ED, 0xCFDAE1].map(hex)
        };
    }
    let base = if tinted {
        mix(look.button, look.active, 0.3)
    } else {
        look.button
    };
    [
        mix(base, look.light_edge, 0.5),
        mix(base, look.light_edge, 0.9),
        base,
        mix(base, look.dark_edge, 0.35),
    ]
}

pub const fn hex(color: u32) -> Color32 {
    let [_, r, g, b] = color.to_be_bytes();
    Color32::from_rgb(r, g, b)
}

/// The colour at a place between 0 and 1 of a surface with a light band near its top.
fn gloss(stops: [Color32; 4], at: f32) -> Color32 {
    let [top, band, middle, bottom] = stops;
    if at < 0.25 {
        mix(top, band, at / 0.25)
    } else if at < 0.45 {
        mix(band, middle, (at - 0.25) / 0.2)
    } else {
        mix(middle, bottom, (at - 0.45) / 0.55)
    }
}

pub fn mix(from: Color32, to: Color32, share: f32) -> Color32 {
    from.lerp_to_gamma(to, share)
}

pub fn rounded(painter: &Painter, rect: Rect, corner: f32, color: Color32) {
    painter.rect_filled(rect, corner.max(0.0), color);
}

pub fn ring(painter: &Painter, rect: Rect, corner: f32, width: f32, color: Color32) {
    let stroke = Stroke::new(width, color);
    painter.rect_stroke(rect, corner.max(0.0), stroke, StrokeKind::Inside);
}

/// Fills `rect` without the pixels in its corners.
fn notched(painter: &Painter, rect: Rect, line: f32, color: Color32) {
    fill(painter, rect.shrink2(vec2(line, 0.0)), color);
    fill(painter, rect.shrink2(vec2(0.0, line)), color);
}

/// Fills `rect` row by row with the colour for its place between 0 and 1.
pub fn graded(painter: &Painter, rect: Rect, corner: f32, color: impl Fn(f32) -> Color32) {
    let pixel = 1.0 / painter.pixels_per_point();
    let rect = snap(painter, rect);
    let rows = (rect.height() / pixel).round() as usize;
    let corner = corner.max(0.0) / pixel;
    let mut mesh = Mesh::default();
    for row in 0..rows {
        let middle = row as f32 + 0.5;
        let reach = corner - middle.min(rows as f32 - middle);
        let inset = if reach > 0.0 {
            corner - (corner * corner - reach * reach).max(0.0).sqrt()
        } else {
            0.0
        };
        let inset = inset.round() * pixel;
        let top = rect.top() + row as f32 * pixel;
        let run = Rect::from_min_max(
            pos2(rect.left() + inset, top),
            pos2(rect.right() - inset, top + pixel),
        );
        mesh.add_colored_rect(run, color(middle / rows as f32));
    }
    painter.add(mesh);
}

/// The same from left to right, in a rectangle with square corners.
pub fn graded_across(painter: &Painter, rect: Rect, color: impl Fn(f32) -> Color32) {
    let pixel = 1.0 / painter.pixels_per_point();
    let rect = snap(painter, rect);
    let columns = (rect.width() / pixel).round() as usize;
    let mut mesh = Mesh::default();
    for column in 0..columns {
        let min = rect.min + vec2(column as f32 * pixel, 0.0);
        let run = Rect::from_min_size(min, vec2(pixel, rect.height()));
        mesh.add_colored_rect(run, color((column as f32 + 0.5) / columns as f32));
    }
    painter.add(mesh);
}

/// The dotted box that marks the focus inside a button.
pub fn dotted(painter: &Painter, rect: Rect, color: Color32) {
    let dot = line_width(painter, 1.0);
    let rect = snap(painter, rect);
    let (columns, rows) = (
        (rect.width() / dot).floor() as usize,
        (rect.height() / dot).floor() as usize,
    );
    let mut mesh = Mesh::default();
    let mut put = |column: usize, row: usize| {
        if (column + row).is_multiple_of(2) {
            let min = rect.min + vec2(column as f32, row as f32) * dot;
            mesh.add_colored_rect(Rect::from_min_size(min, Vec2::splat(dot)), color);
        }
    };
    if columns < 2 || rows < 2 {
        return;
    }
    for column in 0..columns {
        put(column, 0);
        put(column, rows - 1);
    }
    for row in 1..rows - 1 {
        put(0, row);
        put(columns - 1, row);
    }
    painter.add(mesh);
}

/// A sharp triangle in the middle of `rect`, half as high as it is wide.
pub fn wedge(painter: &Painter, rect: Rect, up: bool, color: Color32) {
    let pixel = 1.0 / painter.pixels_per_point();
    let rect = snap(painter, rect);
    let rows = (rect.width() / pixel / 2.0).ceil() as usize;
    let space = ((rect.height() / pixel - rows as f32) / 2.0).floor() * pixel;
    let mut mesh = Mesh::default();
    for row in 0..rows {
        // The base is the row without any inset.
        let inset = if up { rows - 1 - row } else { row } as f32 * pixel;
        let top = rect.top() + space + row as f32 * pixel;
        let run = Rect::from_min_max(
            pos2(rect.left() + inset, top),
            pos2(rect.right() - inset, top + pixel),
        );
        mesh.add_colored_rect(run, color);
    }
    painter.add(mesh);
}
