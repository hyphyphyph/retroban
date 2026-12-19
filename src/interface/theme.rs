//! The visual language of the whole application, as each of its themes gives it.

use eframe::egui::{
    Color32, Context, FontFamily, FontId, Id, Margin, Rgba, Stroke, Theme as Mode, Vec2,
};
use fontique::QueryFamily;

use super::fonts;
use super::theme_mode::{Appearance, ThemeChoice, ThemeMode};
use super::themes::QNX_PHOTON;

pub const CONTROL_HEIGHT: f32 = 24.0;
/// The colour of text on a title bar and on a dark header.
pub const LIGHT: Color32 = Color32::WHITE;

pub struct Theme {
    pub name: &'static str,

    /// Fills the ordinary surfaces.
    pub panel: Color32,
    pub light_edge: Color32,
    /// Shadows a raised surface.
    pub dark_edge: Color32,
    /// The thin line around controls.
    pub outline: Color32,
    /// Fills text fields.
    pub field: Color32,
    pub active: Color32,
    pub ink: Color32,
    /// Names fields and columns.
    pub label: Color32,
    /// Fills push buttons and option menus.
    pub button: Color32,
    /// Fills lists.
    pub list: Color32,
    /// Fills the trough of a scroll bar.
    pub trough: Color32,
    pub selection: Color32,
    pub selected_ink: Color32,
    /// Disabled labels and the hints of empty fields.
    pub faint: Color32,

    /// In the order in which they are looked for.
    pub fonts: &'static [QueryFamily<'static>],
    pub regular_family: &'static str,
    pub bold_family: &'static str,
    pub body_size: f32,
    pub meta_size: f32,

    /// The lit and shadowed edges of a surface.
    pub edge: f32,
    /// The outline of a control.
    pub line: f32,
    pub corner: f32,
    pub groove: f32,
    pub window_padding: f32,
    pub column_gap: f32,
    pub card_gap: f32,
    pub card_padding: f32,
    pub scrollbar_width: f32,

    /// Decides the shapes of the controls and of the title bar.
    pub desktop: Desktop,
    /// What the list of an option menu and a notice cast.
    pub shadow: Option<Color32>,
    /// Whether this is the dark appearance of the theme.
    pub dark: bool,
}

/// The desktop that a theme comes from, by the manner of its buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Desktop {
    /// Softly shaded from top to bottom inside a dark outline.
    Photon,
    /// A deep bevel in two steps inside an outline, which lights up under the pointer.
    Indigo,
    /// A bare, thin bevel without any outline.
    Motif,
    /// White at the top left, and a black and a grey line at the bottom right.
    Next,
    /// Set into a sunken rim.
    Warp,
    /// A heavy bevel in an outline without its corners, with a bold label.
    Windows3,
    /// Round and nearly white, with a blue rim when it is the default one.
    Plex,
    /// Rounded and shaded, dark while it is pressed.
    Platinum,
    /// Flat and round, black while it is pressed.
    Macintosh,
    /// Softly bevelled in a thin outline with small round corners.
    Be,
    /// Black and white, round and flat, black while it is pressed.
    Compact,
    /// A bevel of two lines without an outline, and flat in the toolbar.
    Windows2000,
    /// Rounded and softly bevelled, with a dark ring when it is the default one.
    Charcoal,
    /// Flat inside a white line, orange while it is pressed.
    Amiga,
    /// A thin bevel inside a dark outline, with a label that stays in place.
    Kde,
    /// Nearly flat, with a white line at the top left.
    Bluecurve,
    /// Round and pale, glowing inside its blue outline.
    Luna,
    /// A thin bevel inside a grey outline, with a bold label.
    Manager,
}

impl Theme {
    /// One of two values, by the appearance.
    pub fn pick<T>(&self, light: T, dark: T) -> T {
        if self.dark { dark } else { light }
    }

    /// What lighter tints are mixed towards.
    pub fn glow(&self) -> Color32 {
        self.pick(Color32::WHITE, self.light_edge)
    }

    /// What darker tints and shadows are mixed towards.
    pub fn shade(&self) -> Color32 {
        self.pick(Color32::BLACK, self.dark_edge)
    }

    /// The dark half of a line that is engraved in a control.
    pub fn engraving(&self) -> Color32 {
        self.pick(self.ink, self.dark_edge)
    }

    /// The colour of text on the ink colour.
    pub fn on_ink(&self) -> Color32 {
        if self.light_ink() { self.panel } else { LIGHT }
    }

    /// Whether text is lighter than what it stands on, which in one theme it always is.
    fn light_ink(&self) -> bool {
        Rgba::from(self.ink).intensity() > 0.5
    }

    fn regular(&self, size: f32) -> FontId {
        FontId::new(size, FontFamily::Name(self.regular_family.into()))
    }

    fn heavy(&self, size: f32) -> FontId {
        FontId::new(size, FontFamily::Name(self.bold_family.into()))
    }

    /// Two desktops set all their controls in one heavy type.
    pub fn body(&self) -> FontId {
        match self.desktop {
            Desktop::Windows3 | Desktop::Macintosh => self.bold(),
            _ => self.regular(self.body_size),
        }
    }

    /// For the titles of cards, and for the names of columns in most themes.
    pub fn bold(&self) -> FontId {
        self.heavy(self.body_size)
    }

    /// For the labels of push buttons and radio buttons.
    pub fn button(&self) -> FontId {
        match self.desktop {
            Desktop::Platinum | Desktop::Manager => self.bold(),
            _ => self.body(),
        }
    }

    /// For the names of fields.
    pub fn caption(&self) -> FontId {
        match self.desktop {
            Desktop::Platinum | Desktop::Indigo | Desktop::Manager => self.bold(),
            _ => self.body(),
        }
    }

    /// For option menus and their lists.
    pub fn menu(&self) -> FontId {
        match self.desktop {
            Desktop::Manager => self.body(),
            _ => self.caption(),
        }
    }

    /// For messages. Presentation Manager sets all but its fields and lists in bold.
    pub fn message(&self) -> FontId {
        match self.desktop {
            Desktop::Manager => self.bold(),
            _ => self.body(),
        }
    }

    /// Whether the text of menus leans.
    pub fn slanted_menus(&self) -> bool {
        self.desktop == Desktop::Indigo
    }

    /// For the small text outside of lists: counts, hints and notices.
    pub fn small(&self) -> FontId {
        match self.desktop {
            Desktop::Manager => self.meta_bold(),
            _ => self.meta(),
        }
    }

    /// For descriptions and dates.
    pub fn meta(&self) -> FontId {
        self.regular(self.meta_size)
    }

    pub fn meta_bold(&self) -> FontId {
        self.heavy(self.meta_size)
    }

    /// How far the shadow of a notice reaches.
    pub fn shadow_width(&self) -> f32 {
        match self.desktop {
            Desktop::Charcoal => 1.0,
            _ => self.edge,
        }
    }

    /// The frame on one side of a dialog.
    pub fn frame(&self) -> f32 {
        self.line + self.edge
    }

    /// Broader edges need a higher bar, to leave room for the glyphs of its buttons.
    pub fn title_bar_height(&self) -> f32 {
        18.0 + 2.0 * self.edge
    }
}

/// The active theme.
pub fn of(ctx: &Context) -> &'static Theme {
    ctx.data(|data| data.get_temp(active_id()))
        .unwrap_or(&QNX_PHOTON.light)
}

fn active_id() -> Id {
    Id::unique("active theme")
}

/// Prepares egui for all the themes and applies the first one.
pub fn install(ctx: &Context, choice: ThemeChoice) {
    ctx.set_fonts(fonts::definitions(
        ThemeMode::ALL
            .map(|mode| mode.theme(Appearance::Light))
            .into_iter(),
    ));
    ctx.options_mut(|options| {
        // However long the press, only movement turns a click into a drag.
        options.input_options.max_click_duration = f64::INFINITY;
        options.zoom_with_keyboard = false;
    });
    apply(ctx, choice);
}

/// Makes a theme the active one for everything that is painted from now on.
pub fn apply(ctx: &Context, choice: ThemeChoice) {
    let look = choice.theme.theme(choice.appearance);
    // egui draws light text with other weights than dark text.
    ctx.set_theme(if look.light_ink() {
        Mode::Dark
    } else {
        Mode::Light
    });
    ctx.data_mut(|data| data.insert_temp(active_id(), look));
    ctx.all_styles_mut(|style| {
        style.animation_time = 0.0;
        style.spacing.item_spacing = Vec2::ZERO;
        style.spacing.window_margin = Margin::ZERO;
        style.spacing.scroll.fade.strength = 0.0;
        style.interaction.selectable_labels = false;
        style.override_font_id = Some(look.body());
        let visuals = &mut style.visuals;
        visuals.override_text_color = None;
        visuals.weak_text_color = Some(look.faint);
        // Selected rows of NeXT are as white as its fields.
        visuals.selection.bg_fill = match look.desktop {
            Desktop::Next => look.panel,
            _ => look.selection,
        };
        visuals.selection.stroke = Stroke::new(1.0, look.selected_ink);
        visuals.text_cursor.stroke = Stroke::new(1.0, look.ink);
        visuals.text_cursor.blink = false;
        visuals.panel_fill = look.panel;
        visuals.window_fill = look.panel;
        visuals.extreme_bg_color = look.field;
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, look.ink);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, look.ink);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, look.ink);
        visuals.widgets.active.fg_stroke = Stroke::new(1.0, look.ink);
    });
}
