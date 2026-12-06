# GNOME app

`heplio-gtk`, on the crate `heplio`. Shared: `../CLAUDE.md`; the library's reasons: `../heplio/CLAUDE.md`. Commands run from the top.

- `gtk` is gtk4 and `adw` libadwaita.
- Components are relm4's: `#[relm4::component]`, `view!`, `#[watch]`, factories for places and the pane's rows (`InfoRow`), `TypedListView` for the list, relm4's actions and `menu!`.
- Row menus' actions are the window's, with a target, so one menu model serves every row; the pane's buttons send the same `RowAction`.

## Reasons and pitfalls

- **One list.** Citations, references, authors, and saved queries are queries in the one list, not pages pushed over it.
- **Sort.** The setting `sort` is its own action (`win.sort`). Showing a query sets it (`App::start`), and that change then searches nothing more; a change from the menu searches again.
- Searches are numbered: a page for a replaced search, or a list the user left, is dropped. The next page is asked for on `edge-reached`, one at a time (`more`).
- Place headings use `set_header_func` by widget name; call `invalidate_headers` after a rebuild. Choosing INSPIRE keeps the search, unless it is a saved query.
- The pane shows the list's record at once, the full one when it is in. The title is the pane's heading (`show_title: false`), or the header would cut it.
- `adw::ActionRow` titles are markup: rows with INSPIRE text set `use_markup: false`. A status page's description is markup: escape errors (`markup_escape_text`).
- **Settings**: GSettings `net.xiupos.Heplio`, the library's schema. `settings::open` prefers the built one: an older installed one lacks keys, which crashes GLib.
- **Previews** are Sushi's (`org.gnome.NautilusPreviewer2`), which takes a file, hence the download into `$XDG_CACHE_HOME/heplio` (emptied at startup). `wanted` drops a download overtaken by a newer request. `Space` finds the focused row by its widget name, the recid. Sushi's arrows (`Msg::Step`) move the focus with `grab_focus`, then `scroll_to` with `FOCUS`.
- A pane replaced while focused gives up the focus first (`put`): the new pane's abstract, a selectable label, would take it and select all. The title is not selectable, for the same reason.
- Toasts have high priority, so a new one replaces the one shown.

## Testing the app

On Xvfb. Needs `xorg-server-xvfb`, `xdotool`, ImageMagick, the network.

```sh
Xvfb :99 -screen 0 1400x900x24 -nolisten tcp &
mkdir -p /tmp/hv/config
dbus-run-session -- env GSETTINGS_BACKEND=keyfile GTK_A11Y=none DISPLAY=:99 WAYLAND_DISPLAY= GDK_BACKEND=x11 GSK_RENDERER=cairo GDK_DEBUG=no-portals XDG_CONFIG_HOME=/tmp/hv/config ./target/debug/heplio-gtk
```

Look with `DISPLAY=:99 import -window root /tmp/hv/shot.png`.

- Wait a few seconds for the window. The field has the focus: `xdotool type 'a Edward.Witten.1'; xdotool key Return`.
- `xdotool key` without `--window`: GTK ignores synthetic events.
- `GSETTINGS_BACKEND=keyfile` keeps settings in `$XDG_CONFIG_HOME/glib-2.0/settings/keyfile`, apart from the user's. The command's `saved` reads them with the same two variables.
- `xdotool search --onlyvisible --name .` then `windowsize` shows narrow layouts.
- `xclip -o -selection clipboard -display :99` shows what was copied.
- `xdotool click 5` over the list loads the next page.
- `HTTPS_PROXY=http://127.0.0.1:9` makes every request fail.
- Sushi gets `dbus-run-session`'s environment: put `XDG_CACHE_HOME=/tmp/hv/cache GTK_A11Y=none NO_AT_BRIDGE=1 DISPLAY=:99 …` before it, or Sushi fails. `xdotool windowfocus` on its window (`search --name '\.pdf'`) before its arrow keys.
- Stop only the `heplio-gtk` whose environment has `DISPLAY=:99`.

Not verified: the 10,000-result limit in the app; opening links, and the PDF in the browser without Sushi.
