//! The saved queries are shared with the command; the rest is the app's

use crate::Query;
use gio::prelude::*;

pub const ID: &str = "net.xiupos.Heplio";

/// The schema `build.rs` compiles comes first in debug builds, as it has this build's keys; release
/// builds are installed, and keep the build's path out of the binary. None without a schema, where
/// GLib would crash
pub fn open() -> Option<gio::Settings> {
    let installed = gio::SettingsSchemaSource::default();
    let built = cfg!(debug_assertions)
        .then(|| {
            gio::SettingsSchemaSource::from_directory(env!("SCHEMA_DIR"), installed.as_ref(), false).ok()
        })
        .flatten();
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
