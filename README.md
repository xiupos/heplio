# heplio-gtk

Search [INSPIRE-HEP](https://inspirehep.net) for papers: a GNOME app, and a command.

Heplio shows what INSPIRE finds, in three panes as mail apps have them: the places (INSPIRE, and
the queries you saved), the papers a query finds, with the start of their abstracts, and the
paper chosen, in detail. It keeps no papers: copy a paper's key, and add it to your library with
[refdir](https://github.com/xiupos/refdir) (`refdir add Maldacena:1997re`). Its behaviour is
[SPEC.md](SPEC.md), with its rules as examples in [tests/cases.json](tests/cases.json), which
[heplio-ios](https://github.com/xiupos/heplio-ios) shares.

Heplio is not affiliated with INSPIRE.

## Usage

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

`heplio` searches in a terminal, and hands what it finds to refdir:

```
heplio search a J.M.Maldacena.1 --sort cited          # the papers, with the start of their abstracts
heplio show 1207.7214                                 # one paper, in detail
heplio search 'a E.Witten.1 and de > today - 7' --bibtex | refdir add -   # this week's, into the library
heplio refs 1207.7214 --limit 200 --bibtex | refdir add -                 # a paper's references
heplio cites Maldacena:1997re --sort cited --keys     # keys, one a line: | xargs refdir add
heplio saved                                          # the queries saved in the app
heplio saved 1 --bibtex | refdir add -
heplio search 'topcite 1000+' --count
```

Lists give 25 papers unless `--limit` says otherwise. Exit status: 0, 1 when nothing was found,
2 when it could not run.

## Building

Rust 1.88 or later. The app needs GTK 4.12 and libadwaita 1.8; both need GLib.

```
cargo build --release                                       # both
cargo build --release --no-default-features --features cli  # the command only, without GTK
meson setup build && meson compile -C build    # with the desktop entry, icon, and settings schema
sudo meson install -C build --no-rebuild
```

## License

[MIT](LICENSE)
