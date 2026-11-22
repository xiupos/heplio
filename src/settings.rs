//! The settings both programs read, GSettings's `net.xiupos.Heplio`: the saved queries, which the
//! app writes, and the sort, and the window's size, which are the app's own

use crate::Query;
use gio::prelude::*;

pub const ID: &str = "net.xiupos.Heplio";

/// The settings, by the schema `build.rs` compiles, which has this build's keys, while it is there;
/// else by the installed one. None without either, which GLib would make a crash
pub fn open() -> Option<gio::Settings> {
    let installed = gio::SettingsSchemaSource::default();
    let built = gio::SettingsSchemaSource::from_directory(env!("SCHEMA_DIR"), installed.as_ref(), false).ok();
    let schema = built.and_then(|s| s.lookup(ID, false)).or_else(|| installed?.lookup(ID, true))?;
    Some(gio::Settings::new_full(&schema, None::<&gio::SettingsBackend>, None))
}

pub fn saved(settings: &gio::Settings) -> Vec<Query> {
    let saved: Vec<(String, String)> = settings.value("queries").get().unwrap_or_default();
    saved.into_iter().map(|(q, sort)| Query { q, sort }).collect()
}

pub fn set_saved(settings: &gio::Settings, saved: &[Query]) {
    let saved: Vec<(String, String)> = saved.iter().map(|q| (q.q.clone(), q.sort.clone())).collect();
    settings.set_value("queries", &saved.to_variant()).ok();
}
