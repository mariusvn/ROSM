//! French catalog: (English source string, French translation) pairs, one file per area of the code.

mod app_main;
mod app_panels;
mod app_3d;
mod app_map;
mod app_dialogs;
mod app_styles;
mod osm_core;
mod osm_edit;
mod osm_validate;
mod b3d_api_presets;

pub fn entries() -> impl Iterator<Item = (&'static str, &'static str)> {
    [
        app_main::ENTRIES,
        app_panels::ENTRIES,
        app_3d::ENTRIES,
        app_map::ENTRIES,
        app_dialogs::ENTRIES,
        app_styles::ENTRIES,
        osm_core::ENTRIES,
        osm_edit::ENTRIES,
        osm_validate::ENTRIES,
        b3d_api_presets::ENTRIES,
    ]
    .into_iter()
    .flatten()
    .copied()
}
