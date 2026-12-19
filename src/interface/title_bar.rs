//! The title bars of the desktops that the themes come from: where each puts its title
//! and its buttons, and how it draws them.

use std::sync::Arc;

use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{
    Color32, Galley, Mesh, Painter, Rect, Role, Sense, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use super::buttons::{self, Grain, Part, State, graded, graded_across, hex, mix, rounded, wedge};
use super::signs;
use super::theme::{self, Desktop, LIGHT, Theme};
use super::widgets::{centred, edges_of, fill, galley, inside, line_width, outline, snap};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    /// Opens the menu of the window.
    Menu,
    Minimise,
    Maximise,
    Close,
}

/// A painted title bar.
pub struct TitleBar {
    pub rect: Rect,
    /// The area below it.
    pub body: Rect,
    /// From left to right.
    pub buttons: Vec<(Button, Rect)>,
}

/// The buttons at the left and at the right of the title, from left to right.
fn buttons_of(desktop: Desktop) -> (&'static [Button], &'static [Button]) {
    use Button::*;
    match desktop {
        Desktop::Photon | Desktop::Plex => (&[Menu], &[Minimise, Maximise, Close]),
        Desktop::Indigo | Desktop::Motif | Desktop::Windows3 => (&[Menu], &[Minimise, Maximise]),
        Desktop::Next => (&[Minimise], &[Close]),
        Desktop::Warp => (&[Menu], &[Close, Minimise, Maximise]),
        Desktop::Platinum => (&[Close], &[Maximise, Minimise]),
        Desktop::Macintosh => (&[Close], &[Maximise]),
        Desktop::Be => (&[Close], &[Maximise]),
        Desktop::Compact => (&[Close], &[]),
        Desktop::Windows2000 | Desktop::Kde | Desktop::Bluecurve | Desktop::Luna => {
            (&[Menu], &[Minimise, Maximise, Close])
        }
        Desktop::Charcoal => (&[Close], &[Maximise, Minimise]),
        Desktop::Amiga => (&[Close], &[Minimise, Maximise]),
        Desktop::Manager => (&[Menu], &[Minimise, Maximise]),
    }
}

/// The size of a button, or `None` where the buttons fill the height of the bar.
fn button_size(desktop: Desktop) -> Option<f32> {
    match desktop {
        Desktop::Indigo | Desktop::Motif | Desktop::Windows3 | Desktop::Manager => None,
        Desktop::Photon
        | Desktop::Warp
        | Desktop::Windows2000
        | Desktop::Amiga
        | Desktop::Kde
        | Desktop::Bluecurve => Some(14.0),
        Desktop::Next | Desktop::Plex | Desktop::Luna => Some(16.0),
        Desktop::Platinum | Desktop::Charcoal => Some(13.0),
        Desktop::Be => Some(12.0),
        Desktop::Macintosh | Desktop::Compact => Some(11.0),
    }
}

/// The places of the buttons, equal in size and distance on every screen.
fn places(painter: &Painter, bar: Rect, desktop: Desktop) -> Vec<(Button, Rect)> {
    let (left, right) = buttons_of(desktop);
    let line = line_width(painter, 1.0);
    let bar = if desktop == Desktop::Manager {
        // Inside the frame of the window.
        Rect::from_min_max(
            bar.min + Vec2::splat(line),
            pos2(bar.right() - line, bar.bottom()),
        )
    } else {
        bar
    };
    let place = |cell: Rect, index: usize, direction: f32| {
        let (first, step) = match button_size(desktop) {
            // Neighbours share the line between them.
            None if matches!(desktop, Desktop::Windows3 | Desktop::Manager) => {
                (cell, cell.width() - line)
            }
            None => (cell, cell.width()),
            Some(size) => {
                let button = centred(painter, cell, size);
                // Close together, as far as the bar leaves room around them.
                let gap = (cell.right() - button.right()).min(line_width(painter, 4.0));
                (button, button.width() + gap)
            }
        };
        first.translate(vec2(direction * index as f32 * step, 0.0))
    };
    let first = bar.with_max_x(bar.left() + bar.height());
    let last = bar.with_min_x(bar.right() - bar.height());
    let left = left.iter().enumerate();
    let left = left.map(|(index, button)| (*button, place(first, index, 1.0)));
    let count = right.len();
    let right = right.iter().enumerate();
    let right = right.map(|(index, button)| (*button, place(last, count - 1 - index, -1.0)));
    left.chain(right).collect()
}

/// The light end of the bar of Plex, and the colour of the signs on its buttons.
const PLEX_LIGHT: Color32 = Color32::from_rgb(0x76, 0xB7, 0xF5);
const PLEX_DARK: Color32 = Color32::from_rgb(0x2C, 0x58, 0xA6);

/// The yellow of the tab of BeOS.
fn be_yellow(look: &Theme) -> Color32 {
    look.pick(hex(0xFFCB00), hex(0xB8961E))
}

/// The colours at both ends of the bars that go from one to another.
fn ends(look: &Theme, active: bool) -> Option<(Color32, Color32)> {
    let (from, to) = match (look.desktop, active) {
        (Desktop::Windows2000, true) => look.pick((0x0A246A, 0x3A6EA5), (0x173A7A, 0x2E5484)),
        (Desktop::Windows2000, false) => look.pick((0x808080, 0xC0C0C0), (0x2A2A29, 0x4A4A48)),
        // From the bottom to the top.
        (Desktop::Luna, true) => look.pick((0x1A50B8, 0x3980F4), (0x173F8F, 0x2E6AC8)),
        (Desktop::Luna, false) => look.pick((0x7A9AD8, 0xB6C8EE), (0x2C2C30, 0x44444A)),
        _ => return None,
    };
    Some((hex(from), hex(to)))
}

/// Title text on the dark bars of windows that are not active.
const PALE: Color32 = Color32::from_rgb(0xC4, 0xC4, 0xC4);

/// The colours of a title bar and of the text on it.
fn colors(look: &Theme, active: bool) -> (Color32, Color32) {
    if let Some((color, _)) = ends(look, active) {
        let faded = match look.desktop {
            Desktop::Luna => look.pick(look.ink, PALE),
            _ => look.pick(LIGHT, PALE),
        };
        return (color, if active { LIGHT } else { faded });
    }
    match look.desktop {
        Desktop::Be if active => (look.panel, look.pick(look.ink, look.outline)),
        Desktop::Charcoal if active => (look.pick(look.panel, look.trough), look.ink),
        Desktop::Charcoal => (look.panel, look.faint),
        Desktop::Amiga => (look.panel, if active { look.ink } else { look.faint }),
        Desktop::Compact => (look.panel, look.ink),
        Desktop::Kde if active => (look.pick(look.active, hex(0x3458B8)), LIGHT),
        Desktop::Bluecurve if active => (look.pick(look.active, hex(0x2E4A80)), LIGHT),
        Desktop::Bluecurve => look.pick((hex(0x9FA4AE), LIGHT), (hex(0x44464A), PALE)),
        Desktop::Manager if active => (look.pick(look.active, hex(0x00566E)), LIGHT),
        // The bars of the Macintosh are grey and lose their stripes.
        Desktop::Platinum if active => (look.trough, look.ink),
        Desktop::Macintosh if active => {
            let bar = look.pick(mix(look.trough, LIGHT, 0.5), look.trough);
            (bar, look.ink)
        }
        Desktop::Platinum | Desktop::Macintosh => (look.panel, look.faint),
        // Black, also where the active colour is a light one.
        Desktop::Next if active => (look.outline, LIGHT),
        _ if active => (look.active, LIGHT),
        Desktop::Photon => (look.dark_edge, look.ink),
        Desktop::Windows3 => (look.pick(look.field, look.panel), look.ink),
        Desktop::Plex => (mix(look.active, look.panel, 0.6), look.ink),
        _ => (look.panel, look.ink),
    }
}

/// The edges of the frame of a dialog, which has the colour of the title bar where the
/// borders of the windows had it.
pub fn frame(look: &Theme, active: bool) -> (Color32, Color32) {
    let (color, _) = colors(look, active);
    match look.desktop {
        Desktop::Windows3 | Desktop::Plex | Desktop::Kde | Desktop::Bluecurve | Desktop::Luna => {
            (color, color)
        }
        Desktop::Manager => {
            let color = manager_frame(look, active);
            (color, color)
        }
        Desktop::Amiga => (look.light_edge, look.light_edge),
        Desktop::Compact => (look.panel, look.panel),
        Desktop::Indigo | Desktop::Motif | Desktop::Platinum => tints(look, color),
        _ => (look.light_edge, look.dark_edge),
    }
}

/// The yellow frame of the active window of Presentation Manager.
fn manager_frame(look: &Theme, active: bool) -> Color32 {
    if active {
        look.pick(hex(0xFFFF00), hex(0xD9C400))
    } else {
        look.outline
    }
}

/// Paints the frame of the window in the one theme whose desktop marks windows with it.
pub fn window_frame(painter: &Painter, window: Rect, active: bool) {
    let look = theme::of(painter.ctx());
    if look.desktop == Desktop::Manager {
        outline(painter, window, look.line, manager_frame(look, active));
    }
}

/// The lit and the shaded edge of a part that has the colour of the bar.
fn tints(look: &Theme, color: Color32) -> (Color32, Color32) {
    (
        mix(color, look.glow(), look.pick(0.55, 0.75)),
        mix(color, look.shade(), look.pick(0.5, 0.7)),
    )
}

/// Paints a title bar across the top of `rect`, without its buttons. Dialogs have no
/// buttons (`with_buttons`).
pub fn paint(
    painter: &Painter,
    rect: Rect,
    title: &str,
    active: bool,
    with_buttons: bool,
) -> TitleBar {
    let look = theme::of(painter.ctx());
    let (bar, body) = rect.split_top_bottom_at_y(rect.top() + look.title_bar_height());
    let bar = snap(painter, bar);
    let line = line_width(painter, 1.0);
    let (color, ink) = colors(look, active);
    let mut buttons = Vec::new();
    // The Macintosh shows the boxes of the active window only.
    if with_buttons && (active || !matches!(look.desktop, Desktop::Macintosh | Desktop::Compact)) {
        buttons = places(painter, bar, look.desktop);
    }
    let words = words(painter, look, title, ink);
    let wide = words.size().x;
    if look.desktop == Desktop::Be
        && let [(_, close), (_, zoom)] = &mut buttons[..]
    {
        // The box at the right follows the title.
        let pixel = 1.0 / painter.pixels_per_point();
        let step = close.width() + 2.0 * TAB_SPACE + wide;
        *zoom = close.translate(vec2((step / pixel).ceil() * pixel, 0.0));
    }
    let (left, _) = buttons_of(look.desktop);
    let from = match buttons.get(left.len().wrapping_sub(1)) {
        Some((_, button)) if button_size(look.desktop).is_none() => button.right(),
        Some((_, button)) => button.right() + button.left() - bar.left(),
        None => bar.left(),
    };
    let to = match buttons.get(left.len()) {
        Some((_, button)) if button_size(look.desktop).is_none() => button.left(),
        Some((_, button)) if look.desktop == Desktop::Be => button.left(),
        Some((_, button)) => button.left() - (bar.right() - buttons[buttons.len() - 1].1.right()),
        None => bar.right(),
    };
    // What the buttons leave to the title.
    let middle = snap(
        painter,
        Rect::from_min_max(pos2(from, bar.top()), pos2(to, bar.bottom())),
    );
    let left_aligned = matches!(
        look.desktop,
        Desktop::Indigo
            | Desktop::Warp
            | Desktop::Plex
            | Desktop::Be
            | Desktop::Windows2000
            | Desktop::Amiga
            | Desktop::Kde
            | Desktop::Bluecurve
            | Desktop::Luna
    );
    let start = if left_aligned {
        let space = match look.desktop {
            _ if buttons.is_empty() => 8.0,
            Desktop::Be => buttons[0].1.right() + TAB_SPACE - middle.left(),
            Desktop::Amiga => 4.0,
            Desktop::Plex
            | Desktop::Windows2000
            | Desktop::Kde
            | Desktop::Bluecurve
            | Desktop::Luna => 2.0,
            _ => 8.0,
        };
        middle.left() + space
    } else {
        bar.center().x - wide / 2.0
    };

    fill(painter, bar, color);
    let top_line = bar.with_max_y(bar.top() + line);
    let bottom_line = bar.with_min_y(bar.bottom() - line);
    match look.desktop {
        Desktop::Photon => {
            if active {
                let top = mix(color, look.glow(), look.pick(0.15, 0.3));
                let low = mix(color, look.shade(), 0.06);
                graded(painter, bar, 0.0, |at| mix(top, low, at));
            }
            let (lit, shaded) = tints(look, color);
            fill(painter, top_line, lit);
            if to < bar.right() {
                let tray = Rect::from_min_max(pos2(to, bar.top()), bar.max);
                let top = mix(look.panel, look.light_edge, 0.8);
                graded(painter, tray, 0.0, |at| mix(top, look.panel, at));
                let side = tray.with_max_x(tray.left() + line);
                fill(painter, side, look.outline);
                fill(painter, side.translate(vec2(line, 0.0)), look.light_edge);
            }
            fill(painter, bottom_line, shaded);
        }
        Desktop::Indigo | Desktop::Motif => {
            let (lit, shaded) = tints(look, color);
            edges_of(painter, middle, motif_edge(painter, look), lit, shaded);
        }
        Desktop::Next => edges_of(painter, bar, line, look.panel, look.dark_edge),
        Desktop::Warp => {
            fill(painter, bar, look.panel);
            let strip = middle.shrink(line_width(painter, 2.0));
            fill(painter, strip, color);
            edges_of(painter, strip, line, look.dark_edge, look.light_edge);
        }
        Desktop::Windows3 => fill(painter, bottom_line, look.outline),
        Desktop::Plex => {
            if active {
                // It gets lighter towards its lower edge.
                let low = mix(color, PLEX_LIGHT, look.pick(0.9, 0.35));
                graded(painter, bar, 0.0, |at| mix(color, low, at));
                fill(painter, top_line, mix(color, LIGHT, 0.12));
            }
            fill(
                painter,
                bottom_line,
                mix(color, look.shade(), look.pick(0.12, 0.4)),
            );
        }
        Desktop::Platinum => {
            let (lit, shaded) = (
                mix(color, look.glow(), look.pick(0.38, 0.6)),
                mix(color, look.shade(), look.pick(0.38, 0.7)),
            );
            fill(painter, top_line, lit);
            fill(painter, bottom_line, shaded);
            if active {
                let colors = [lit, shaded];
                stripes(painter, middle, start, wide, colors);
            }
        }
        Desktop::Macintosh => {
            if active {
                fill(painter, top_line, look.light_edge);
                let above = bottom_line.translate(vec2(0.0, -line));
                fill(painter, above, look.dark_edge);
                let dark = look.pick(color, look.panel);
                let colors = [mix(look.panel, look.outline, 0.53), dark];
                stripes(painter, middle, start, wide, colors);
            }
            fill(painter, bottom_line, look.outline);
        }
        Desktop::Be => {
            fill(painter, bottom_line, look.dark_edge);
            let end = match buttons.get(1) {
                Some((_, zoom)) => zoom.right() + buttons[0].1.left() - bar.left(),
                None => start + wide + 8.0,
            };
            let tab = snap(painter, bar.with_max_x(end));
            fill(painter, tab, look.outline);
            let face = if active { be_yellow(look) } else { look.panel };
            let inner = tab.shrink(line);
            fill(painter, inner, face);
            let (lit, dark) = (mix(face, look.glow(), 0.5), mix(face, look.shade(), 0.2));
            edges_of(painter, inner, line, lit, dark);
        }
        Desktop::Compact => {
            if active {
                stripes(painter, middle, start, wide, [look.outline, look.panel]);
            }
            fill(painter, bottom_line, look.outline);
        }
        Desktop::Windows2000 => {
            if let Some((from, to)) = ends(look, active) {
                graded_across(painter, bar, |at| mix(from, to, at));
            }
        }
        Desktop::Charcoal => {
            if active {
                let lit = mix(color, look.glow(), look.pick(1.0, 0.6));
                let shaded = mix(color, look.dark_edge, look.pick(0.6, 0.7));
                stripes(painter, middle, start, wide, [lit, shaded]);
            }
            fill(
                painter,
                bottom_line,
                look.pick(look.outline, Color32::BLACK),
            );
        }
        Desktop::Amiga => {
            fill(painter, bottom_line, look.outline);
            let above = bottom_line.translate(vec2(0.0, -line));
            fill(painter, above, look.light_edge);
            let rest = middle.with_max_y(above.top());
            stripes(painter, rest, start, wide, [ink, look.panel]);
        }
        Desktop::Kde => {
            let (lit, shaded) = tints(look, color);
            fill(painter, top_line, lit);
            fill(painter, bottom_line, shaded);
        }
        Desktop::Bluecurve => {
            fill(painter, top_line, mix(color, LIGHT, 0.35));
            fill(painter, bottom_line, mix(color, Color32::BLACK, 0.25));
        }
        Desktop::Luna => {
            if let Some((low, high)) = ends(look, active) {
                graded(painter, bar, 0.0, |at| mix(high, low, at));
            }
            fill(painter, top_line, mix(color, LIGHT, look.pick(0.6, 0.4)));
        }
        Desktop::Manager => fill(painter, bottom_line, look.outline),
    }
    if with_buttons && matches!(look.desktop, Desktop::Bluecurve | Desktop::Luna) {
        round_corners(painter, bar, look.panel);
    }
    let top = bar.center().y - words.size().y / 2.0;
    galley(
        &painter.with_clip_rect(painter.clip_rect().intersect(middle)),
        pos2(start, top),
        words,
    );
    TitleBar {
        rect: bar,
        body,
        buttons,
    }
}

/// Between the title and the boxes on the tab of BeOS.
const TAB_SPACE: f32 = 7.0;

/// Takes the upper corners off a bar, in three steps.
fn round_corners(painter: &Painter, bar: Rect, color: Color32) {
    let line = line_width(painter, 1.0);
    for (row, inset) in [3.0, 2.0, 1.0].into_iter().enumerate() {
        let top = bar.top() + row as f32 * line;
        let strip = Rect::from_x_y_ranges(bar.x_range(), top..=top + line);
        fill(painter, strip.with_max_x(bar.left() + inset * line), color);
        fill(painter, strip.with_min_x(bar.right() - inset * line), color);
    }
}

/// The title in the type of the desktop.
fn words(painter: &Painter, look: &Theme, title: &str, ink: Color32) -> Arc<Galley> {
    let font = match look.desktop {
        Desktop::Photon | Desktop::Motif => look.body(),
        _ => look.bold(),
    };
    let mut format = TextFormat::simple(font, ink);
    format.italics = look.desktop == Desktop::Indigo;
    painter.layout_job(LayoutJob::single_section(title.to_owned(), format))
}

/// Six pairs of lines at both sides of the title, where there is room for them.
fn stripes(painter: &Painter, middle: Rect, start: f32, wide: f32, colors: [Color32; 2]) {
    const PAIRS: usize = 6;
    const SPACE: f32 = 8.0;
    let line = line_width(painter, 1.0);
    let pixel = 1.0 / painter.pixels_per_point();
    let high = (2 * PAIRS) as f32 * line;
    let above = ((middle.height() - high) / 2.0 / pixel).round() * pixel;
    for (left, right) in [
        (middle.left(), start - SPACE),
        (start + wide + SPACE, middle.right()),
    ] {
        if right - left < SPACE {
            continue;
        }
        for row in 0..2 * PAIRS {
            let top = middle.top() + above + row as f32 * line;
            let stripe = Rect::from_min_max(pos2(left, top), pos2(right, top + line));
            fill(painter, stripe, colors[row % 2]);
        }
    }
}

/// IRIX has deeper bevels than CDE.
fn motif_edge(painter: &Painter, look: &Theme) -> f32 {
    let deep = look.desktop == Desktop::Indigo;
    line_width(painter, if deep { 2.0 } else { 1.0 })
}

pub enum Press {
    Once,
    Twice,
}

/// Shows one button of the title bar.
pub fn button(
    ui: &mut Ui,
    rect: Rect,
    button: Button,
    active: bool,
    maximized: bool,
) -> Option<Press> {
    let look = theme::of(ui.ctx());
    let name = match button {
        Button::Menu => "Window menu",
        Button::Minimise => "Minimise",
        Button::Maximise if maximized => "Restore",
        Button::Maximise => "Maximise",
        Button::Close => "Close",
    };
    // Reachable by pointer only, so Tab stays among the board's own controls.
    let id = ui.scope_id().with(("title button", button as u8));
    let response = ui.interact(rect, id, Sense::CLICK);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    let pen = Pen {
        painter: ui.painter(),
        look,
        rect: snap(ui.painter(), rect),
        button,
        state: State::of(&response, true),
        active,
        maximized,
        line: line_width(ui.painter(), 1.0),
    };
    pen.paint();
    if response.double_clicked() {
        Some(Press::Twice)
    } else {
        response.clicked().then_some(Press::Once)
    }
}

/// Draws one button.
struct Pen<'a> {
    painter: &'a Painter,
    look: &'static Theme,
    rect: Rect,
    button: Button,
    state: State,
    active: bool,
    maximized: bool,
    line: f32,
}

impl Pen<'_> {
    fn paint(&self) {
        match self.look.desktop {
            Desktop::Photon => self.photon(),
            Desktop::Indigo | Desktop::Motif => self.motif(),
            Desktop::Next => self.next(),
            Desktop::Warp => self.warp(),
            Desktop::Windows3 => self.windows3(),
            Desktop::Plex => self.plex(),
            Desktop::Platinum | Desktop::Macintosh | Desktop::Charcoal => self.macintosh(),
            Desktop::Be => self.be(),
            Desktop::Compact => self.compact(),
            Desktop::Windows2000 | Desktop::Kde => self.grey(),
            Desktop::Bluecurve | Desktop::Luna => self.glass(),
            Desktop::Amiga => self.amiga(),
            Desktop::Manager => self.manager(),
        }
    }

    fn square(&self, size: f32) -> Rect {
        centred(self.painter, self.rect, size)
    }

    /// A bar of `size` in the middle of the button.
    fn bar(&self, size: Vec2) -> Rect {
        let square = self.square(size.x);
        let height = line_width(self.painter, size.y);
        let top = square.center().y - height / 2.0;
        let bar = Rect::from_min_size(pos2(square.left(), top), vec2(square.width(), height));
        snap(self.painter, bar)
    }

    fn fill(&self, rect: Rect, color: Color32) {
        fill(self.painter, rect, color);
    }

    fn frame(&self, rect: Rect, color: Color32) {
        outline(self.painter, rect, 1.0, color);
    }

    /// A window with a title bar.
    fn window(&self, rect: Rect, color: Color32) {
        self.frame(rect, color);
        self.fill(rect.with_max_y(rect.top() + 2.0 * self.line), color);
    }

    /// Small grey boxes with a triangle and a line, the lines of the menu and the nested
    /// squares of the close box.
    fn photon(&self) {
        let (look, line) = (self.look, self.line);
        let on_bar = self.button == Button::Menu;
        self.frame(
            self.rect,
            if self.state.hovered && !on_bar {
                look.active
            } else {
                look.outline
            },
        );
        let inner = self.rect.shrink(line);
        if look.dark {
            let pressed = self.state.pressed;
            buttons::shaded(self.painter, inner, look, pressed, Grain::Down);
        } else {
            let (light, dark) = (Color32::WHITE, mix(look.panel, look.outline, 0.35));
            let (top, bottom) = if self.state.pressed {
                (dark, light)
            } else {
                (light, dark)
            };
            graded(self.painter, inner, 0.0, |at| mix(top, bottom, at));
        }
        let ink = look.ink;
        match self.button {
            Button::Menu => {
                let (bar, step) = (self.bar(vec2(8.0, 1.0)), line_width(self.painter, 3.0));
                for row in [-1.0, 0.0, 1.0] {
                    self.fill(bar.translate(vec2(0.0, row * step)), ink);
                }
            }
            Button::Close => {
                self.frame(self.square(8.0), ink);
                self.fill(self.square(4.0), ink);
            }
            Button::Maximise if self.maximized => self.window(self.square(8.0), ink),
            Button::Minimise | Button::Maximise => {
                let up = self.button == Button::Maximise;
                let square = self.square(8.0);
                wedge(self.painter, square, up, ink);
                let edge = if up {
                    square.with_max_y(square.top() + line)
                } else {
                    square.with_min_y(square.bottom() - line)
                };
                self.fill(edge, ink);
            }
        }
    }

    /// A part of the bar itself, set off by its bevel.
    fn motif(&self) {
        let look = self.look;
        let (color, ink) = colors(look, self.active);
        let surface = match (self.state.pressed, self.state.hovered) {
            (true, _) => mix(color, look.shade(), look.pick(0.2, 0.4)),
            (_, true) => mix(color, look.glow(), look.pick(0.15, 0.3)),
            _ => color,
        };
        let (lit, shaded) = tints(look, color);
        let (top_left, bottom_right) = if self.state.pressed {
            (shaded, lit)
        } else {
            (lit, shaded)
        };
        self.fill(self.rect, surface);
        let edge = motif_edge(self.painter, look);
        edges_of(self.painter, self.rect, edge, top_left, bottom_right);
        let sign = match self.button {
            Button::Menu => self.bar(vec2(11.0, 4.0)),
            Button::Minimise => self.square(4.0),
            Button::Maximise | Button::Close => self.square(11.0),
        };
        if look.desktop == Desktop::Indigo {
            // The signs of IRIX are outlined and cast a shadow.
            self.fill(sign.translate(Vec2::splat(self.line)), Color32::BLACK);
            self.fill(sign, surface);
            self.frame(sign, ink);
        } else {
            let on = self.button == Button::Maximise && self.maximized;
            let (top_left, bottom_right) = if on { (shaded, lit) } else { (lit, shaded) };
            edges_of(self.painter, sign, self.line, top_left, bottom_right);
        }
    }

    fn next(&self) {
        let face = buttons::face(self.painter, self.rect, Part::Bar, self.state);
        let sign = self.square(9.0).translate(face.shift);
        if self.button == Button::Close {
            cross(self.painter, sign, face.ink);
        } else {
            self.window(sign, face.ink);
        }
    }

    /// Signs that are engraved in the grey of the bar.
    fn warp(&self) {
        let look = self.look;
        if self.button == Button::Menu {
            return icon(self.painter, self.square(14.0));
        }
        if self.state.hovered {
            self.fill(self.rect, mix(look.panel, look.light_edge, 0.6));
        }
        if self.state.pressed {
            self.fill(self.rect, mix(look.panel, look.dark_edge, 0.5));
        }
        // Engraved by a light edge below dark lines, or by a dark one below light lines.
        let (ink, below) = look.pick(
            (look.dark_edge, look.light_edge),
            (look.ink, look.dark_edge),
        );
        let engraved = |rect: Rect| {
            self.frame(rect.translate(Vec2::splat(self.line)), below);
            self.frame(rect, ink);
        };
        match self.button {
            Button::Minimise => engraved(self.square(6.0)),
            Button::Maximise if self.maximized => {
                engraved(self.square(12.0));
                engraved(self.square(6.0));
            }
            _ => engraved(self.square(12.0)),
        }
        if self.button == Button::Close {
            let sign = self.square(7.0);
            cross(self.painter, sign.translate(Vec2::splat(self.line)), below);
            cross(self.painter, sign, ink);
        }
    }

    /// A flat box with a long bar for the menu, and raised triangles.
    fn windows3(&self) {
        let look = self.look;
        if self.button == Button::Menu {
            self.fill(self.rect, look.outline);
            let inner = Rect::from_min_max(self.rect.min, self.rect.max - Vec2::splat(self.line));
            let surface = if self.state.pressed {
                look.dark_edge
            } else {
                look.panel
            };
            self.fill(inner, surface);
            let sign = self.bar(vec2(12.0, 3.0));
            self.fill(sign.translate(Vec2::splat(self.line)), look.dark_edge);
            self.fill(sign, look.pick(LIGHT, look.ink));
            return self.frame(sign, look.outline);
        }
        let face = buttons::face(self.painter, self.rect, Part::Bar, self.state);
        let sign = self.square(8.0).translate(face.shift);
        if self.button == Button::Maximise && self.maximized {
            let (up, down) = sign.split_top_bottom_at_fraction(0.5);
            let apart = vec2(0.0, self.line);
            wedge(self.painter, up.translate(-apart), true, face.ink);
            wedge(self.painter, down.translate(apart), false, face.ink);
        } else {
            let up = self.button == Button::Maximise;
            wedge(self.painter, sign, up, face.ink);
        }
    }

    /// Blue buttons in the bar, with darker engraved signs.
    fn plex(&self) {
        let (look, line) = (self.look, self.line);
        if self.button == Button::Menu {
            return icon(self.painter, self.square(14.0));
        }
        let corner = look.corner;
        let base = look.active;
        let rim = mix(base, look.pick(PLEX_DARK, look.dark_edge), 0.35);
        // Dark signs with a light edge below them, or light ones with a dark edge.
        let (ink, engraved) = look.pick(
            (mix(base, PLEX_DARK, 0.7), mix(base, LIGHT, 0.6)),
            (look.ink, mix(base, look.dark_edge, 0.6)),
        );
        let faded = |color: Color32| {
            if self.active {
                color
            } else {
                mix(color, look.panel, 0.4)
            }
        };
        rounded(self.painter, self.rect, corner, faded(rim));
        let lit = if self.state.hovered { 0.3 } else { 0.0 };
        let top = mix(mix(base, LIGHT, look.pick(0.42, 0.28)), LIGHT, lit);
        let low = mix(mix(base, LIGHT, look.pick(0.18, 0.1)), LIGHT, lit);
        let inner = self.rect.shrink(line);
        graded(self.painter, inner, corner - 1.0, |at| {
            let at = if self.state.pressed { 1.0 - at } else { at };
            faded(mix(top, low, at))
        });
        let below = Vec2::splat(line);
        for (offset, color) in [(below, engraved), (Vec2::ZERO, ink)] {
            let color = faded(color);
            match self.button {
                Button::Close => cross(self.painter, self.square(8.0).translate(offset), color),
                Button::Minimise => {
                    let square = self.square(8.0).translate(offset);
                    self.fill(square.with_min_y(square.bottom() - 2.0 * line), color);
                }
                _ if self.maximized => {
                    // Two windows, of which the front one covers the other.
                    let square = self.square(9.0).translate(offset);
                    let size = square.size() * 0.7;
                    let back = pos2(square.right() - size.x, square.top());
                    let front = pos2(square.left(), square.bottom() - size.y);
                    self.window(Rect::from_min_size(back, size), color);
                    let front = Rect::from_min_size(front, size);
                    self.fill(front, faded(low));
                    self.window(front, color);
                }
                _ => self.window(self.square(9.0).translate(offset), color),
            }
        }
    }

    /// Small boxes in the stripes, of which the one that closes is empty.
    fn macintosh(&self) {
        let (look, line) = (self.look, self.line);
        let soft = look.desktop != Desktop::Macintosh;
        let (bar, _) = colors(look, self.active);
        let (ink, lit) = if soft {
            // Set into the bar.
            let rim = self.rect.expand(line);
            let (lit, shaded) = (
                mix(bar, look.glow(), 0.5),
                mix(bar, look.shade(), look.pick(0.3, 0.7)),
            );
            edges_of(self.painter, rim, line, shaded, lit);
            let ink = if self.active { look.ink } else { look.faint };
            (ink, look.light_edge)
        } else {
            (mac_line(look), look.light_edge)
        };
        let inner = self.rect.shrink(line);
        let grey = if soft { look.panel } else { MAC_GREY };
        if soft {
            self.fill(self.rect, ink);
            let (top, bottom) = (mix(bar, look.shade(), look.pick(0.1, 0.4)), look.light_edge);
            graded(self.painter, inner, 0.0, |at| mix(top, bottom, at));
        } else {
            // A dark blue line and a lavender one, which change sides.
            self.fill(self.rect, grey);
            edges_of(self.painter, self.rect, line, ink, lit);
            edges_of(self.painter, inner, line, lit, ink);
        }
        if self.state.pressed {
            self.fill(inner, mix(grey, Color32::BLACK, 0.6));
        } else if self.state.hovered {
            self.frame(inner, look.active);
        }
        match self.button {
            Button::Maximise => {
                let part = Rect::from_min_size(self.rect.min, self.rect.size() * 0.6);
                self.frame(part, ink);
            }
            Button::Minimise => {
                let offset = vec2(0.0, 1.5 * line);
                let middle = self.bar(vec2(self.rect.width(), 1.0));
                self.fill(middle.translate(-offset), ink);
                self.fill(middle.translate(offset), ink);
            }
            Button::Menu | Button::Close => {}
        }
    }

    /// The two overlapping parts of `square` that stand for a window among others.
    fn overlapping(&self, square: Rect, part: f32) -> (Rect, Rect) {
        let size = square.size() * part;
        let back = pos2(square.right() - size.x, square.top());
        let front = pos2(square.left(), square.bottom() - size.y);
        (
            snap(self.painter, Rect::from_min_size(back, size)),
            snap(self.painter, Rect::from_min_size(front, size)),
        )
    }

    /// The signs that the desktops after Windows 95 share, on a button of `ground`.
    fn sign(&self, shift: Vec2, ink: Color32, ground: Color32) {
        let square = |size: f32| self.square(size).translate(shift);
        match self.button {
            Button::Close => cross(self.painter, square(8.0), ink),
            Button::Minimise => {
                let square = square(8.0);
                self.fill(square.with_min_y(square.bottom() - 2.0 * self.line), ink);
            }
            // KDE shows a smaller box, the others two.
            Button::Maximise if self.maximized && self.look.desktop == Desktop::Kde => {
                self.window(square(6.0), ink);
            }
            Button::Maximise if self.maximized => {
                let (back, front) = self.overlapping(square(10.0), 0.7);
                self.window(back, ink);
                self.fill(front, ground);
                self.window(front, ink);
            }
            Button::Maximise => self.window(square(10.0), ink),
            Button::Menu => {}
        }
    }

    /// A cross and a rectangle in boxes, drawn in ink on the tab.
    fn be(&self) {
        let look = self.look;
        let (_, ink) = colors(look, self.active);
        let tab = if self.active {
            be_yellow(look)
        } else {
            look.panel
        };
        let ground = match (self.state.pressed, self.state.hovered) {
            (true, _) => mix(tab, ink, 0.35),
            (_, true) => mix(tab, LIGHT, 0.45),
            _ => mix(tab, LIGHT, 0.15),
        };
        self.fill(self.rect, ground);
        self.frame(self.rect, ink);
        if self.button == Button::Close {
            cross(self.painter, self.square(6.0), ink);
        } else if self.maximized {
            let (back, front) = self.overlapping(self.square(8.0), 0.7);
            self.frame(back, ink);
            self.fill(front, ground);
            self.frame(front, ink);
        } else {
            self.frame(self.square(6.0), ink);
        }
    }

    /// A small empty square.
    fn compact(&self) {
        let look = self.look;
        self.fill(self.rect, look.outline);
        if !self.state.pressed {
            self.fill(self.rect.shrink(self.line), look.panel);
            if self.state.hovered {
                self.frame(self.rect.shrink(2.0 * self.line), look.outline);
            }
        }
    }

    /// Raised buttons in the colour of the panel, and the icon of the application.
    fn grey(&self) {
        let (look, line) = (self.look, self.line);
        if self.button == Button::Menu {
            return icon(self.painter, self.square(14.0));
        }
        let surface = if self.state.hovered {
            mix(look.button, look.glow(), look.pick(0.4, 0.2))
        } else {
            look.button
        };
        let bevelled = if look.desktop == Desktop::Kde {
            self.fill(self.rect, look.outline);
            self.rect.shrink(line)
        } else {
            self.rect
        };
        let pressed = self.state.pressed;
        buttons::relief(self.painter, bevelled, look, surface, pressed);
        let faint = look.desktop == Desktop::Kde && !self.active;
        let ink = if faint { look.faint } else { look.ink };
        let shift = if pressed && look.desktop == Desktop::Windows2000 {
            line
        } else {
            0.0
        };
        self.sign(Vec2::splat(shift), ink, surface);
    }

    /// Rounded buttons a little lighter than the bar, with light signs.
    fn glass(&self) {
        let (look, line) = (self.look, self.line);
        let luna = look.desktop == Desktop::Luna;
        if self.button == Button::Menu {
            if luna {
                return icon(self.painter, self.square(14.0));
            }
            let (_, ink) = colors(look, self.active);
            let lit = self.state.hovered || self.state.pressed;
            let ink = if lit { LIGHT } else { ink };
            return wedge(self.painter, self.square(9.0), false, ink);
        }
        let (color, _) = colors(look, self.active);
        let color = match ends(look, self.active) {
            _ if luna && self.button == Button::Close => {
                let red = look.pick(hex(0xD8472E), hex(0xA83424));
                if self.active {
                    red
                } else {
                    mix(red, color, 0.5)
                }
            }
            Some((low, high)) => mix(low, high, 0.5),
            None => color,
        };
        let face = match (self.state.pressed, self.state.hovered) {
            (true, _) => mix(color, Color32::BLACK, 0.2),
            (_, true) => mix(color, LIGHT, 0.4),
            _ => mix(color, LIGHT, 0.2),
        };
        let rim = if luna {
            mix(color, LIGHT, 0.7)
        } else {
            mix(color, Color32::BLACK, 0.3)
        };
        rounded(self.painter, self.rect, 3.0, rim);
        let top = mix(face, LIGHT, 0.2);
        graded(self.painter, self.rect.shrink(line), 2.0, |at| {
            mix(top, face, at)
        });
        self.sign(Vec2::ZERO, LIGHT, face);
    }

    /// Flat boxes with a white frame: a dot to close, and small or overlapping squares.
    fn amiga(&self) {
        let look = self.look;
        let (bar, line_ink) = colors(look, self.active);
        let (ground, ink) = if self.state.pressed {
            (look.active, look.selected_ink)
        } else {
            (bar, line_ink)
        };
        let frame = if self.state.hovered {
            look.active
        } else {
            line_ink
        };
        self.fill(self.rect, ground);
        self.frame(self.rect, frame);
        match self.button {
            Button::Close => self.fill(self.square(4.0), ink),
            Button::Maximise if !self.maximized => {
                let (back, front) = self.overlapping(self.square(8.0), 0.65);
                self.fill(back, ink);
                self.fill(front, ground);
                self.frame(front, ink);
            }
            _ => self.frame(self.square(6.0), ink),
        }
    }

    /// The grey box of the system menu, and a joined pair of buttons with arrows.
    fn manager(&self) {
        let look = self.look;
        let face = buttons::face(self.painter, self.rect, Part::Bar, self.state);
        if self.button == Button::Menu {
            let sign = self.bar(vec2(11.0, 4.0)).translate(face.shift);
            self.fill(sign, look.pick(LIGHT, look.ink));
            return self.frame(sign, look.outline);
        }
        let sign = self.square(8.0).translate(face.shift);
        if self.button == Button::Maximise && self.maximized {
            self.frame(self.square(6.0).translate(face.shift), face.ink);
        } else {
            let up = self.button == Button::Maximise;
            signs::arrow(self.painter, sign, up, 3.0, [face.ink; 3]);
        }
    }
}

/// The blue lines of the boxes and the arrows of System 7.
pub fn mac_line(look: &Theme) -> Color32 {
    look.pick(
        Color32::from_rgb(0x33, 0x33, 0x66),
        Color32::from_rgb(0xA8, 0xA8, 0xE8),
    )
}

/// The face of the boxes of System 7.
const MAC_GREY: Color32 = Color32::from_rgb(0xA4, 0xA4, 0xA4);

/// The small icon of the application: a board with three columns.
fn icon(painter: &Painter, rect: Rect) {
    let look = theme::of(painter.ctx());
    let line = line_width(painter, 1.0);
    fill(painter, rect, look.pick(look.outline, look.dark_edge));
    let inner = inside(painter, rect, 1.0);
    fill(painter, inner, look.pick(LIGHT, look.ink));
    fill(
        painter,
        inner.with_max_y(inner.top() + 2.0 * line),
        look.active,
    );
    let wide = line_width(painter, 3.0);
    let step = (inner.width() - wide - 2.0 * line) / 2.0;
    for (column, high) in [8.0, 4.0, 6.0].into_iter().enumerate() {
        let min = inner.min + vec2(line + column as f32 * step, 3.0 * line);
        let card = Rect::from_min_size(min, vec2(wide, line_width(painter, high)));
        fill(painter, card.intersect(inner), look.active);
    }
}

/// Two sharp diagonals, which move by one pixel of the screen in each row.
fn cross(painter: &Painter, square: Rect, color: Color32) {
    let pixel = 1.0 / painter.pixels_per_point();
    let width = line_width(painter, 1.0) + pixel;
    let travel = square.width() - width;
    let rows = (travel / pixel).round() as usize + 1;
    let space = ((square.height() / pixel - rows as f32) / 2.0).floor() * pixel;
    let mut mesh = Mesh::default();
    for row in 0..rows {
        let along = row as f32 * pixel;
        for left in [along, travel - along] {
            let min = square.min + vec2(left, space + along);
            mesh.add_colored_rect(Rect::from_min_size(min, vec2(width, pixel)), color);
        }
    }
    painter.add(mesh);
}
