# Heplio

What every Heplio program does: the GNOME app, the command `heplio`, and [the iOS app](../ios/HeplioApp.swiftpm). Heplio searches [INSPIRE-HEP](https://inspirehep.net) and keeps only the queries the user saves.

**(cases)**: tested by [`cases.json`](cases.json), a section each. Anything not said here is the program's.

## Places

Three panes, one at a time when narrow:

1. **Places**: INSPIRE, then the saved queries, each shown by its `q`.
2. **The list**: a search field, the sort, the number of results, and the papers, a page at a time. A star saves or removes the query shown.
3. **The paper** chosen.

## Queries (cases: `query`, `toggle`)

A query is `q` and a sort: `mostrecent` (the first default), `mostcited`, or `bestmatch`. The list always shows one query, with its `q` in the field.

- **Typed.** Enter searches the trimmed field in the chosen sort; empty shows nothing. Links become queries, dropping the query, fragment, and a final `/`: `inspirehep.net/literature/N` → `recid:N`; `arxiv.org/abs/ID`, `arxiv.org/pdf/ID` → `arxiv:ID` (no `.pdf`); `doi.org/DOI` → `doi:DOI`. Anything else as typed.
- **A paper's**, by `mostrecent`: citations `refersto:recid:N`; references `citedby:recid:N`; an author's papers `a BAI` (the `INSPIRE BAI` id), else `a "Full, Name"`; a collaboration's `cn "NAME"`.
- Choosing a sort searches again. Showing a query chooses its sort.
- **Saved queries**, in the user's order. At first one: `arxiv_eprints.categories:hep-th and de > today - 7`, `mostrecent`. Saving appends; the star of a saved query removes it and every copy. The same `q` in another sort is another query.

## INSPIRE (cases: `urls`, `paging`, `bibtex_entries`, `pdf_names`)

`https://inspirehep.net/api/literature`, parameters in this order:

- **A page of a list**: `q`, `sort`, `size=25`, `page` (from 1), `fields` = `control_number,titles.title,first_author.full_name,author_count,collaborations.value,earliest_date,abstracts.value,arxiv_eprints.value,texkeys,citation_count`. Never `authors`: megabytes for a collaboration.
- **A paper**: `q=recid:N`, `size=1`, `fields` = `control_number,titles.title,authors.full_name,authors.ids,authors.affiliations.value,collaborations.value,earliest_date,abstracts.value,arxiv_eprints,dois.value,texkeys,citation_count,citation_count_without_self_citations,publication_info,number_of_pages,references.record,document_type,keywords,report_numbers.value`. (`/api/literature/N` ignores `fields`.)
- **A paper's BibTeX**: `/api/literature/N?format=bibtex`, as INSPIRE writes it.
- **A page as BibTeX** (command): `q`, `sort`, `size=25`, `page`, `format=bibtex`. Each entry starts on a line starting with `@`.
- **A PDF**: `https://arxiv.org/pdf/ID`, within 5 minutes; not a PDF unless it starts with `%PDF-`. Kept for the session as the arXiv number with `/` as `-`, plus `.pdf`: `hep-th-9711200.pdf`. Errors name arXiv.
- **One paper for an identifier** (command): `q` as typed, `size=2`, `fields` as for a paper, or `control_number` alone for its lists. One hit is the paper; none or two is not.

Values are UTF-8, percent-encoded but `A–Z a–z 0–9 - . _ ~`. `+` is `%2B`: INSPIRE reads `+` as a space.

- **Load.** A list asks for its first page; the next when its end is reached. After page `p`, there is more if `p × 25 < min(hits.total, 10000)`.
- A paper shows the list's record at once, filled in when its own request answers.
- **Failing.** A failed first page shows why, with Try Again. A failed later page says why and keeps the list; reaching the end tries again. An answer to a replaced search is dropped. Nothing is cached.
- Errors: `INSPIRE cannot be reached`, `INSPIRE is limiting requests: wait a few seconds` (429), `INSPIRE answered with error N`.
- Links: a paper `https://inspirehep.net/literature/N`; arXiv `https://arxiv.org/abs/ID`; a DOI `https://doi.org/DOI`; a list `https://inspirehep.net/search?p=Q&sort=SORT`.

## Records (cases: `records`, `short_names`, `counts`)

A hit is `{"id": "N", "metadata": {…}}`; without `control_number` it is left out. Missing values are empty.

- **recid** `control_number`; **title** the first `titles[].title`, with TeX; **date** `earliest_date` as is (`1997`, `1997-11`, `1997-11-27`); **abstract** the first `abstracts[].value`; **arXiv** the first `arxiv_eprints[].value` and its `categories`; **DOIs** every `dois[].value`; **key** the first of `texkeys`; **citations** `citation_count` and `citation_count_without_self_citations`; **pages** `number_of_pages`; **type** `document_type`; **report numbers** `report_numbers[].value`; **keywords** `keywords[].value` with `schema` `INSPIRE`; **collaborations** `collaborations[].value`.
- **Authors**: `authors`, or in a list `first_author`; `author_count`, else how many. Each with its `INSPIRE BAI` id and `affiliations[].value`.
- **References**: the `references` entries with a `record`.
- **Journals**: `publication_info` entries with a `journal_title`, `material` `publication` or missing first: `journal_title`, `journal_volume`, `(year)`, `artid` else `page_start`, those present, then ` (material)` for another material. `Adv.Theor.Math.Phys. 2 (1998) 231`, `Int.J.Theor.Phys. 38 (1999) 1113 (reprint)`. Values may be strings or numbers.
- **Short names**: `Maldacena, Juan Martin` → `J.M. Maldacena`, `He, Zhi-Guo` → `Z.-G. He`. Without a comma, as is.
- **Byline**: the first collaboration, plus ` Collaboration` unless it ends so; else the first author's short name, plus ` et al.` if more.
- **Counts** have `,` every three digits: `22,814`.

## Plain text (cases: `plain`)

Titles and abstracts are TeX, sometimes with HTML, shown as plain Unicode (`$H\to\gamma\gamma$` → `H→γγ`): no `$`, `\`, braces, or tags; single spaces. `<sup>` is a superscript, `<sub>` and `<inf>` subscripts, other tags dropped, entities decoded. A bare `%`, `&`, `#` is text; an odd `$` is a dollar; a `<` starting no tag is text.

## The list

A row: title (at most three lines), byline, date, citations (`1 citation`, `N citations`), then the abstract (at most two lines). Its menu: Preview PDF (with an arXiv number); Copy Key (with a key), Copy BibTeX; Open on INSPIRE, Open on arXiv (with an arXiv number).

**Previews.** The PDF, once downloaded, is shown over the window by the platform's previewer: from the menu, the pane's PDF button, or `Space` on the focused row, which also puts the paper in the pane without leaving the list, and hides the preview again. The previewer's arrow keys, if any, show the paper before or after in the list, and its PDF. A download replaced by a later preview is not shown. Without a previewer, the PDF opens in the browser. Downloads are deleted when the app starts again.

## The paper

- Title, authors' short names (ten, then `and N more`, after a collaboration's byline), date, first journal, arXiv number.
- **Copy Key** (the main button, with a key); Copy BibTeX; PDF, with an arXiv number; INSPIRE.
- Citations (`N · M without self-citations`) and References, each opening its list.
- The abstract.
- Details, those present: Key, Date, each Journal, arXiv (`ID [categories]`, opening it), each DOI (opening it), Report Numbers, Pages, Type, Keywords.
- Authors: each collaboration, opening its papers; the first ten with affiliations, each opening their papers; then `N more on INSPIRE`.

## The command

`heplio` does the same in a terminal; for other programs it gives keys, one a line, or BibTeX.

| Command | What |
|---|---|
| `heplio search QUERY…` | a query's papers (words joined by spaces, then as typed) |
| `heplio show ID` | one paper, in detail |
| `heplio refs ID`, `heplio cites ID` | its references, its citations |
| `heplio saved [N]` | the saved queries from 1; the `N`th's papers, in its sort |

- **Lists** take `--sort recent|cited|best` (`mostrecent`, the default, `mostcited`, `bestmatch`; not `saved`) and `--limit N` (25; 1 to 10,000), and print one of: the papers (number, title, byline, date, citations, key, start of the abstract; `M of N results` on stderr); `--keys` (keys one a line, those without one counted on stderr); `--bibtex` (INSPIRE's entries, blank lines between); `--count`.
- **`show`** prints what the pane shows, with every author and affiliation; `--keys`, `--bibtex`.
- Pages come one after another, 350 ms apart, until the limit, a short page, or the 10,000th result.
- Exit status: 0; 1 when nothing was found (no results, not one paper, no `N`th saved query, no key); 2 when it could not run. Messages go to stderr.
