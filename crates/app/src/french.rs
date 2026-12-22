//! rosm's own French texts, one file per area of the code; those of the shared crates are in Casing.

use i18n::Entries;

mod building_3d;
mod b3d_presets;
mod dialogs;
mod main;
mod map;
mod panels;

pub const CATALOGS: &[Entries] = &[main::ENTRIES, panels::ENTRIES, building_3d::ENTRIES, map::ENTRIES, dialogs::ENTRIES, b3d_presets::ENTRIES];

#[cfg(test)]
mod tests {
    #[test]
    fn every_ui_string_has_a_french_translation() {
        let crates_directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        i18n::check::assert_translated(crates_directory, super::CATALOGS);
    }
}
