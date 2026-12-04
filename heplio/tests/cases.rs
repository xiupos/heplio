//! The examples of `spec/cases.json`, which every Heplio program runs

use heplio::{Query, Record};
use serde_json::{Value, json};

fn cases(section: &str) -> Vec<Value> {
    static CASES: std::sync::LazyLock<Value> = std::sync::LazyLock::new(|| {
        serde_json::from_str(include_str!("../../spec/cases.json")).expect("cases.json is JSON")
    });
    CASES[section].as_array().unwrap_or_else(|| panic!("no section {section}")).clone()
}

fn s(v: &Value) -> &str {
    v.as_str().unwrap()
}

fn query(v: &Value) -> Query {
    Query::new(s(&v[0]), s(&v[1]))
}

#[test]
fn query_typed() {
    for c in cases("query") {
        assert_eq!(heplio::query(s(&c[0])), s(&c[1]), "{c}");
    }
}

#[test]
fn urls() {
    for c in cases("urls") {
        let url = if let Some(l) = c.get("list") {
            heplio::list_url(&query(l), l[2].as_u64().unwrap() as u32)
        } else if let Some(l) = c.get("list_bibtex") {
            heplio::list_bibtex_url(&query(l), l[2].as_u64().unwrap() as u32)
        } else if let Some(recid) = c.get("paper") {
            heplio::paper_url(recid.as_u64().unwrap())
        } else if let Some(recid) = c.get("bibtex") {
            heplio::bibtex_url(recid.as_u64().unwrap())
        } else if let Some(arxiv) = c.get("pdf") {
            heplio::pdf_url(s(arxiv))
        } else {
            query(&c["site"]).url()
        };
        assert_eq!(url, s(&c["expect"]), "{}", c["about"]);
    }
}

#[test]
fn bibtex_entries() {
    for c in cases("bibtex_entries") {
        let expect: Vec<&str> = c["expect"].as_array().unwrap().iter().map(s).collect();
        assert_eq!(heplio::bibtex_entries(s(&c["text"])), expect, "{}", c["about"]);
    }
}

#[test]
fn pdf_names() {
    for c in cases("pdf_names") {
        assert_eq!(heplio::pdf_name(s(&c[0])), s(&c[1]), "{c}");
    }
}

#[test]
fn paging() {
    for c in cases("paging") {
        let more = heplio::has_more(c["total"].as_u64().unwrap(), c["page"].as_u64().unwrap() as u32);
        assert_eq!(more, c["more"], "{c}");
    }
}

#[test]
fn short_names() {
    for c in cases("short_names") {
        assert_eq!(heplio::short_name(s(&c[0])), s(&c[1]), "{c}");
    }
}

#[test]
fn counts() {
    for c in cases("counts") {
        assert_eq!(heplio::count(c[0].as_u64().unwrap()), s(&c[1]), "{c}");
    }
}

/// A record as the cases write it, with only the keys `expect` has
fn written(r: &Record, expect: &Value) -> Value {
    let authors: Vec<Value> =
        r.authors.iter().map(|a| json!([a.full_name, a.query(), a.affiliations])).collect();
    let all = json!({
        "recid": r.recid, "title": r.title, "byline": r.byline(), "date": r.date, "arxiv": r.arxiv,
        "categories": r.categories, "dois": r.dois, "texkey": r.texkey, "citations": r.citations,
        "citations_without_self": r.citations_without_self, "journals": r.journals, "pages": r.pages,
        "references": r.references, "document_types": r.document_types, "keywords": r.keywords,
        "report_numbers": r.report_numbers, "authors": authors,
    });
    expect.as_object().unwrap().keys().map(|k| (k.clone(), all[k].clone())).collect()
}

#[test]
fn records() {
    for c in cases("records") {
        let record = Record::from_hit(&c["hit"]);
        match (&record, &c["expect"]) {
            (None, Value::Null) => {}
            (Some(r), expect) if !expect.is_null() => {
                assert_eq!(written(r, expect), *expect, "{}", c["about"])
            }
            _ => panic!("{}: {record:?}", c["about"]),
        }
    }
}

#[test]
fn search_answer() {
    let hit = cases("records")[1]["hit"].clone();
    let text = json!({ "hits": { "total": 7, "hits": [hit, { "metadata": {} }] } }).to_string();
    let (total, records) = heplio::parse(&text).unwrap();
    assert_eq!((total, records.len()), (7, 1));
    assert!(heplio::parse("<html>").is_err());
}

#[test]
fn toggle() {
    for c in cases("toggle") {
        let mut saved: Vec<Query> = c["saved"].as_array().unwrap().iter().map(query).collect();
        heplio::toggle(&mut saved, &query(&c["query"]));
        let expect: Vec<Query> = c["expect"].as_array().unwrap().iter().map(query).collect();
        assert_eq!(saved, expect, "{c}");
    }
}

#[test]
fn plain() {
    for c in cases("plain") {
        assert_eq!(heplio::plain(s(&c[0])), s(&c[1]), "{c}");
    }
}
