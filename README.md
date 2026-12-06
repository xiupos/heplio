# Heplio

A search of [INSPIRE-HEP](https://inspirehep.net), on GNOME, in a terminal, and on iPhone and iPad. It keeps no papers: copy a paper's key or BibTeX into your own library. Not affiliated with INSPIRE.

| Folder | |
|---|---|
| [spec](spec) | What every program does ([SPEC.md](spec/SPEC.md)) and its test cases |
| [heplio](heplio) | The library and the `heplio` command (Rust) |
| [gtk](gtk) | For GNOME (Rust, GTK 4, libadwaita) |
| [ios](ios/HeplioApp.swiftpm) | For iPhone and iPad (SwiftUI, Swift Playgrounds) |

## The GNOME app

Search in INSPIRE's [syntax](https://help.inspirehep.net/knowledge-base/inspire-paper-search/) (`a Juan.M.Maldacena.1`, `t black hole and topcite 100+`) or by arXiv number, DOI, texkey, or link. Sort by date, citations, or relevance. A paper's citations, references, and authors open as searches. `Space` on a paper previews its PDF. The star saves the query.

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
heplio search 'a Edward.Witten.1 and de > today - 7' --bibtex > week.bib
heplio refs 1207.7214 --limit 200 --bibtex > refs.bib
heplio cites Maldacena:1997re --sort cited --keys
heplio saved                     # the queries saved in the app
heplio saved 1 --bibtex
heplio search 'topcite 1000+' --count
```

Lists give 25 papers unless `--limit`. Exit status: 0; 1 if nothing was found; 2 if it could not run.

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
