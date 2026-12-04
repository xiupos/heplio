# The GNOME app

`heplio-gtk`, on the crate `heplio` (`../heplio`). What the code does not say: the reasons behind
decisions, pitfalls, and how to test the app. `../CLAUDE.md` has what the whole repository shares,
`../heplio/CLAUDE.md` the reasons of the library and the command. Commands here run from the top
of the repository.

## Layout

| Path | Contents |
|---|---|
| `src/main.rs` | The window: places, the list and its pages, the sort, saved queries, the rows' actions |
| `src/paper.rs` | `PaperPane`: one paper |
| `src/preview.rs` | Previews by GNOME's previewer, Sushi |
| `data/`, `meson.build` | Icons, desktop entry, metainfo; Meson installs the library's settings schema too |

Crates are renamed: `gtk` is gtk4 and `adw` is libadwaita.

## App

- **Components** are relm4's: `#[relm4::component]` with `view!` and `#[watch]`, a factory for the
  places and for the pane's rows (`InfoRow`), `TypedListView` for the list, relm4's actions and
  `menu!`.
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
- **Menus on rows.** A right click, or a long press, opens a row's menu (`context_menu`): a paper's
  Preview PDF, Copy Key, Copy BibTeX, Open on INSPIRE, Open on arXiv, by its recid; a saved query's
  Remove, by its index. Their actions are the window's, with a target, so that one menu model serves
  every row. The pane's buttons send the same `RowAction` to the window, with its record.
- **The paper pane** shows the list's record at once, and the whole one when it is in, with a
  spinner in its header meanwhile. The title is the pane's heading (`show_title: false`), not the
  header's, where it would be cut short.
- **Pango markup.** Labels are plain text by default, but `adw::ActionRow` titles are markup:
  rows with text from INSPIRE set `use_markup: false`. A status page's description is markup:
  an error goes through `markup_escape_text`.
- **Settings** are GSettings (`net.xiupos.Heplio`: `sort`, `queries`, the window's size). The
  schema is the library's (`../heplio/data`): Meson installs it; the library's `build.rs`
  compiles it into the build. `settings::open` takes the built one first: an installed schema
  may be older, without a key the program reads, which GLib makes a crash.
- **Previews** are Sushi's (`org.gnome.NautilusPreviewer2`), by `preview.rs`: a PDF is downloaded
  from arXiv into `$XDG_CACHE_HOME/heplio`, emptied at startup, and then shown; one there already is
  shown at once, toggled by the space bar. Sushi takes a file, not a link, hence the download;
  without Sushi, the browser opens the link instead. `wanted` is the paper whose download is to be
  shown: an older download, done after a newer was asked for, is kept but not shown. The space bar
  finds the row with the focus by its widget's name, the recid. Sushi's arrow keys (`Msg::Step`) put
  the paper before or after in the pane, the list's focus following (`grab_focus`, then `scroll_to`
  with `FOCUS`). A pane replaced while it has the focus gives it up first (`put`): left to the new
  pane, the focus would go to its abstract, a selectable label, and select it all. The title is not
  selectable, for the same reason.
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
- The command needs no display. For `saved`, give it the app's test settings:
  `GSETTINGS_BACKEND=keyfile XDG_CONFIG_HOME=/tmp/hv/config`.
- Another `heplio-gtk` may be the user's own: stop only those whose environment has `DISPLAY=:99`.

## Not verified

- The 10,000-result limit at the end of a long list, in the app
- Opening links in the browser, and the PDF there without Sushi
