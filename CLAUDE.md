# Heplio

A search of INSPIRE-HEP that keeps no papers: a command (`heplio`), a GNOME app (`heplio-gtk`),
and an iOS app. They share behaviour, not code or design. Each folder has its own `CLAUDE.md`,
with the notes for its part; this one has what they share. No library: no tags, notes, files, or
PDFs kept.

| Folder | Contents |
|---|---|
| `spec/` | What every program does (`SPEC.md`), with examples (`cases.json`), in no particular language |
| `heplio/` | The crate `heplio`: the library, the reference implementation of the spec, and the command |
| `gtk/` | The crate `heplio-gtk`: the GNOME app, on the library |
| `ios/` | The iOS and iPadOS app, in Swift: the spec implemented again |

## The spec

- **Behaviour** goes into `spec/SPEC.md` first, with examples in `spec/cases.json`, then into the
  library (`heplio/src/lib.rs`), then into the iOS app (`ios/HeplioApp.swiftpm/Sources/Core.swift`), or say that it
  has not caught up.
- `just test` runs the crates' tests and the iOS app's against `spec/cases.json`. Run it after
  any change to `spec/`.

## The repository

- One Cargo workspace at the top (`heplio`, `gtk`): one `Cargo.lock`, one `target/`, one
  `rustfmt.toml`. Cargo's commands run from the top: `cargo test`, `cargo clippy --all-targets`,
  and `cargo fmt` check both crates; `-p heplio` the library and the command alone, without GTK.
- Both crates have the workspace's version. Meson (`gtk/meson.build`) builds and installs the
  command and the app, with the app's desktop files and the library's settings schema.
- **Keep it small** (`wc -l heplio/src/*.rs heplio/tests/*.rs gtk/src/*.rs`), never squeezing
  code to get there.
- `git log --follow` goes back through the move into these folders.
