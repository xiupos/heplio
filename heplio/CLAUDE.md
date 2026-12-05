# The crate `heplio`

The library and the command. Cargo runs from the top. The command is behind the feature `cli` (clap), which turns on `settings` (`gio`, no GTK) for saved queries; the app uses `settings` alone. `tests/cases.rs` runs `../spec/cases.json`. `data/` has the settings schema, compiled into the build by `build.rs`. To try `saved` with the app's test settings, see `../gtk/CLAUDE.md`.

## Reasons

- **INSPIRE's JSON is the record**, not its BibTeX: lists need abstracts and counts. BibTeX is fetched only to copy, as INSPIRE writes it.
- serde reads one hit at a time into structs with defaults, so an odd hit is left out alone. `publication_info` values may be strings or numbers (`Text`).
- **The sort is always sent**, `bestmatch` too: INSPIRE ignores an unknown `sort` silently, so a missing one would hide a mistake.
- Fetching is blocking (`ureq`, one agent, 30 s), in relm4's `spawn_oneshot_command`. Errors are short; details go to stderr.
- **Plain text** is techxt's (`heplio::plain`), pinned, as it is alpha: check titles after updating it. HTML is undone first; a bare `%` (`95% CL` would lose the rest), `&`, `#`, and an odd `$` are escaped. `\bar{t}` is `t` with U+0305.
- **Saved queries** are GSettings (`queries`, `a(ss)`): there is no folder to keep a file in. `settings::open` gives None, not a crash, where there is no schema.

## Command

- `--bibtex` asks for a list's BibTeX a page at a time, not each paper's. It has no total, so pages end at a short page, the limit, or the 10,000th result (`has_more(u64::MAX, page)`). `bibtex_entries` splits at lines starting with `@`, so `--limit` cuts between entries.
- 350 ms before each request but the first: INSPIRE allows about 15 per 5 s. `refs` and `cites` first look up the recid alone (`fields=control_number`).
- Bold and dim only on a terminal, without `NO_COLOR`; wrapped to `$COLUMNS`, else 80, at most 100. Counts and messages go to stderr, so a pipe gets only papers.

Not verified: the 429 message; the 10,000-result limit in a long list.
