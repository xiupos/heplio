# Heplio

What every Heplio program does, whatever its platform: [heplio-gtk](https://github.com/xiupos/heplio-gtk)
for GNOME, with its command `heplio`, and [heplio-ios](https://github.com/xiupos/heplio-ios). Heplio searches
[INSPIRE-HEP](https://inspirehep.net) and shows what it finds. It keeps no papers: the user copies a
paper's key, and adds it to a library with [refdir](https://github.com/xiupos/refdir). What it keeps
is the queries the user saves.

The rules marked **(cases)** have examples in [`tests/cases.json`](tests/cases.json), a section
each, which every program runs as tests. Anything not said here is the program's.

## Places

Three panes, as mail apps have them, which a narrow window shows one at a time:

1. **The places**: INSPIRE, then the saved queries, each shown by its `q`.
2. **The list**: a search field, the sort, how many results the query has, and the papers, a page
   at a time. A star saves the query shown, or removes it.
3. **The paper** chosen.

## Queries (cases: `query`, `toggle`)

A **query** is INSPIRE's search text `q` and its sort, one of `mostrecent` (the first default),
`mostcited`, and `bestmatch`. Everything the list shows is one query, with its `q` in the field, so
that the user sees and can change it.

- **Typed.** Enter searches what the field has, trimmed, in the sort chosen; an empty field shows
  nothing. A link becomes INSPIRE's query: `inspirehep.net/literature/N` → `recid:N`,
  `arxiv.org/abs/ID` and `arxiv.org/pdf/ID` → `arxiv:ID` (without `.pdf`), `doi.org/DOI` →
  `doi:DOI`; the query, the fragment, and a final `/` dropped. Anything else as it is: INSPIRE
  finds a bare arXiv number, DOI, or texkey.
- **A paper's**, sorted by `mostrecent`: its citations, `refersto:recid:N`; its references,
  `citedby:recid:N`; an author's papers, `a BAI` with the author's `INSPIRE BAI` id, else
  `a "Full, Name"`; a collaboration's, `cn "NAME"`.
- **Choosing a sort** searches the query shown again in it. Showing a query chooses its sort.
- **Saved queries** are `q` and sort, in the user's order. At first there is one, the week's
  hep-th, cross-lists too: `arxiv_eprints.categories:hep-th and de > today - 7`, by
  `mostrecent`. Saving adds the query at the end;
  the star of a query saved removes it, and every copy of it. The same `q` in another sort is
  another query.

## INSPIRE (cases: `urls`, `paging`, `bibtex_entries`, `pdf_names`)

`https://inspirehep.net/api/literature`, with these parameters in this order:

- **A page of a list**: `q`, `sort`, `size=25`, `page` (from 1), and `fields` =
  `control_number,titles.title,first_author.full_name,author_count,collaborations.value,earliest_date,abstracts.value,arxiv_eprints.value,texkeys,citation_count`.
  Lists do not ask for `authors`: 25 papers of a collaboration are megabytes with them.
- **A paper**: `q=recid:N`, `size=1`, and `fields` =
  `control_number,titles.title,authors.full_name,authors.ids,authors.affiliations.value,collaborations.value,earliest_date,abstracts.value,arxiv_eprints,dois.value,texkeys,citation_count,citation_count_without_self_citations,publication_info,number_of_pages,references.record,document_type,keywords,report_numbers.value`.
  `/api/literature/N` ignores `fields`.
- **A paper's BibTeX**: `/api/literature/N?format=bibtex`, as INSPIRE writes it.
- **A page of a list as BibTeX**, for the command: `q`, `sort`, `size=25`, `page`, and
  `format=bibtex`. Its entries each start on a line that starts with `@`.
- **A paper's PDF**: `https://arxiv.org/pdf/ID`, in at most 5 minutes; an answer that does not
  start with `%PDF-` is not a PDF. It is kept, for the session, as the arXiv number with `/` as
  `-`, and `.pdf`: `hep-th/9711200` → `hep-th-9711200.pdf`. Errors name arXiv as they name INSPIRE.
- **One paper for an identifier**, for the command: `q` as typed (see Queries), `size=2`, and
  `fields` as for a paper, or `control_number` alone when only its lists are wanted. One hit is
  the paper; none, or two, is not one paper.

Values are UTF-8, every byte percent-encoded but `A–Z a–z 0–9 - . _ ~`. `+` is `%2B`: INSPIRE
reads a bare `+` as a space, and `topcite 1000+` would mean `topcite 1000`.

- **Load.** Showing a list sends one request, for its first page; the next is asked for when the
  list's end is reached. After page `p`, there is more if `p × 25 < min(total, 10000)`, `total`
  being `hits.total`: INSPIRE gives nothing past the 10,000th result.
- A paper is shown at once from the list's record, and filled in when its own request answers.
- **Failing.** A first page that fails shows why, with Try Again. A later page that fails says
  why, and keeps the list; reaching the end again tries again. An answer to a search that another
  has replaced is dropped. Nothing is cached.
- Errors are short sentences: `INSPIRE cannot be reached`, `INSPIRE is limiting requests: wait a
  few seconds` (429), `INSPIRE answered with error N`.
- The links: a paper, `https://inspirehep.net/literature/N`; its arXiv page,
  `https://arxiv.org/abs/ID`; a DOI, `https://doi.org/DOI`; a list,
  `https://inspirehep.net/search?p=Q&sort=SORT`.

## Records (cases: `records`, `short_names`, `counts`)

A hit is `{"id": "N", "metadata": {…}}`. A hit without `control_number` is left out. From its
metadata, each missing one empty:

- **recid** `control_number`; **title**, the first `titles[].title`, with its TeX; **date**
  `earliest_date`, as it is (`1997`, `1997-11`, `1997-11-27`); **abstract**, the first
  `abstracts[].value`; **arXiv**, the first `arxiv_eprints[].value`, and its `categories`;
  **DOIs**, every `dois[].value`; **key**, the first of `texkeys`; **citations**
  `citation_count`, and `citation_count_without_self_citations`; **pages** `number_of_pages`;
  **type** `document_type`; **report numbers** `report_numbers[].value`; **keywords**, the
  `keywords[].value` whose `schema` is `INSPIRE`; **collaborations** `collaborations[].value`.
- **Authors**: `authors`, or, in a list, `first_author`; `author_count`, or else how many there
  are. Each with its `INSPIRE BAI` id and its `affiliations[].value`.
- **References**: the entries of `references` that have a `record`; none without `references`.
- **Journals**: each entry of `publication_info` with a `journal_title`, those whose `material` is
  `publication` or missing first, as `journal_title`, `journal_volume`, `(year)`, and `artid` or
  else `page_start`, those it has, with ` (material)` after one of another material:
  `Adv.Theor.Math.Phys. 2 (1998) 231`, `Int.J.Theor.Phys. 38 (1999) 1113 (reprint)`. A value
  may be a string or a number.
- **Short names**: `Last, Given Names` as the given names' initials, then the last name:
  `Maldacena, Juan Martin` → `J.M. Maldacena`, `He, Zhi-Guo` → `Z.-G. He`. A name without a comma
  stays as it is.
- **The byline**: the first collaboration, with ` Collaboration` unless it ends with it; else the
  first author's short name, with ` et al.` after it when there are more.
- **Counts** are written with `,` every three digits: `22,814`.

## Plain text (cases: `plain`)

Titles and abstracts are TeX (`$H\to\gamma\gamma$`), with HTML at times. They are shown as plain
Unicode text (`H→γγ`), without `$`, `\`, braces, or tags, and with single spaces. INSPIRE's TeX is
not quite TeX: `<sup>` is a superscript, `<sub>` and `<inf>` subscripts, other tags are dropped,
and HTML's entities are characters; a bare `%`, `&`, or `#` is text, not a comment, a column, or a
parameter; an odd `$` is a dollar. A `<` that starts no tag is text.

## The list

A row shows the title (three lines at most), the byline, the date, and the citations
(`1 citation`, `N citations`), and under them the abstract, two lines at most. A row's menu, in
refdir's order, the PDF first: Preview PDF (if it has an arXiv number); Copy Key (if it has one),
Copy BibTeX; Open on INSPIRE, Open on arXiv (if it has an arXiv number).

**Previews.** A paper's PDF is shown over the window, by the platform's previewer (GNOME's Sushi;
Quick Look), once downloaded: from the row's menu, the pane's PDF button, or the space bar on the
list's row with the focus, which also puts the paper in the pane without leaving the list, and
hides the preview again. The previewer's arrow keys, where it has them, show the paper before or
after in the list, and its PDF. A download that a later preview has replaced is not shown. Without
a previewer, the PDF opens in the browser. The PDFs downloaded are the session's: they are deleted
when the app starts again.

## The paper

- The title, the authors' short names (ten, then `and N more`, after the byline of a
  collaboration), and the date, the first journal, and the arXiv number.
- **Copy Key**, the main button, if it has one; Copy BibTeX; PDF, its preview, with an arXiv
  number; INSPIRE, its page.
- Citations (`N · M without self-citations`) and References, each opening its list.
- The abstract.
- Details, those it has: Key, Date, each Journal, arXiv (`ID [categories]`, opening its page),
  each DOI (opening it), Report Numbers, Pages, Type, Keywords.
- Authors: each collaboration, opening its papers; the first ten authors with their
  affiliations, each opening the author's papers; then `N more on INSPIRE`, opening its page.

## The command

`heplio` does the same in a terminal, for a person or for refdir, whose `refdir add` takes keys
as arguments and BibTeX on standard input (`-`).

| Command | What |
|---|---|
| `heplio search QUERY…` | the papers a query finds: the words joined by spaces, then as typed |
| `heplio show ID` | one paper, in detail |
| `heplio refs ID`, `heplio cites ID` | its references, its citations |
| `heplio saved [N]` | the saved queries, numbered from 1; the `N`th's papers, in its sort |

- **Lists** take `--sort recent|cited|best` (`mostrecent`, the default, `mostcited`,
  `bestmatch`; not `saved`, whose query has its sort) and `--limit N` (25, from 1 to 10,000),
  and print one of: the papers, each its number, title, byline, date, citations, key, and the
  start of its abstract, with `M of N results` on stderr; `--keys`, each paper's key on a line,
  leaving out those without one, which stderr counts; `--bibtex`, INSPIRE's BibTeX entries,
  apart by blank lines; `--count`, the number of results.
- **`show`** prints what the paper pane shows, with every author and their affiliations;
  `--keys` its key, `--bibtex` its BibTeX.
- Pages are asked for one after another, 350 ms apart, until the limit, a page of fewer than 25,
  or the 10,000th result.
- Exit status: 0; 1 when nothing was found (no results, not one paper, no `N`th saved query,
  no key); 2 when it could not run. Messages go to stderr.
