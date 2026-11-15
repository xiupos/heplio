//! `heplio`: INSPIRE-HEP's search in a terminal, as the app has it: a query's papers, one paper, a
//! paper's references and citations, and the saved queries. What it prints goes on to refdir:
//! `heplio search Q --bibtex | refdir add -`

use clap::{Args, Parser, Subcommand, ValueEnum};
use heplio::{Query, Record, settings};
use std::io::IsTerminal;
use std::process::ExitCode;
use std::time::Duration;

/// Before each request but the first: INSPIRE allows about 15 in 5 seconds
const PAUSE: Duration = Duration::from_millis(350);

#[derive(Parser)]
#[command(version, about = "Search INSPIRE-HEP: list papers, or print their keys or BibTeX for refdir")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// The papers a query finds: INSPIRE's search syntax, an arXiv number, DOI, texkey, or link
    Search {
        #[arg(required = true)]
        query: Vec<String>,
        #[arg(short, long, value_enum, default_value_t = Sort::Recent)]
        sort: Sort,
        #[command(flatten)]
        list: List,
    },
    /// One paper, in detail, by its arXiv number, DOI, texkey, or link
    Show {
        id: String,
        #[command(flatten)]
        out: One,
    },
    /// The papers a paper cites
    Refs {
        id: String,
        #[arg(short, long, value_enum, default_value_t = Sort::Recent)]
        sort: Sort,
        #[command(flatten)]
        list: List,
    },
    /// The papers that cite a paper
    Cites {
        id: String,
        #[arg(short, long, value_enum, default_value_t = Sort::Recent)]
        sort: Sort,
        #[command(flatten)]
        list: List,
    },
    /// The queries saved in the app; with a number, its papers, in its sort
    Saved {
        number: Option<usize>,
        #[command(flatten)]
        list: List,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Sort {
    Recent,
    Cited,
    Best,
}

impl Sort {
    fn value(self) -> &'static str {
        match self {
            Sort::Recent => "mostrecent",
            Sort::Cited => "mostcited",
            Sort::Best => "bestmatch",
        }
    }
}

#[derive(Args)]
struct List {
    /// The most papers to give
    #[arg(short = 'n', long, default_value_t = 25, value_parser = clap::value_parser!(u32).range(1..=10_000))]
    limit: u32,
    #[command(flatten)]
    out: Out,
}

#[derive(Args)]
#[group(multiple = false)]
struct Out {
    /// Their keys, one a line: `| xargs refdir add`
    #[arg(long)]
    keys: bool,
    /// Their BibTeX, as INSPIRE writes it: `| refdir add -`
    #[arg(long)]
    bibtex: bool,
    /// How many there are
    #[arg(long)]
    count: bool,
}

#[derive(Args)]
#[group(multiple = false)]
struct One {
    /// Its key
    #[arg(long)]
    keys: bool,
    /// Its BibTeX, as INSPIRE writes it
    #[arg(long)]
    bibtex: bool,
}

/// Bold and dim, on a terminal that has nothing against them
struct Style {
    on: bool,
    width: usize,
}

impl Style {
    fn new() -> Self {
        let on = std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none();
        let columns = std::env::var("COLUMNS").ok().and_then(|c| c.parse().ok());
        Style { on, width: columns.unwrap_or(80).clamp(40, 100) }
    }

    fn paint(&self, code: &str, text: &str) -> String {
        if self.on { format!("\x1b[{code}m{text}\x1b[0m") } else { text.to_owned() }
    }

    fn bold(&self, text: &str) -> String {
        self.paint("1", text)
    }

    fn dim(&self, text: &str) -> String {
        self.paint("2", text)
    }
}

/// Text as lines of at most `width`, at most `lines` of them, the last ending with `…` if more
/// was left out
fn wrap(text: &str, width: usize, lines: usize) -> Vec<String> {
    let mut out: Vec<String> = vec![String::new()];
    for word in text.split_whitespace() {
        let line = out.last_mut().unwrap();
        if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > width {
            out.push(String::new());
        }
        let line = out.last_mut().unwrap();
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if out.len() > lines {
        out.truncate(lines);
        out[lines - 1].push_str(" …");
    }
    out
}

fn citations(r: &Record) -> Option<String> {
    r.citations.map(|n| if n == 1 { "1 citation".into() } else { format!("{} citations", heplio::count(n)) })
}

/// A paper of a list: its title, byline, date, citations, and key, and the start of its abstract
fn print_row(i: usize, r: &Record, style: &Style) {
    let width = style.width - 5;
    for (j, line) in wrap(&heplio::plain(&r.title), width, usize::MAX).iter().enumerate() {
        let number = if j == 0 { format!("{i:>3}.") } else { String::new() };
        println!("{number:<4} {}", style.bold(line));
    }
    let about = [Some(r.byline()), r.date.clone(), citations(r), r.texkey.clone()];
    let about: Vec<String> = about.into_iter().flatten().filter(|s| !s.is_empty()).collect();
    println!("     {}", style.dim(&about.join(" · ")));
    let start: String = r.abstract_.as_deref().unwrap_or_default().chars().take(400).collect();
    for line in wrap(&heplio::plain(&start), width, 2).iter().filter(|l| !l.is_empty()) {
        println!("     {}", style.dim(line));
    }
    println!();
}

/// Gives the papers of each page to `each`, until `limit`, the list's end, or INSPIRE's last
/// result; how many it gave
fn pages<T>(
    limit: u32,
    mut page: impl FnMut(u32) -> Result<Vec<T>, String>,
    mut each: impl FnMut(T),
) -> Result<u32, String> {
    let mut given = 0;
    for p in 1.. {
        if p > 1 {
            std::thread::sleep(PAUSE);
        }
        let items = page(p)?;
        let full = items.len() == heplio::PAGE as usize;
        for item in items.into_iter().take((limit - given) as usize) {
            each(item);
            given += 1;
        }
        // A BibTeX page has no total: a list of every result INSPIRE gives
        if !full || given >= limit || !heplio::has_more(u64::MAX, p) {
            break;
        }
    }
    Ok(given)
}

/// Prints a query's papers as `list` asks; whether there were any
fn list(query: &Query, list: &List) -> Result<bool, String> {
    let out = &list.out;
    if out.count {
        let (total, _) = heplio::search(query, 1)?;
        println!("{total}");
        return Ok(total > 0);
    }
    if out.bibtex {
        let mut first = true;
        let n = pages(
            list.limit,
            |p| heplio::list_bibtex(query, p),
            |entry| {
                println!("{}{entry}", if first { "" } else { "\n" });
                first = false;
            },
        )?;
        return Ok(n > 0);
    }
    let style = Style::new();
    let (mut total, mut keyless, mut shown) = (0, 0, 0);
    let n = pages(
        list.limit,
        |p| {
            let (t, records) = heplio::search(query, p)?;
            total = t;
            Ok(records)
        },
        |r: Record| match (&r.texkey, out.keys) {
            (Some(key), true) => println!("{key}"),
            (None, true) => keyless += 1,
            (_, false) => {
                shown += 1;
                print_row(shown, &r, &style)
            }
        },
    )?;
    if keyless > 0 {
        eprintln!("{keyless} without a key on INSPIRE");
    }
    match total {
        _ if out.keys => {}
        0 => eprintln!("No results"),
        _ => eprintln!("{} of {} results", heplio::count(n.into()), heplio::count(total)),
    }
    Ok(n > 0)
}

/// One paper, as the app's pane shows it
fn show(r: &Record) {
    let style = Style::new();
    let width = style.width;
    wrap(&heplio::plain(&r.title), width, usize::MAX).iter().for_each(|l| println!("{}", style.bold(l)));
    println!("{}", r.byline());
    let about = [r.date.clone(), r.journals.first().cloned(), r.arxiv.clone()];
    println!("{}\n", style.dim(&about.into_iter().flatten().collect::<Vec<_>>().join(" · ")));
    let mut rows: Vec<(&str, String)> = vec![("Key", r.texkey.clone().unwrap_or_default())];
    rows.push(("Date", r.date.clone().unwrap_or_default()));
    rows.extend(r.journals.iter().map(|j| ("Journal", j.clone())));
    if let Some(arxiv) = &r.arxiv {
        let categories = Some(r.categories.join(", ")).filter(|c| !c.is_empty());
        rows.push(("arXiv", format!("{arxiv}{}", categories.map(|c| format!(" [{c}]")).unwrap_or_default())));
    }
    rows.extend(r.dois.iter().map(|d| ("DOI", d.clone())));
    rows.push(("Report", r.report_numbers.join(", ")));
    rows.push(("Pages", r.pages.map(|p| p.to_string()).unwrap_or_default()));
    rows.push(("Type", r.document_types.join(", ")));
    rows.push(("Keywords", r.keywords.join(", ")));
    let without = r.citations_without_self.map(|s| format!(" · {} without self-citations", heplio::count(s)));
    let cited = r.citations.map(|n| format!("{}{}", heplio::count(n), without.unwrap_or_default()));
    rows.push(("Citations", cited.unwrap_or_default()));
    rows.push(("References", r.references.map(|n| heplio::count(n as u64)).unwrap_or_default()));
    rows.push(("INSPIRE", r.url()));
    for (title, value) in rows.iter().filter(|(_, v)| !v.is_empty()) {
        for (i, line) in wrap(value, width - 12, usize::MAX).iter().enumerate() {
            let title = if i == 0 { *title } else { "" };
            println!("{} {line}", style.dim(&format!("{title:<11}")));
        }
    }
    if let Some(abstract_) = &r.abstract_ {
        println!("\n{}", style.bold("Abstract"));
        wrap(&heplio::plain(abstract_), width, usize::MAX).iter().for_each(|l| println!("{l}"));
    }
    if !r.authors.is_empty() {
        println!("\n{}", style.bold(&format!("Authors ({})", heplio::count(r.author_count as u64))));
        r.collaborations.iter().for_each(|c| println!("{c} Collaboration"));
        for a in &r.authors {
            let affiliations = Some(a.affiliations.join("; ")).filter(|s| !s.is_empty());
            println!(
                "{}{}",
                a.full_name,
                style.dim(&affiliations.map(|s| format!(" · {s}")).unwrap_or_default())
            );
        }
    }
}

/// The one paper found, or else why not
fn one(mut found: Vec<Record>, id: &str) -> Option<Record> {
    match found.len() {
        1 => return found.pop(),
        0 => eprintln!("heplio: INSPIRE finds nothing for {}", id.trim()),
        _ => eprintln!("heplio: INSPIRE finds more than one paper for {}", id.trim()),
    }
    None
}

fn run(command: Command) -> Result<bool, String> {
    match command {
        Command::Search { query, sort, list: l } => {
            let q = heplio::query(&query.join(" "));
            list(&Query::new(q, sort.value()), &l)
        }
        Command::Show { id, out } => {
            let Some(r) = one(heplio::find(&id)?, &id) else { return Ok(false) };
            match (&r.texkey, out.keys, out.bibtex) {
                (Some(key), true, _) => println!("{key}"),
                (None, true, _) => {
                    eprintln!("heplio: {} has no key on INSPIRE", id.trim());
                    return Ok(false);
                }
                (_, _, true) => {
                    std::thread::sleep(PAUSE);
                    print!("{}", heplio::bibtex(r.recid)?);
                }
                _ => show(&r),
            }
            Ok(true)
        }
        Command::Refs { id, sort, list: l } => {
            let Some(r) = one(heplio::lookup(&id)?, &id) else { return Ok(false) };
            let q = r.references_query();
            std::thread::sleep(PAUSE);
            list(&Query::new(q, sort.value()), &l)
        }
        Command::Cites { id, sort, list: l } => {
            let Some(r) = one(heplio::lookup(&id)?, &id) else { return Ok(false) };
            let q = r.citations_query();
            std::thread::sleep(PAUSE);
            list(&Query::new(q, sort.value()), &l)
        }
        Command::Saved { number, list: l } => {
            let settings = settings::open().ok_or("Heplio's settings are not installed")?;
            let saved = settings::saved(&settings);
            match number {
                Some(n) => match n.checked_sub(1).and_then(|i| saved.get(i)) {
                    Some(query) => list(query, &l),
                    None => {
                        eprintln!("heplio: there is no saved query {n}");
                        Ok(false)
                    }
                },
                None if saved.is_empty() => {
                    eprintln!("No saved queries: the star in Heplio saves the query shown");
                    Ok(false)
                }
                None => {
                    let style = Style::new();
                    for (i, q) in saved.iter().enumerate() {
                        let sort =
                            heplio::SORTS.iter().find(|(s, _)| *s == q.sort).map_or(q.sort.as_str(), |s| s.1);
                        println!("{:>3}. {}  {}", i + 1, q.q, style.dim(sort));
                    }
                    Ok(true)
                }
            }
        }
    }
}

/// 0, 1 when nothing was found, 2 when it could not run
fn main() -> ExitCode {
    match run(Cli::parse().command) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("heplio: {e}");
            ExitCode::from(2)
        }
    }
}
