# The crate `heplio`

The library and the command (`heplio`). What the code does not say: the reasons behind
decisions, and pitfalls. `../CLAUDE.md` has what the whole repository shares; Cargo's commands run
from the top. `../gtk/CLAUDE.md` says how to try the command with the app's test settings.

## Layout

A library without GTK, and the command behind the feature `cli` (clap), on by default. `cli`
turns on `settings` (`gio`, without GTK), for the saved queries; the app depends on the library
with `settings` alone (`default-features = false`).

| Path | Contents |
|---|---|
| `src/lib.rs` | Queries and the links typed, INSPIRE's requests, records, a list's BibTeX, plain text, saving a query |
| `src/settings.rs` | GSettings: opening them, the saved queries |
| `src/main.rs` | The command |
| `tests/cases.rs` | `../spec/cases.json`, the spec's rules as examples, a section each |
| `data/`, `build.rs` | The settings schema, which the command and the app read, compiled into the build |

## Core

- **INSPIRE's JSON**, not its BibTeX, as the record: the list needs abstracts and counts. Lists
  ask for `first_author` and `author_count`, never `authors`, which for a collaboration is
  megabytes. The pane asks again for the one paper, with everything it shows, as `q=recid:N`,
  since `/api/literature/N` ignores `fields`. BibTeX is asked for only to copy it, and copied as
  INSPIRE writes it.
- **The key** is the first of `texkeys`: the one INSPIRE's BibTeX has.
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

- **Searching, not keeping**: `search`, `show`, `refs`, `cites`, `saved`. For other programs it
  prints `--keys`, a key a line, or `--bibtex`, INSPIRE's BibTeX.
- **`--bibtex` asks for the list's BibTeX** (`format=bibtex`), a page of 25 at a time, not each
  paper's: one request a page. It has no total, so its pages end at a short page, the limit, or
  INSPIRE's 10,000th result (`has_more(u64::MAX, page)`). `bibtex_entries` splits a page at the
  lines that start with `@`, so that `--limit` cuts between entries.
- **Pauses** of 350 ms before each request but the first: INSPIRE allows about 15 per 5 seconds.
  `refs` and `cites` ask first for the paper's recid alone (`lookup`, `fields=control_number`): a
  collaboration's `authors` are megabytes.
- **One paper** for `show`, `refs`, and `cites`: two are asked for, to tell one from many.
- **Output.** Bold and dim only on a terminal, without `NO_COLOR`; lines wrapped to `$COLUMNS`,
  else 80, at most 100. Counts and messages go to stderr, so that a pipe gets only papers.
- **Exit status**: 0; 1 when nothing was found (no results, no one paper, no such saved query);
  2 when it could not run (INSPIRE, the settings).

## Not verified

- The 429 message
- The 10,000-result limit at the end of a long list, in the command
