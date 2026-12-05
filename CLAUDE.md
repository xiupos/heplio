# Heplio

A search of INSPIRE-HEP that keeps no papers: a command (`heplio`), a GNOME app (`heplio-gtk`), an iOS app. They share behaviour, not code or design. Each folder has its own `CLAUDE.md`. No library: no tags, notes, files, or PDFs kept.

| Folder | |
|---|---|
| `spec/` | What every program does (`SPEC.md`) and its examples (`cases.json`) |
| `heplio/` | The library (the reference) and the command |
| `gtk/` | The GNOME app, on the library |
| `ios/` | The iOS app, the spec implemented again in Swift |

- Behaviour goes into `spec/SPEC.md` with cases, then `heplio/src/lib.rs`, then `ios/HeplioApp.swiftpm/Sources/Core.swift`. Say if the iOS app has not caught up.
- `just test` runs the crates' and the iOS app's tests. Run it after any change to `spec/`.
- One Cargo workspace: `cargo test`, `cargo clippy --all-targets`, `cargo fmt` from the top; `-p heplio` without GTK. Both crates have the workspace's version. Meson (`gtk/meson.build`) installs the command, the app, and the settings schema.
- A release: the version in `Cargo.toml`, `gtk/meson.build`, and the metainfo's `<releases>`, then a tag `vX.Y.Z`. `.github/workflows/release.yml` makes the release from `just gtk-flatpak`, `gtk-deb`, and `ios-ipa`.
- Keep it small (`wc -l heplio/src/*.rs heplio/tests/*.rs gtk/src/*.rs`), never by squeezing code.
- `git log --follow` goes back through the move into these folders.
