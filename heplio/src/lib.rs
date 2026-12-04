//! Heplio: INSPIRE-HEP's literature search, as `spec/SPEC.md` has it. Queries and their links, the
//! records a search gives, the TeX of titles and abstracts as plain text, and the saved queries.
//! Requests block (`ureq`); nothing here knows GTK

#[cfg(feature = "settings")]
pub mod settings;

use serde::Deserialize;
use serde_json::Value;
use std::fmt::Write as _;
use std::time::Duration;

/// Papers a page of a list has
pub const PAGE: u32 = 25;
/// INSPIRE gives no result past the 10,000th
const MAX_RESULTS: u64 = 10_000;
const API: &str = "https://inspirehep.net/api/literature";
const LIST_FIELDS: &str = "control_number,titles.title,first_author.full_name,author_count,\
    collaborations.value,earliest_date,abstracts.value,arxiv_eprints.value,texkeys,citation_count";
const PAPER_FIELDS: &str = "control_number,titles.title,authors.full_name,authors.ids,\
    authors.affiliations.value,collaborations.value,earliest_date,abstracts.value,arxiv_eprints,\
    dois.value,texkeys,citation_count,citation_count_without_self_citations,publication_info,\
    number_of_pages,references.record,document_type,keywords,report_numbers.value";
/// The program and where to find it, as INSPIRE asks of its clients
const USER_AGENT: &str =
    concat!("heplio/", env!("CARGO_PKG_VERSION"), " (https://github.com/xiupos/heplio)");
pub const SEARCH_TIPS: &str = "https://help.inspirehep.net/knowledge-base/inspire-paper-search/";

/// INSPIRE's orders, by their `sort` value, and their names
pub const SORTS: [(&str, &str); 3] =
    [("mostrecent", "Most Recent"), ("mostcited", "Most Cited"), ("bestmatch", "Best Match")];

/// What a list shows: INSPIRE's answer to `q`, in the order `sort`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query {
    pub q: String,
    pub sort: String,
}

impl Query {
    pub fn new(q: impl Into<String>, sort: impl Into<String>) -> Self {
        Query { q: q.into(), sort: sort.into() }
    }

    /// The list on INSPIRE's site
    pub fn url(&self) -> String {
        format!("https://inspirehep.net/search?p={}&sort={}", encode(&self.q), encode(&self.sort))
    }
}

/// What is typed into the search, as INSPIRE's query: `recid:N` for an INSPIRE link, `arxiv:<id>`
/// for an arXiv link, `doi:<doi>` for a doi.org link. Anything else as it is, trimmed
pub fn query(typed: &str) -> String {
    let typed = typed.trim();
    let after = |prefix: &str| {
        let (_, rest) = typed.split_once(prefix)?;
        let rest = rest.split(['?', '#']).next().unwrap_or(rest);
        Some(rest.trim_end_matches('/').trim_end_matches(".pdf").to_owned())
    };
    if let Some(recid) = after("inspirehep.net/literature/") {
        return format!("recid:{recid}");
    }
    if let Some(arxiv) = after("arxiv.org/abs/").or_else(|| after("arxiv.org/pdf/")) {
        return format!("arxiv:{arxiv}");
    }
    if let Some(doi) = after("doi.org/") {
        return format!("doi:{doi}");
    }
    typed.to_owned()
}

/// Saves the query, at the end, or removes it, and every copy of it, if it is saved
pub fn toggle(saved: &mut Vec<Query>, query: &Query) {
    if saved.contains(query) {
        saved.retain(|s| s != query);
    } else {
        saved.push(query.clone());
    }
}

// MARK: - Requests

/// A page of a list, from 1
pub fn list_url(query: &Query, page: u32) -> String {
    let (q, sort) = (encode(query.q.trim()), encode(&query.sort));
    format!("{API}?q={q}&sort={sort}&size={PAGE}&page={page}&fields={}", encode(LIST_FIELDS))
}

/// A page of a list, as INSPIRE's BibTeX
pub fn list_bibtex_url(query: &Query, page: u32) -> String {
    let (q, sort) = (encode(query.q.trim()), encode(&query.sort));
    format!("{API}?q={q}&sort={sort}&size={PAGE}&page={page}&format=bibtex")
}

/// The papers `q` finds, at most `size`, with `fields`
fn papers_url(q: &str, size: u32, fields: &str) -> String {
    format!("{API}?q={}&size={size}&fields={}", encode(q.trim()), encode(fields))
}

/// A paper, with all its pane shows: `/api/literature/N` ignores `fields`
pub fn paper_url(recid: u64) -> String {
    papers_url(&format!("recid:{recid}"), 1, PAPER_FIELDS)
}

/// The papers an identifier finds, as `query` reads it, with all their details: two at most, to
/// tell one from many
pub fn find(id: &str) -> Result<Vec<Record>, String> {
    Ok(parse(&get(&papers_url(&query(id), 2, PAPER_FIELDS))?)?.1)
}

/// The same, with only their recids: for a paper's lists
pub fn lookup(id: &str) -> Result<Vec<Record>, String> {
    Ok(parse(&get(&papers_url(&query(id), 2, "control_number"))?)?.1)
}

pub fn bibtex_url(recid: u64) -> String {
    format!("{API}/{recid}?format=bibtex")
}

pub fn pdf_url(arxiv: &str) -> String {
    format!("https://arxiv.org/pdf/{arxiv}")
}

/// The name of a paper's PDF, by its arXiv number: `hep-th/9711200` → `hep-th-9711200.pdf`
pub fn pdf_name(arxiv: &str) -> String {
    format!("{}.pdf", arxiv.replace('/', "-"))
}

/// A paper's PDF from arXiv, in at most 5 minutes: what does not start as a PDF is refused
pub fn pdf(arxiv: &str) -> Result<Vec<u8>, String> {
    let data = get_bytes(&pdf_url(arxiv), 300)?;
    if data.starts_with(b"%PDF-") { Ok(data) } else { Err("arXiv gave no PDF".into()) }
}

/// Whether there is a page after `page`, of a list of `total`
pub fn has_more(total: u64, page: u32) -> bool {
    u64::from(page) * u64::from(PAGE) < total.min(MAX_RESULTS)
}

/// The query's papers on a page, and how many it finds in all
pub fn search(query: &Query, page: u32) -> Result<(u64, Vec<Record>), String> {
    parse(&get(&list_url(query, page))?)
}

/// A paper, with all its details
pub fn paper(recid: u64) -> Result<Record, String> {
    parse(&get(&paper_url(recid))?)?.1.into_iter().next().ok_or_else(|| "INSPIRE does not have it".into())
}

/// A paper's BibTeX, as INSPIRE writes it
pub fn bibtex(recid: u64) -> Result<String, String> {
    get(&bibtex_url(recid)).map(|b| b.trim().to_owned() + "\n")
}

/// A page of a list, as INSPIRE's BibTeX entries
pub fn list_bibtex(query: &Query, page: u32) -> Result<Vec<String>, String> {
    Ok(bibtex_entries(&get(&list_bibtex_url(query, page))?))
}

/// INSPIRE's BibTeX, an entry each: each starts on a line that starts with `@`
pub fn bibtex_entries(text: &str) -> Vec<String> {
    let mut entries: Vec<String> = Vec::new();
    for line in text.lines() {
        match entries.last_mut() {
            Some(entry) if !line.starts_with('@') => {
                entry.push('\n');
                entry.push_str(line);
            }
            _ if line.starts_with('@') => entries.push(line.to_owned()),
            _ => {}
        }
    }
    entries.iter().map(|e| e.trim_end().to_owned()).collect()
}

#[derive(Deserialize)]
struct Search {
    hits: Hits,
}

#[derive(Deserialize)]
struct Hits {
    total: u64,
    /// Each read alone, so that a hit INSPIRE gives oddly is left out alone
    hits: Vec<Value>,
}

/// A search's `hits.total`, and its records
pub fn parse(text: &str) -> Result<(u64, Vec<Record>), String> {
    let search: Search = serde_json::from_str(text).map_err(|e| {
        eprintln!("INSPIRE's answer: {e}");
        "INSPIRE gave an answer Heplio cannot read".to_owned()
    })?;
    Ok((search.hits.total, search.hits.hits.iter().filter_map(Record::from_hit).collect()))
}

/// A response's text, in at most 30 seconds
fn get(url: &str) -> Result<String, String> {
    String::from_utf8(get_bytes(url, 30)?).map_err(|_| "INSPIRE gave an answer Heplio cannot read".into())
}

/// A response, in at most `seconds`. Errors are short sentences naming the host, INSPIRE or arXiv;
/// the details go to stderr
fn get_bytes(url: &str, seconds: u64) -> Result<Vec<u8>, String> {
    static AGENT: std::sync::OnceLock<ureq::Agent> = std::sync::OnceLock::new();
    let agent = AGENT.get_or_init(|| ureq::Agent::config_builder().user_agent(USER_AGENT).build().into());
    let host = if url.contains("arxiv.org") { "arXiv" } else { "INSPIRE" };
    let unreachable = |e: &dyn std::fmt::Display| {
        eprintln!("{url}: {e}");
        format!("{host} cannot be reached")
    };
    let timeout = Some(Duration::from_secs(seconds));
    match agent.get(url).config().timeout_global(timeout).build().call() {
        Ok(mut r) => r.body_mut().with_config().limit(200 << 20).read_to_vec().map_err(|e| unreachable(&e)),
        Err(ureq::Error::StatusCode(429)) => Err(format!("{host} is limiting requests: wait a few seconds")),
        Err(ureq::Error::StatusCode(404)) => Err(format!("{host} does not have it")),
        Err(ureq::Error::StatusCode(code)) => Err(format!("{host} answered with error {code}")),
        Err(e) => Err(unreachable(&e)),
    }
}

/// Percent-encodes all but the unreserved characters, `+` too, which INSPIRE reads as a space
fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => out.push(b as char),
            _ => write!(out, "%{b:02X}").unwrap(),
        }
    }
    out
}

// MARK: - Records

#[derive(Deserialize)]
struct Hit {
    metadata: Metadata,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Metadata {
    control_number: Option<u64>,
    titles: Vec<Titled>,
    authors: Option<Vec<HitAuthor>>,
    first_author: Option<HitAuthor>,
    author_count: Option<usize>,
    collaborations: Vec<Valued>,
    earliest_date: Option<String>,
    abstracts: Vec<Valued>,
    arxiv_eprints: Vec<Eprint>,
    dois: Vec<Valued>,
    texkeys: Vec<String>,
    citation_count: Option<u64>,
    citation_count_without_self_citations: Option<u64>,
    publication_info: Vec<Publication>,
    number_of_pages: Option<u64>,
    references: Option<Vec<Reference>>,
    document_type: Vec<String>,
    keywords: Vec<Keyword>,
    report_numbers: Vec<Valued>,
}

#[derive(Deserialize)]
struct Titled {
    title: String,
}

#[derive(Deserialize)]
struct Valued {
    value: String,
}

#[derive(Deserialize)]
struct HitAuthor {
    full_name: String,
    #[serde(default)]
    ids: Vec<Id>,
    #[serde(default)]
    affiliations: Vec<Valued>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Id {
    schema: String,
    value: String,
}

#[derive(Deserialize)]
struct Eprint {
    value: String,
    #[serde(default)]
    categories: Vec<String>,
}

#[derive(Deserialize)]
struct Reference {
    record: Option<Value>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Keyword {
    schema: Option<String>,
    value: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Publication {
    journal_title: Option<Text>,
    journal_volume: Option<Text>,
    year: Option<Text>,
    artid: Option<Text>,
    page_start: Option<Text>,
    material: Option<String>,
}

/// A field INSPIRE gives as a string or as a number
#[derive(Deserialize)]
#[serde(untagged)]
enum Text {
    String(String),
    Number(serde_json::Number),
}

/// The text of a field, if it is not blank
fn text(field: &Option<Text>) -> Option<String> {
    match field.as_ref()? {
        Text::String(s) => Some(s.trim().to_owned()).filter(|s| !s.is_empty()),
        Text::Number(n) => Some(n.to_string()),
    }
}

/// The journal, as `Title Volume (Year) Page`, with `(material)` after it unless that is
/// `publication`
fn journal(p: &Publication) -> Option<String> {
    let title = text(&p.journal_title)?;
    let parts = [
        Some(title),
        text(&p.journal_volume),
        text(&p.year).map(|y| format!("({y})")),
        text(&p.artid).or_else(|| text(&p.page_start)),
        p.material.as_ref().filter(|m| *m != "publication").map(|m| format!("({m})")),
    ];
    Some(parts.into_iter().flatten().collect::<Vec<_>>().join(" "))
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Author {
    pub full_name: String,
    pub bai: Option<String>,
    pub affiliations: Vec<String>,
}

impl Author {
    /// The author's papers: by the author's INSPIRE BAI, else by the name
    pub fn query(&self) -> String {
        match &self.bai {
            Some(bai) => format!("a {bai}"),
            None => format!("a \"{}\"", self.full_name),
        }
    }
}

/// A paper as a search gives it. A list's has only its first author, and no details
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Record {
    pub recid: u64,
    /// As INSPIRE has it, with its TeX
    pub title: String,
    pub authors: Vec<Author>,
    pub author_count: usize,
    pub collaborations: Vec<String>,
    /// `1997`, `1997-11`, or `1997-11-27`
    pub date: Option<String>,
    pub abstract_: Option<String>,
    pub arxiv: Option<String>,
    pub categories: Vec<String>,
    pub dois: Vec<String>,
    pub texkey: Option<String>,
    pub citations: Option<u64>,
    pub citations_without_self: Option<u64>,
    /// The journals it is in, the publication first
    pub journals: Vec<String>,
    pub pages: Option<u64>,
    /// The references that are INSPIRE's records; none without `references`
    pub references: Option<usize>,
    pub document_types: Vec<String>,
    /// INSPIRE's own keywords
    pub keywords: Vec<String>,
    pub report_numbers: Vec<String>,
}

impl Record {
    pub fn from_hit(hit: &Value) -> Option<Record> {
        let m = Hit::deserialize(hit).ok()?.metadata;
        let author = |a: HitAuthor| Author {
            full_name: a.full_name,
            bai: a.ids.into_iter().find(|i| i.schema == "INSPIRE BAI").map(|i| i.value),
            affiliations: a.affiliations.into_iter().map(|v| v.value).collect(),
        };
        let authors: Vec<Author> = match m.authors {
            Some(all) => all.into_iter().map(author).collect(),
            None => m.first_author.into_iter().map(author).collect(),
        };
        let values = |v: Vec<Valued>| v.into_iter().map(|v| v.value).collect::<Vec<_>>();
        let (published, other): (Vec<_>, Vec<_>) = m
            .publication_info
            .iter()
            .partition(|p| matches!(p.material.as_deref(), None | Some("publication")));
        let first_eprint = m.arxiv_eprints.into_iter().next();
        Some(Record {
            recid: m.control_number?,
            title: m.titles.into_iter().next().map(|t| t.title).unwrap_or_default(),
            author_count: m.author_count.unwrap_or(authors.len()),
            authors,
            collaborations: values(m.collaborations),
            date: m.earliest_date,
            abstract_: m.abstracts.into_iter().next().map(|a| a.value),
            categories: first_eprint.as_ref().map(|e| e.categories.clone()).unwrap_or_default(),
            arxiv: first_eprint.map(|e| e.value),
            dois: values(m.dois),
            texkey: m.texkeys.into_iter().next(),
            citations: m.citation_count,
            citations_without_self: m.citation_count_without_self_citations,
            journals: published.into_iter().chain(other).filter_map(journal).collect(),
            pages: m.number_of_pages,
            references: m.references.map(|r| r.iter().filter(|r| r.record.is_some()).count()),
            document_types: m.document_type,
            keywords: m
                .keywords
                .into_iter()
                .filter(|k| k.schema.as_deref() == Some("INSPIRE"))
                .map(|k| k.value)
                .collect(),
            report_numbers: values(m.report_numbers),
        })
    }

    /// `ATLAS Collaboration`, or the first author's short name, with ` et al.` if there are more
    pub fn byline(&self) -> String {
        if let Some(c) = self.collaborations.first() {
            return if c.ends_with("Collaboration") { c.clone() } else { format!("{c} Collaboration") };
        }
        let first = self.authors.first().map(|a| short_name(&a.full_name)).unwrap_or_default();
        if self.author_count > 1 { format!("{first} et al.") } else { first }
    }

    /// The paper on INSPIRE's site
    pub fn url(&self) -> String {
        format!("https://inspirehep.net/literature/{}", self.recid)
    }

    pub fn arxiv_url(&self) -> Option<String> {
        Some(format!("https://arxiv.org/abs/{}", self.arxiv.as_ref()?))
    }

    /// The papers it cites, and that cite it, as INSPIRE's queries
    pub fn references_query(&self) -> String {
        format!("citedby:recid:{}", self.recid)
    }

    pub fn citations_query(&self) -> String {
        format!("refersto:recid:{}", self.recid)
    }
}

/// `Maldacena, Juan Martin` → `J.M. Maldacena`; `He, Zhi-Guo` → `Z.-G. He`. A name without a
/// comma is kept as it is
pub fn short_name(full: &str) -> String {
    let Some((last, given)) = full.split_once(',') else { return full.trim().to_owned() };
    let initial = |word: &str| {
        let parts = word.split('-').filter_map(|p| p.chars().next()).map(|c| format!("{c}."));
        parts.collect::<Vec<_>>().join("-")
    };
    let initials: String = given.split_whitespace().map(initial).collect();
    let last = last.trim();
    if initials.is_empty() { last.to_owned() } else { format!("{initials} {last}") }
}

/// `1234567` → `1,234,567`
pub fn count(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

// MARK: - Plain text

/// TeX, with some HTML, as plain Unicode text: `$H\to\gamma\gamma$` → `H→γγ`. The TeX is techxt's.
/// INSPIRE's text is not quite TeX: the HTML is undone first, and a bare `%`, `&`, or `#`, which TeX
/// would read as a comment, a column, or a parameter, and an odd `$`, are escaped
pub fn plain(text: &str) -> String {
    static TEX: std::sync::LazyLock<techxt::Converter> = std::sync::LazyLock::new(|| {
        use techxt::convert::{FontStyle, MathMode};
        let builder = techxt::Converter::builder().math_mode(MathMode::Plain).wrap_width(None);
        // Upright letters: `x`, not `𝑥`
        builder.text_font(FontStyle::Disabled).math_font(FontStyle::Disabled).build().unwrap()
    });
    let tex = html_escape::decode_html_entities(&untag(text)).into_owned();
    let bare = |i: usize| !tex[..i].ends_with('\\');
    let dollars: Vec<usize> = tex.match_indices('$').map(|(i, _)| i).filter(|&i| bare(i)).collect();
    let odd = dollars.last().filter(|_| dollars.len() % 2 == 1);
    let mut escaped = String::new();
    for (i, c) in tex.char_indices() {
        if ("%&#".contains(c) && bare(i)) || Some(&i) == odd {
            escaped.push('\\');
        }
        escaped.push(c);
    }
    let text = TEX.latex_to_text(&escaped).map_or(escaped, |c| c.text);
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// HTML's tags as TeX: `<sup>` a superscript, `<sub>` and `<inf>` a subscript, others a space. A
/// `<` that starts no tag is kept
fn untag(text: &str) -> String {
    let mut tex = String::new();
    let mut rest = text;
    while let Some(start) = rest.find('<') {
        tex.push_str(&rest[..start]);
        let tag = &rest[start + 1..];
        let opens = tag.starts_with(|c: char| c.is_ascii_alphabetic() || c == '/');
        let Some(end) = tag.find('>').filter(|_| opens) else {
            tex.push('<');
            rest = tag;
            continue;
        };
        let name = tag[..end].trim_start_matches('/').split([' ', '/']).next().unwrap_or("");
        tex.push_str(match (name.to_ascii_lowercase().as_str(), tag.starts_with('/')) {
            ("sup", false) => "$^{",
            ("sub" | "inf", false) => "$_{",
            ("sup" | "sub" | "inf", true) => "}$",
            _ => " ",
        });
        rest = &tag[end + 1..];
    }
    tex + rest
}
