# Heplio

A search of [INSPIRE-HEP](https://inspirehep.net) that keeps no papers. Copy a paper's key or BibTeX into your own library. Not affiliated with INSPIRE.

| | |
|---|---|
| [spec](spec/SPEC.md) | What every program does |
| [heplio](heplio) | The command (Rust) |
| [gtk](gtk) | The GNOME app (Rust, GTK 4, libadwaita) |
| [ios](ios/HeplioApp.swiftpm) | The iPhone and iPad app (SwiftUI) |

## The GNOME app

- Search in INSPIRE's [syntax](https://help.inspirehep.net/knowledge-base/inspire-paper-search/), or by arXiv number, DOI, texkey, or link
- Sort by date, citations, or relevance
- Open a paper's citations, references, and authors as searches
- Save a query with the star

| Key | Action |
|---|---|
| `Ctrl+F`, `Ctrl+L` | Search |
| `Ctrl+D` | Save or remove the query |
| `Ctrl+Shift+C` | Copy the paper's key |
| `Space` | Preview the PDF |

## The command

```sh
heplio search a Juan.M.Maldacena.1 --sort cited
heplio show 1207.7214
heplio refs 1207.7214 --limit 200 --bibtex > refs.bib
heplio saved 1 --keys    # the first query saved in the app
```

`heplio --help` has the rest. The exit status is 1 if nothing was found, and 2 if the command could not run.

## Installing

[Releases](https://github.com/xiupos/heplio/releases) have a Flatpak bundle, a `.deb` for Debian 13, Ubuntu 26.04, or newer, and an unsigned `.ipa` to sideload.

## Building

Rust 1.93+, GLib. The app needs GTK 4.12+ and libadwaita 1.7+.

```sh
cargo install --path heplio                                # the command only
meson setup gtk/build gtk && meson install -C gtk/build    # both, with desktop files and schema
```

`just test` checks both crates and the iOS app against the spec.

## License

[MIT](LICENSE)
