# Heplio

What every Heplio program does. They search [INSPIRE-HEP](https://inspirehep.net) and keep only the queries the user saves.

**(cases)** marks what [`cases.json`](cases.json) tests, a section each. Anything not said here is the program's.

## Places

Three panes, one at a time when narrow.

| | |
|---|---|
| **Places** | INSPIRE, then the saved queries, each shown by its `q` |
| **The list** | A search field, the sort, the number of results, the papers a page at a time, and a star that saves or removes the query shown |
| **The paper** | The one chosen |

## Queries (cases: `query`, `toggle`)

A query is `q` and a sort, `mostrecent` (the first default), `mostcited`, or `bestmatch`. The list always shows one query, with its `q` in the field.

Enter searches the trimmed field in the chosen sort, and empty shows nothing. Choosing a sort searches again. Showing a query chooses its sort.

A typed link becomes a query, without its URL query, fragment, and final `/`. Anything else stays as typed.

| Link | `q` |
|---|---|
| `inspirehep.net/literature/N` | `recid:N` |
| `arxiv.org/abs/ID`, `arxiv.org/pdf/ID` | `arxiv:ID`, without `.pdf` |
| `doi.org/DOI` | `doi:DOI` |

A paper opens these, by `mostrecent`.

| | `q` |
|---|---|
| Citations | `refersto:recid:N` |
| References | `citedby:recid:N` |
| An author's papers | `a BAI` (the `INSPIRE BAI` id), else `a "Full, Name"` |
| A collaboration's papers | `cn "NAME"` |

Saved queries

- are in the user's order, and saving appends
- are at first one, `arxiv_eprints.categories:hep-th and de > today - 7` by `mostrecent`
- are the same only with the same `q` and sort
- lose every copy of a query when its star removes it

## INSPIRE (cases: `urls`, `paging`, `bibtex_entries`, `pdf_names`)

Requests go to `https://inspirehep.net/api/literature`, with the parameters in this order.

| | Parameters |
|---|---|
| **A page of a list** | `q`, `sort`, `size=25`, `page` (from 1), `fields` (list) |
| **A paper** | `q=recid:N`, `size=1`, `fields` (paper) |
| **A page as BibTeX** (command) | `q`, `sort`, `size=25`, `page`, `format=bibtex` |
| **One paper for an identifier** (command) | `q` as typed, `size=2`, `fields` (paper), or `control_number` alone for its lists |

| `fields` | |
|---|---|
| list | `control_number,titles.title,first_author.full_name,author_count,collaborations.value,earliest_date,abstracts.value,arxiv_eprints.value,texkeys,citation_count`, never `authors` |
| paper | `control_number,titles.title,authors.full_name,authors.ids,authors.affiliations.value,collaborations.value,earliest_date,abstracts.value,arxiv_eprints,dois.value,texkeys,citation_count,citation_count_without_self_citations,publication_info,number_of_pages,references.record,document_type,keywords,report_numbers.value` |

- Values are UTF-8, percent-encoded but `A–Z a–z 0–9 - . _ ~`. `+` is `%2B`.
- A paper's BibTeX is `/api/literature/N?format=bibtex`, as INSPIRE writes it. In a page of it, each entry starts on a line starting with `@`.
- An identifier with one hit is that paper. None or two is not.

**PDFs**

- From `https://arxiv.org/pdf/ID`, within 5 minutes. Not a PDF unless it starts with `%PDF-`.
- Kept for the session as the arXiv number with `/` as `-`, plus `.pdf` (`hep-th-9711200.pdf`).
- Errors name arXiv.

**Loading**

- A list asks for its first page, and for the next when its end is reached. After page `p`, there is more if `p × 25 < min(hits.total, 10000)`.
- A paper shows the list's record at once, filled in when its own request answers.
- An answer to a replaced search is dropped. Nothing is cached.

| Failure | Shown |
|---|---|
| The first page | Why, with Try Again |
| A later page | Why, keeping the list. Reaching the end tries again |
| No connection | `INSPIRE cannot be reached` |
| 429 | `INSPIRE is limiting requests: wait a few seconds` |
| Another status | `INSPIRE answered with error N` |

| Link to | |
|---|---|
| A paper | `https://inspirehep.net/literature/N` |
| arXiv | `https://arxiv.org/abs/ID` |
| A DOI | `https://doi.org/DOI` |
| A list | `https://inspirehep.net/search?p=Q&sort=SORT` |

## Records (cases: `records`, `short_names`, `counts`)

A hit is `{"id": "N", "metadata": {…}}`, left out without `control_number`. Missing values are empty.

| | From `metadata` |
|---|---|
| **recid** | `control_number` |
| **Title** | The first `titles[].title`, with TeX |
| **Date** | `earliest_date` as is (`1997`, `1997-11`, `1997-11-27`) |
| **Abstract** | The first `abstracts[].value` |
| **arXiv** | The first `arxiv_eprints[].value` and its `categories` |
| **DOIs** | Every `dois[].value` |
| **Key** | The first of `texkeys` |
| **Citations** | `citation_count`, `citation_count_without_self_citations` |
| **Pages** | `number_of_pages` |
| **Type** | `document_type` |
| **Report numbers** | `report_numbers[].value` |
| **Keywords** | `keywords[].value` with `schema` `INSPIRE` |
| **Collaborations** | `collaborations[].value` |
| **Authors** | `authors`, or in a list `first_author`, each with its `INSPIRE BAI` id and `affiliations[].value` |
| **Number of authors** | `author_count`, else how many there are |
| **References** | The `references` entries with a `record` |
| **Journals** | The `publication_info` entries with a `journal_title`, those with `material` `publication` or none first |

| Written | |
|---|---|
| **Journal** | `journal_title`, `journal_volume`, `(year)`, `artid` else `page_start`, those present, then ` (material)` for another material. Values may be strings or numbers. `Int.J.Theor.Phys. 38 (1999) 1113 (reprint)` |
| **Short name** | `Maldacena, Juan Martin` → `J.M. Maldacena`, `He, Zhi-Guo` → `Z.-G. He`. Without a comma, as is |
| **Byline** | The first collaboration, plus ` Collaboration` unless it ends so. Else the first author's short name, plus ` et al.` if more |
| **Count** | `,` every three digits, `22,814` |

## Plain text (cases: `plain`)

Titles and abstracts are TeX, sometimes with HTML, shown as plain Unicode (`$H\to\gamma\gamma$` → `H→γγ`).

- No `$`, `\`, braces, or tags. Single spaces.
- `<sup>` is a superscript, `<sub>` and `<inf>` are subscripts, other tags are dropped, entities are decoded.
- A bare `%`, `&`, or `#` is text, an odd `$` is a dollar, and a `<` starting no tag is text.

## The list

| | |
|---|---|
| **Row** | Title (at most three lines), byline, date, citations (`1 citation`, `N citations`), abstract (at most two lines) |
| **Its menu** | Preview PDF (with an arXiv number), Copy Key (with a key), Copy BibTeX, Open on INSPIRE, Open on arXiv (with an arXiv number) |

**Previews**

- The PDF, once downloaded, is shown over the window by the platform's previewer. Without one, it opens in the browser.
- From the menu, the pane's PDF button, or `Space` on the focused row, which also puts the paper in the pane without leaving the list, and hides the preview again.
- The previewer's arrow keys, if any, show the paper before or after in the list, and its PDF.
- A download replaced by a later preview is not shown. Downloads are deleted when the app starts again.

## The paper

1. Title, authors' short names (ten, then `and N more`, after a collaboration's byline), date, first journal, arXiv number
2. **Copy Key** (the main button, with a key), Copy BibTeX, PDF (with an arXiv number), INSPIRE
3. Citations (`N · M without self-citations`) and References, each opening its list
4. The abstract
5. Details, those present. Key, Date, each Journal, arXiv (`ID [categories]`, opening it), each DOI (opening it), Report Numbers, Pages, Type, Keywords
6. Authors. Each collaboration and the first ten authors with affiliations, each opening their papers, then `N more on INSPIRE`

## The command

| Command | Gives |
|---|---|
| `heplio search QUERY…` | A query's papers (words joined by spaces, then as typed) |
| `heplio show ID` | What the pane shows, with every author and affiliation |
| `heplio refs ID`, `heplio cites ID` | A paper's references, its citations |
| `heplio saved [N]` | The saved queries from 1, or the `N`th's papers, in its sort |

| Option | For | |
|---|---|---|
| `--sort` | lists but `saved` | `recent` (`mostrecent`, the default), `cited` (`mostcited`), `best` (`bestmatch`) |
| `--limit N` | lists | 25 by default, 1 to 10,000 |
| `--keys` | lists, `show` | Keys, one a line |
| `--bibtex` | lists, `show` | INSPIRE's entries, blank lines between |
| `--count` | lists | The number of results |

- At most one of `--keys`, `--bibtex`, and `--count`. Without them, a list has each paper's number, title, byline, date, citations, key, and start of the abstract.
- Pages come one after another, 350 ms apart, until the limit, a short page, or the 10,000th result.
- To stderr go messages, a list's `M of N results`, and with `--keys` the number of papers without one.

| Exit status | |
|---|---|
| 0 | Done |
| 1 | Nothing was found (no results, not one paper, no `N`th saved query, no key) |
| 2 | It could not run |
