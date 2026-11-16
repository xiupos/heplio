# Implementation Notes

Heplio: a search of INSPIRE-HEP, as a command (`heplio`) and a GNOME app (`heplio-gtk`). It keeps
no papers: the user copies a paper's key and adds it with refdir (`~/Projects/refdir`), whose
command and app these follow in their layout, their code, and these notes; or pipes the command's
output on to it, `heplio search Q --bibtex | refdir add -`. What the code does not say by itself:
the reasons behind decisions, pitfalls, and how to test the app.

**Keep it small** (`wc -l src/*.rs src/bin/*.rs src/bin/*/*.rs tests/*.rs`), never squeezing code to get
there. No library, tags, notes, files, or PDFs: those are refdir's. A change of behaviour goes into
`SPEC.md` first, with examples in `tests/cases.json`.

The name is Heplio; `heplio` is the crate and the command, `heplio-gtk` the app.

**Other programs.** [heplio-ios](https://github.com/xiupos/heplio-ios) (`~/Projects/heplio-ios`),
the iOS app, implements `SPEC.md` again in Swift from this code, with a copy of
`tests/cases.json`: a rule changed here is changed there, and the copy replaced.

## Layout

One package: a library without GTK, and two binaries behind features (`cli`: clap; `gui`: gtk4,
libadwaita, relm4), both on by default. Both turn on `settings` (`gio`, without GTK), for the
saved queries. `cargo build --no-default-features --features cli` builds the command without GTK.

| Path | Contents |
|---|---|
| `src/lib.rs` | Queries and the links typed, INSPIRE's requests, records, a list's BibTeX, plain text, saving a query |
| `src/settings.rs` | GSettings: opening them, the saved queries |
| `src/bin/heplio.rs` | The command |
| `src/bin/heplio-gtk/main.rs` | The window: places, the list and its pages, the sort, saved queries, the rows' actions |
| `src/bin/heplio-gtk/paper.rs` | `PaperPane`: one paper |
| `src/bin/heplio-gtk/preview.rs` | Previews by GNOME's previewer, Sushi: refdir-gtk's, as it is |
| `tests/cases.json`, `tests/cases.rs` | `SPEC.md`'s rules as examples, shared with heplio-ios, a section each |
| `data/`, `build.rs`, `meson.build` | Icons, desktop entry, metainfo, the settings schema |

Crates are renamed: `gtk` is gtk4 and `adw` is libadwaita. Check with `cargo test`,
`cargo clippy --all-targets`, and `cargo fmt`.

## Core

- **INSPIRE's JSON**, not its BibTeX, as the record: the list needs abstracts and counts. Lists
  ask for `first_author` and `author_count`, never `authors`, which for a collaboration is
  megabytes. The pane asks again for the one paper, with everything it shows, as `q=recid:N`,
  since `/api/literature/N` ignores `fields`. BibTeX is asked for only to copy it, and copied as
  INSPIRE writes it: refdir is what rewrites BibTeX.
- **The key** is the first of `texkeys`: the one INSPIRE's BibTeX has, which `refdir add` keeps.
- **serde** reads a hit into structs with defaults, one hit at a time, so that a hit INSPIRE
  gives oddly is left out alone. `publication_info`'s values come as strings or numbers (`Text`).
- **The sort is sent always**, `bestmatch` too, which is INSPIRE's default for a query: INSPIRE
  takes an unknown `sort` silently, so a missing one would hide a mistake.
- **Fetching** is blocking (`ureq`, one agent, 30 s), in relm4's `spawn_oneshot_command`. Nothing is
  cached. Errors are short sentences; the details go to stderr.
- **Plain text** is techxt's (`heplio::plain`), pinned, as it is in alpha: check the titles after
  updating it. INSPIRE's text is not quite TeX: HTML is undone first, and a bare `%` (`95% CL`
  would lose the rest), `&`, `#`, and an odd `$` are escaped. `\bar{t}` is `t` with U+0305.
- **Saved queries** are GSettings (`queries`, `a(ss)`), not a file: there is no folder to keep them
  in, and none is wanted for this alone. The command reads them through the same
  `settings::open`, which gives None rather than a crash where no schema is.

## Command

- **Searching, not keeping**: `search`, `show`, `refs`, `cites`, `saved`. What a library does
  (adding, PDFs, an `.aux`'s keys) is refdir's, and what it prints is what refdir takes: `--keys`
  for `xargs refdir add`, `--bibtex` for `refdir add -`, which refuses a paper it has.
- **`--bibtex` asks for the list's BibTeX** (`format=bibtex`), a page of 25 at a time, not each
  paper's: one request a page. It has no total, so its pages end at a short page, the limit, or
  INSPIRE's 10,000th result (`has_more(u64::MAX, page)`). `bibtex_entries` splits a page at the
  lines that start with `@`, so that `--limit` cuts between entries.
- **Pauses** of 350 ms before each request but the first, as refdir's command does: INSPIRE
  allows about 15 per 5 seconds. `refs` and `cites` ask first for the paper's recid alone
  (`lookup`, `fields=control_number`): a collaboration's `authors` are megabytes.
- **One paper** for `show`, `refs`, and `cites`: two are asked for, to tell one from many.
- **Output.** Bold and dim only on a terminal, without `NO_COLOR`; lines wrapped to `$COLUMNS`,
  else 80, at most 100. Counts and messages go to stderr, so that a pipe gets only papers.
- **Exit status** as refdir's: 0; 1 when nothing was found (no results, no one paper, no such
  saved query); 2 when it could not run (INSPIRE, the settings).

## App

- **Components** are relm4's, as refdir-gtk writes them: `#[relm4::component]` with `view!` and
  `#[watch]`, a factory for the places and for the pane's rows (`InfoRow`), `TypedListView` for
  the list, relm4's actions and `menu!`.
- **Three panes**: two `AdwNavigationSplitView`s, one inside the other's content. Under 860sp
  the inner one collapses, under 560sp both.
- **One list.** Citations, references, an author's papers, and saved queries are queries shown
  in the one list, with `q` in the field, not pages pushed over it.
- **The sort is the setting** `sort`, the setting's own action (`win.sort`) in the sort menu.
  Showing a query sets it to the query's sort (`App::start`), and its change then finds the query
  already in that sort, and searches nothing more; a change by the menu searches again.
- **Searches are numbered** (`App::search`): a page answering one that another has replaced is
  dropped, and so is a page of a list the user left.
- **Pages.** The next is asked for at the bottom edge of the list (`edge-reached`), once at a
  time (`more`, which also shows the spinner over the list's end).
- **The places**: INSPIRE, then the saved queries under a heading (`set_header_func`, by the
  row's widget name; `invalidate_headers` after a rebuild). The row of the query shown is
  selected, a saved one's or else INSPIRE's. Choosing INSPIRE keeps the search shown, unless that
  is a saved query, which it leaves for an empty field.
- **Menus on rows.** A right click, or a long press, opens a row's menu (`context_menu`): a
  paper's Preview PDF, Copy Key, Copy BibTeX, Open on INSPIRE, Open on arXiv, in
  refdir's order, by its recid; a saved query's
  Remove, by its index. Their actions are the window's, with a target, so that one menu model
  serves every row. The pane's buttons send the same `RowAction` to the window, with its record.
- **The paper pane** shows the list's record at once, and the whole one when it is in, with a
  spinner in its header meanwhile. The title is the pane's heading (`show_title: false`), not the
  header's, where it would be cut short.
- **Pango markup.** Labels are plain text by default, but `adw::ActionRow` titles are markup:
  rows with text from INSPIRE set `use_markup: false`. A status page's description is markup:
  an error goes through `markup_escape_text`.
- **Settings** are GSettings (`net.xiupos.Heplio`: `sort`, `queries`, the window's size). Meson
  installs the schema; `build.rs` compiles it into the build. `settings()` takes the built one
  first: an installed schema may be older, without a key the program reads, which GLib makes a
  crash.
- **Previews** are Sushi's (`org.gnome.NautilusPreviewer2`), by `preview.rs`, refdir-gtk's: a
  PDF is downloaded from arXiv into `$XDG_CACHE_HOME/heplio`, emptied at startup, and then shown;
  one there already is shown at once, toggled by the space bar. Sushi takes a file, not a link,
  hence the download; without Sushi, the browser opens the link instead. `wanted` is the paper
  whose download is to be shown: an older download, done after a newer was asked for, is kept
  but not shown. The space bar finds the row with the focus by its widget's name, the recid, as
  refdir-gtk's list does; Sushi's arrow keys (`Msg::Step`) put the paper before or after in the
  pane, the list's focus following (`grab_focus`, then `scroll_to` with `FOCUS`). A pane
  replaced while it has the focus gives it up first (`put`): left to the new pane, the focus
  would go to its abstract, a selectable label, and select it all. The title is not selectable,
  for the same reason.
- **Toasts** have high priority, so that a new one replaces the one shown.

## Testing the app

Run it on a virtual X server, so that it never touches the real screen. Needs
`xorg-server-xvfb`, `xdotool`, ImageMagick, and the network.

```bash
Xvfb :99 -screen 0 1400x900x24 -nolisten tcp &
mkdir -p /tmp/hv/config
dbus-run-session -- env GSETTINGS_BACKEND=keyfile GTK_A11Y=none DISPLAY=:99 WAYLAND_DISPLAY= GDK_BACKEND=x11 GSK_RENDERER=cairo GDK_DEBUG=no-portals XDG_CONFIG_HOME=/tmp/hv/config ./target/debug/heplio-gtk
```

Drive it with `xdotool`, and look with `DISPLAY=:99 import -window root /tmp/hv/shot.png`.

- The app takes a few seconds to show its window: wait for it before typing. The field has the
  focus at startup: `xdotool type 'a E.Witten.1'; xdotool key Return`.
- `GSETTINGS_BACKEND=keyfile` keeps the settings, the saved queries too, in
  `$XDG_CONFIG_HOME/glib-2.0/settings/keyfile`, apart from the user's.
- `xdotool search --onlyvisible --name .` finds the window for `xdotool windowsize`, which
  shows the narrow layouts.
- `xclip -o -selection clipboard -display :99` shows what Copy Key and Copy BibTeX copied.
- `xdotool click 5`, repeated over the list, scrolls it to its end and loads the next page.
- `HTTPS_PROXY=http://127.0.0.1:9` in the app's environment makes every request fail.
- Keys: `xdotool key` without `--window`, to the window with the focus; with `--window`, the
  events are synthetic, which GTK ignores.
- Sushi, which D-Bus starts, gets the environment of `dbus-run-session`, not the app's: give the
  variables before it, `env XDG_CACHE_HOME=/tmp/hv/cache GTK_A11Y=none NO_AT_BRIDGE=1 DISPLAY=:99
  … dbus-run-session -- ./target/debug/heplio-gtk`, or it fails to start. Without a window
  manager its window is small, at the top left; `xdotool windowfocus` on it (`xdotool search
  --name '\.pdf'`) before its arrow keys.
- The command needs no display: pipe it into a library of its own,
  `heplio search Q --bibtex | refdir --library /tmp/hv/lib add -`, and give it the app's test
  settings, for `saved`, with `GSETTINGS_BACKEND=keyfile XDG_CONFIG_HOME=/tmp/hv/config`.
- Another `heplio-gtk` may be the user's own: stop only those whose environment has `DISPLAY=:99`.

## Not verified

- The 429 message
- The 10,000-result limit at the end of a long list, in the app and the command
- Opening links in the browser, and the PDF there without Sushi
