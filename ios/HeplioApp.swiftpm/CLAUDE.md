# iOS app

SwiftUI, Swift Playgrounds on an iPad; no Mac, no Xcode. It does what `../../spec/SPEC.md` says in the platform's way, with `../../heplio/src/lib.rs` as the rule where the spec says nothing. Reasons that do not depend on the platform: `../../heplio/CLAUDE.md`. Commands run from this folder.

- Four files in `Sources/`, no subfolders. `Core.swift` is the spec, Foundation only, with the tests; `Fetch.swift` the network. Nothing kept but saved queries, nothing cached but a launch's PDFs.
- Test on Linux; `xtool dev build` in `..` builds the whole app (needs xtool's iOS SDK, `xtool sdk install`); `just ios-xcode` builds this project as Playgrounds does, on macOS and in CI; the rest needs the iPad:

  ```sh
  swiftc -parse-as-library Sources/Core.swift -o /tmp/heplio-ios-test && /tmp/heplio-ios-test
  swiftc -parse-as-library -typecheck Sources/Core.swift Sources/Fetch.swift
  swiftc -frontend -parse Sources/App.swift Sources/Paper.swift   # syntax only
  ```
- iOS 26, Swift 5 mode, English UI. Fixed: the name, bundle ID `net.xiupos.heplio` and team ID (the App Store's record from the first heplio-ios, whose builds went to 6), orange accent. The AppIcon is the GNOME icon, made with `rsvg-convert` and ImageMagick: full-bleed on dark; on none, tracks a step lighter, for dark; greys on none for tinted.

## Environment

- Syncthing shares `ios/` with the iPad; `../.stignore` keeps Playgrounds' build files there. Nothing may need a file outside this folder.
- `Package.swift` is Playgrounds': change it only as its settings would, except `additionalInfoPlistContentFilePath: "Info.plist"`. One target, `path: "."`. No packages, no extensions.
- `../Package.swift` and `../xtool.yml` are xtool's, kept off the iPad by `../.stignore`. Keep their platform, language mode, features, and bundle ID in step with Playgrounds'.
- `Info.plist`: `ITSAppUsesNonExemptEncryption` = `false` (only system HTTPS). Playgrounds may drop the line that merges it: check before uploading.
- `*.sync-conflict-*` files in `Sources/` cause "invalid redeclaration": delete them.

## Core

- INSPIRE's JSON is read with `JSONSerialization`, not `Codable`: values may be strings or numbers, and `Record(hit:)` is failable so an odd hit is left out alone.
- Plain text is our own `TeX`, after `untagged` and `entities`.

## UI

- **The place follows the query** (`Store.follow`), set only when it changes; only the user's choice acts (`Store.choose`, the selection binding's setter). `place` has no `didSet`: SwiftUI may write a selection back, and each write would restart the search, loading for ever.
- A paper's citations, references, and authors open in the list (`Store.open`); the paper's page stays until another is chosen.
- The sort is kept in `UserDefaults`; saved queries too (`queries`, `[[q, sort]]`, at first `firstSaved`).
- Searches are numbered (`Store.searchNumber`). Rows are identified by recid, so a paper repeated on a later page is listed once. Rows are made once per page (`Paper`), the abstract cut to 400 characters.
- A stuck search fails after 30 s with Try Again. An iPad whose network was stuck answered nothing until restarted: check that before the code.
- **A request that fails at once is sent once more** (`Fetch.get`): iOS keeps connections the network has dropped. A cancelled `.task` is a `CancellationError`, not "cannot be reached": show nothing, ask again on reappearing.
- **The paper's rows are in `AnyView`** (`opening`, `detail`): on iOS 26, rows returned as `some View` from a function, among `if`s and several `ForEach`es, went missing; written in place or in `AnyView`, they did not. Rows in `Section`s made by a `ForEach` go missing too (Refdir's case). Authors show only once the full record is in.
- **PDFs** go into a launch's temporary folder. Quick Look (`QLPreviewController` from UIKit, since `quickLookPreview` takes files only) gets the list's PDFs. It reports no swipe, so `tick` checks the item twice a second, downloads it and its neighbours, and shows again one that was `Waiting`. Swiping through items still downloading may stop there; the user would rather wait. Dropped: a text file standing in, and joining items by `reloadData`. A download is shown only if still the last asked for (`downloading`).
- Row menus show the PDF's first page (`FirstPage`), downloaded when shown and kept. A swipe left copies the key; nothing on the right, where a swipe goes back. Export's BibTeX is fetched when shared (`ListBib`, an async `FileRepresentation`).

## Not verified

Only on the iPad: that it builds; every view; opening citations and authors on an iPhone; copying; Quick Look; the dark and tinted icons (`appearances` in `Contents.json`).
