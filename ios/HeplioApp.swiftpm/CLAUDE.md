# Heplio for iOS and iPadOS

The iOS app's notes: what the code does not say, and what only the iPad can check. It does what
`../../spec/SPEC.md` says, in the platform's way; where the spec says nothing, the library's
`../../heplio/src/lib.rs` is the rule, and `../../heplio/CLAUDE.md` has the reasons that do not depend
on the platform. Commands here run from this folder.

**Keep it small enough to read.** Four source files, no subfolders. No library: no tags, notes,
or markup kept. Nothing is cached but a launch's PDFs.

## Environment

- Swift Playgrounds on an iPad; there is no Mac and no Xcode. The project is written on Linux,
  and Syncthing shares `ios/` with the iPad, so this folder is there as it
  is, as `HeplioApp.swiftpm`: nothing in the app may need a file outside it.
- `Package.swift` is as Playgrounds writes it: change it only as its app settings would, except
  for `additionalInfoPlistContentFilePath: "Info.plist"`. One target, `AppModule`, with
  `path: "."`, so every `.swift` file in the project is compiled. No packages, no extensions.
- `Info.plist` holds `ITSAppUsesNonExemptEncryption` = `false`: the app uses only the system's
  HTTPS, which is exempt. Playgrounds may drop the line of `Package.swift` that merges it: check
  it before uploading a build.
- Fixed: the name Heplio, bundle ID `net.xiupos.heplio` and the team ID (the App Store's record,
  from the first heplio-ios, whose builds went to 6), the AppIcon (the GNOME app's icon, full-bleed
  on its dark ground; for a dark home screen, on none, its tracks a step lighter; for a tinted
  one, in greys on none), made from its SVG with `rsvg-convert` and ImageMagick, the orange
  accent colour, iOS 26, Swift 5 language mode. UI text is in English.
- `../.stignore` keeps the build files of Playgrounds on the iPad.
- A sync may leave copies of files, such as Syncthing's `*.sync-conflict-*`. In `Sources/` they
  cause "invalid redeclaration" errors: delete them first.

## Layout

| File | Contents |
|---|---|
| `Sources/Core.swift` | Foundation only, and everything in the spec: queries and links, requests, records, short names, counts, plain text, saved queries. Has the tests |
| `Sources/Fetch.swift` | The network: INSPIRE and arXiv |
| `Sources/App.swift` | `@main`, `Store` (the saved queries, the sort, the list and its pages, copying, PDFs), the places, the list |
| `Sources/Paper.swift` | `PaperPage`: one paper |

## Testing

`Core.swift` builds on Linux (Swift 6.4 here). Its tests, at the end of the file under
`#if os(Linux)`, run every section of `../../spec/cases.json` as the crate's `tests/cases.rs` does.

```sh
swiftc -parse-as-library Sources/Core.swift -o /tmp/heplio-ios-test && /tmp/heplio-ios-test
swiftc -parse-as-library -typecheck Sources/Core.swift Sources/Fetch.swift
swiftc -frontend -parse Sources/App.swift Sources/Paper.swift   # syntax only
```

Everything that imports SwiftUI needs the iPad.

## Core

- **INSPIRE's JSON** is read with `JSONSerialization`, not `Codable`: a field may be a string or a
  number (`publication_info`'s), and a hit INSPIRE gives oddly is left out alone (`Record(hit:)`
  is failable). Lists ask for `first_author` and `author_count`, not `authors`: a collaboration's
  are megabytes. The page asks again for its one paper, with everything it shows.
- **Plain text** is a converter of its own (`TeX`), with INSPIRE's HTML undone first
  (`untagged`, `entities`): `<sup>` and `<sub>` become scripts. It reads `%`, `&`, and `#` as
  text already, and an odd `$` as a dollar. `\bar` is an overline (U+0305), as the crate's
  techxt makes it.
- **The sort is sent always**, as the crate sends it: INSPIRE takes an unknown one silently.

## UI

- **Three columns**: a `NavigationSplitView` of the places (INSPIRE, the saved queries), the
  list, and the paper. An iPhone shows one at a time, with no code of ours.
- **One list.** A paper's citations, references, and authors are queries shown in the list, with
  the query in the search field (`Store.open`), and the list's column shown where only one fits;
  the paper's page stays (`Store.paper`) until another is chosen.
- **The place follows the query shown** (`Store.follow`, from `show` and `saved`'s `didSet`): a
  saved one's, else INSPIRE, set only when it changes. Only what the user chooses acts
  (`Store.choose`, the sidebar's selection binding's setter): a saved query is shown; INSPIRE
  leaves the search shown, unless that is a saved query, which it leaves for an empty one.
  `place` itself has no `didSet`: SwiftUI may write a selection back, and a search started by
  each write would drop the one before, the list loading for ever.
- **The sort** is the query shown's: showing a query sets it, and choosing another searches the
  query again. It is kept in `UserDefaults`, as the order of the next search.
- **Searches are numbered** (`Store.searchNumber`): a page answering a search that another has replaced
  is dropped. The next page is asked for when the last row appears, once at a time; one that
  fails says why, and the list keeps what it has. A paper INSPIRE gives again on a later page is
  not listed twice: the list's rows are identified by recid.
- **Rows are made once** (`Paper`), when a page is in: their TeX made plain, the abstract's
  first 400 characters only, enough for two lines. 25 take milliseconds, on the main actor.
- **A search that does not answer** fails after 30 seconds, with Try Again; the request and its
  error go to the console. An iPad whose network was stuck answered nothing until it was
  restarted, while INSPIRE answered other machines at once: look there before at the code.
- **Saved queries** are `UserDefaults`' (`queries`, `[[q, sort]]`): there is no folder, and none
  is wanted for this alone. At first, the week's hep-th (`firstSaved`). The star saves or removes
  the query shown; a saved query's long press or a swipe to the left removes it.
- **Menus** in the spec's order. A row's long press: Read, Share Link; Copy Key, Copy
  BibTeX; Open on INSPIRE, Open on arXiv; over it, with an arXiv number, the PDF's first page
  (`FirstPage`), downloaded when the menu shows it and kept, so that Read is then at once. A swipe
  to the left copies the key (only to the left: to the right goes back). The list's toolbar: the
  star, the sort, Export, the BibTeX of the pages loaded, asked for of INSPIRE when shared
  (`ListBib`, a `FileRepresentation`, whose closure is async). The paper's More: Get Again from
  INSPIRE, Share PDF (if downloaded), Share Link, Open on arXiv. A saved query's long press: Copy
  Query, Open on INSPIRE, Remove. Copy Key and Copy BibTeX are also buttons on the paper's page,
  which say "Copied". BibTeX is INSPIRE's, asked for when copied.
- **A request that fails at once is sent again, once** (`Fetch.get`, `dropped`): the first
  request after a while failed, and the same at once after did not, as iOS keeps a connection that
  the network has dropped meanwhile. A request whose view went (`.task`, cancelled) is a
  `CancellationError`, not "cannot be reached": the paper's page shows nothing for it, and asks
  again when it shows again.
- **The paper's rows are data**: its lists, details, and authors are each one `ForEach` of
  `Row`s, one kind of row, not `if`s and several `ForEach`es in a section, which iOS 26 drew with
  rows missing and an empty one left (2611.16908: three of five authors, then a blank row). The
  page is also made again when its whole record is in (`.id(full == nil)`), not changed. The
  authors are shown only then, as the list's record has the first author alone.
- **PDFs** are downloaded from arXiv into a launch's temporary folder (`Store.pdfs`, emptied at
  launch). The one read is downloaded first, then shown with Quick Look (`PDFReader`, a
  `QLPreviewController` presented from UIKit), which has the list's PDFs
  (`readingItems`), so that a swipe goes on to the one before or after. Those are downloaded as
  they are shown: `quickLookPreview` takes files only, hence UIKit. Quick Look tells no swipe,
  so the item shown is looked at twice a second (`tick`): it and its neighbours are downloaded,
  and one shown before its PDF was in (`Waiting`, its title "Downloading…") is shown again once
  it is in, or says why not. Swiping on through items still "Downloading…" may stop there until
  they are in; the user would rather wait. Tried and dropped: a text file standing in (the same),
  and items of the PDFs downloaded alone, more joining by `reloadData`. A download is shown first only if it is still the paper asked for
  last (`downloading`).

## Not verified

What only the iPad can check:

- That it builds, and every view: the search field and its submit, the sort menu, the star,
  paging at the end of the list, the paper's page, opening citations and authors on an iPhone
  (back to the list, the page popped), copying, Quick Look
- That Playgrounds builds the dark and tinted icons (`appearances` in the AppIcon's
  `Contents.json`): if not, the light one shows in every mode
