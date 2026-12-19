//! Finds the fonts that the themes name among those that are installed.

use eframe::egui::{FontData, FontDefinitions, FontFamily};
use fontique::{
    Attributes, Collection, CollectionOptions, FontStyle, FontWeight, FontWidth, QueryFamily,
    SourceCache,
};
use skrifa::instance::{LocationRef, Size};
use skrifa::raw::types::Tag;
use skrifa::{FontRef, MetadataProvider};

use super::theme::Theme;

/// The fonts of all `themes`, so that changing the theme loads nothing.
///
/// egui's own fonts stay behind the installed ones for characters those lack.
/// The system's index of its fonts is asked, because opening every font to find
/// one can take seconds.
pub fn definitions<'a>(themes: impl Iterator<Item = &'a Theme>) -> FontDefinitions {
    let mut collection = Collection::new(CollectionOptions::default());
    let mut sources = SourceCache::default();

    let mut fonts = FontDefinitions::default();
    let fallback = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    for theme in themes {
        for (family, weight) in [
            (theme.regular_family, FontWeight::NORMAL),
            (theme.bold_family, FontWeight::BOLD),
        ] {
            let mut chain = fallback.clone();
            let found = load(&mut collection, &mut sources, theme.fonts, weight);
            if let Some((name, data)) = found {
                fonts.font_data.insert(name.clone(), data.into());
                chain.insert(0, name);
            }
            fonts
                .families
                .insert(FontFamily::Name(family.into()), chain);
        }
    }
    fonts
}

/// Finds an installed font, with a name that is the same whenever the font is.
fn load(
    collection: &mut Collection,
    sources: &mut SourceCache,
    families: &[QueryFamily<'static>],
    weight: FontWeight,
) -> Option<(String, FontData)> {
    let mut query = collection.query(sources);
    query.set_families(families.iter().copied());
    query.set_attributes(Attributes::new(
        FontWidth::NORMAL,
        FontStyle::Normal,
        weight,
    ));
    let found = query.first_available_font()?;
    let mut data = found.blob.data().to_vec();
    centre_capitals(&mut data, found.index);
    let mut font = FontData::from_owned(data);
    font.index = found.index;
    Some((format!("{} {}", found.blob.id(), found.index), font))
}

/// Moves the baseline of a font so that its capitals stand in the middle of a row.
///
/// Helvetica's many versions place the baseline differently, and labels here are
/// centred in bars and buttons only a few pixels taller than the text. Changing the
/// font itself keeps the text cursor, the selection and fallback fonts in line.
/// A font without the needed measures stays as it is.
fn centre_capitals(data: &mut [u8], index: u32) {
    let Some((shift, fields)) = baseline_shift(data, index) else {
        return;
    };
    for at in fields {
        if let Some(bytes) = data.get_mut(at..at + 2) {
            let value = i16::from_be_bytes([bytes[0], bytes[1]]);
            bytes.copy_from_slice(&value.saturating_add(shift).to_be_bytes());
        }
    }
}

/// How far to move the baseline, in font units, and where the ascents and descents
/// that place it are in the file.
fn baseline_shift(data: &[u8], index: u32) -> Option<(i16, Vec<usize>)> {
    let font = FontRef::from_index(data, index).ok()?;
    let metrics = font.metrics(Size::unscaled(), LocationRef::default());
    let row = metrics.ascent - metrics.descent + metrics.leading;
    let shift = (row + metrics.cap_height?) / 2.0 - metrics.ascent;

    // The ascent and the descent stand side by side in both tables.
    let mut fields = Vec::new();
    for (table, ascent) in [(b"hhea", 4), (b"OS/2", 68)] {
        let tag = Tag::new(table);
        let records = font.table_directory().table_records();
        if let Some(record) = records.iter().find(|record| record.tag() == tag) {
            let at = record.offset() as usize + ascent;
            fields.extend([at, at + 2]);
        }
    }
    Some((shift.round() as i16, fields))
}
