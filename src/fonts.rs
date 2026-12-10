use eframe::egui::{self, FontData, FontDefinitions, FontFamily};
use std::fs;

const CHINESE_FONT_NAME: &str = "system-chinese";
const CHINESE_FONT_PATH: &str = "/System/Library/Fonts/Hiragino Sans GB.ttc";
const MONOSPACE_FONT_NAME: &str = "system-menlo";
const MONOSPACE_FONT_PATH: &str = "/System/Library/Fonts/Menlo.ttc";

pub fn configure(context: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    if insert_font(&mut fonts, CHINESE_FONT_NAME, CHINESE_FONT_PATH) {
        if let Some(family) = fonts.families.get_mut(&FontFamily::Proportional) {
            family.insert(0, CHINESE_FONT_NAME.to_owned());
        }
        if let Some(family) = fonts.families.get_mut(&FontFamily::Monospace) {
            family.insert(0, CHINESE_FONT_NAME.to_owned());
        }
    }

    if insert_font(&mut fonts, MONOSPACE_FONT_NAME, MONOSPACE_FONT_PATH) {
        if let Some(family) = fonts.families.get_mut(&FontFamily::Monospace) {
            family.insert(0, MONOSPACE_FONT_NAME.to_owned());
        }
    }

    context.set_fonts(fonts);
}

fn insert_font(fonts: &mut FontDefinitions, name: &str, path: &str) -> bool {
    let Ok(bytes) = fs::read(path) else {
        return false;
    };

    fonts
        .font_data
        .insert(name.to_owned(), FontData::from_owned(bytes).into());
    true
}
