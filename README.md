# Heplio

A search of [INSPIRE-HEP](https://inspirehep.net) for papers, on GNOME, in a terminal, and on iPhone and iPad. It shows what INSPIRE finds and keeps no papers: copy a paper's key or BibTeX into your own library. Heplio is not affiliated with INSPIRE.

| | |
|---|---|
| [spec](spec) | What every Heplio program does ([SPEC.md](spec/SPEC.md)), with examples that each runs ([cases.json](spec/cases.json)) |
| [heplio](heplio) | The library and the `heplio` command, in Rust |
| [gtk](gtk) | The GNOME app, `heplio-gtk`, in Rust |
| [ios](ios) | The app for iPhone and iPad |

## The GNOME app

Three panes, as mail apps have them: the places (INSPIRE, and the queries you saved), the papers a query finds, and the paper chosen.

- **Search** in INSPIRE's [search syntax](https://help.inspirehep.net/knowledge-base/inspire-paper-search/)
  (`a J.M.Maldacena.1`, `t black hole and topcite 100+`), or by an arXiv number, DOI, texkey, or
  link. Enter searches; scrolling to the end loads the next 25.
- **Sort** by date, citations, or relevance.
- **A paper** shows its abstract, authors and their affiliations, journals, arXiv number, DOIs,
  keywords, and counts. Its citations, references, and each author open as searches.
- **PDF** shows its PDF from arXiv over the window, in GNOME's previewer; on the list, the space bar
  does it, and the previewer's arrow keys go through the list.
- **Copy Key** copies INSPIRE's texkey; **Copy BibTeX**, INSPIRE's BibTeX. A right click on a
  paper of the list does the same.
- **The star** saves the query shown as a place, or removes it.

| Key | Action |
|---|---|
| Ctrl+F, Ctrl+L | Search |
| Ctrl+D | Save the query, or remove it |
| Ctrl+Shift+C | Copy the paper's key |
| Ctrl+Q | Quit |

The saved queries and the sort are settings (GSettings, `net.xiupos.Heplio`).

## The command

```shell
heplio search a J.M.Maldacena.1 --sort cited          # the papers, with the start of their abstracts
heplio show 1207.7214                                 # one paper, in detail
heplio search 'a E.Witten.1 and de > today - 7' --bibtex > week.bib   # this week's, as BibTeX
heplio refs 1207.7214 --limit 200 --bibtex > refs.bib                 # a paper's references
heplio cites Maldacena:1997re --sort cited --keys     # keys, one a line
heplio saved                                          # the queries saved in the app
heplio saved 1 --bibtex
heplio search 'topcite 1000+' --count
```

Lists give 25 papers unless `--limit` says otherwise. Exit status: 0, 1 when nothing was found,
2 when it could not run.

## Building

Rust 1.88 or later. The app needs GTK 4.12 and libadwaita 1.8; both need GLib.

```shell
cargo build --release                  # both
cargo build --release -p heplio        # the command only, without GTK
meson setup gtk/build gtk && meson compile -C gtk/build   # with the desktop entry, icon, and settings schema
sudo meson install -C gtk/build --no-rebuild
```

`just test` checks the crates and the iOS app against the examples; `just --list` shows the rest.

## License

[MIT](LICENSE)
