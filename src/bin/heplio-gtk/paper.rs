//! `PaperPane`: one paper, as INSPIRE has it: its title, authors, abstract, details, and the lists
//! it opens, its citations, references, and each author's papers. Its key is what the user copies,
//! to add it to a library

use crate::{RowAction, open_uri};
use adw::prelude::*;
use heplio::{Query, Record};
use relm4::factory::{DynamicIndex, FactoryComponent, FactorySender, FactoryVecDeque};
use relm4::prelude::*;

/// Authors shown before the row that opens the rest on INSPIRE
const AUTHORS: usize = 10;

fn boxed_list() -> gtk::ListBox {
    gtk::ListBox::builder().selection_mode(gtk::SelectionMode::None).css_classes(["boxed-list"]).build()
}

/// A section's heading
fn heading(title: &str) -> gtk::Label {
    gtk::Label::builder().label(title).xalign(0.0).css_classes(["heading"]).build()
}

/// A row of a list: a title and its value, which opens a list, a link, or nothing. A property's
/// title is its name, small, over its value; an author's is the name, over the affiliations
struct InfoRow {
    title: String,
    value: String,
    opens: Opens,
    property: bool,
}

#[derive(Debug, Clone)]
pub enum Opens {
    Nothing,
    /// A query, sorted by date
    Query(String),
    Uri(String),
}

#[relm4::factory]
impl FactoryComponent for InfoRow {
    type Init = (String, String, Opens, bool);
    type Input = ();
    type Output = Opens;
    type CommandOutput = ();
    type ParentWidget = gtk::ListBox;

    view! {
        adw::ActionRow {
            set_title: &self.title,
            set_subtitle: &self.value,
            set_use_markup: false,
            set_class_active: ("property", self.property),
            set_subtitle_selectable: matches!(self.opens, Opens::Nothing),
            set_activatable: !matches!(self.opens, Opens::Nothing),
            connect_activated[sender, opens = self.opens.clone()] => move |_| drop(sender.output(opens.clone())),
            add_suffix = &gtk::Image {
                set_visible: !matches!(self.opens, Opens::Nothing),
                set_icon_name: Some(if matches!(self.opens, Opens::Uri(_)) { "adw-external-link-symbolic" } else { "go-next-symbolic" }),
            },
        }
    }

    fn init_model(
        (title, value, opens, property): Self::Init,
        _: &DynamicIndex,
        _: FactorySender<Self>,
    ) -> Self {
        InfoRow { title, value, opens, property }
    }
}

pub struct PaperPane {
    pub record: Record,
    title: String,
    abstract_: String,
    /// Whether the whole record, with its details, is being loaded
    loading: bool,
    counts: FactoryVecDeque<InfoRow>,
    details: FactoryVecDeque<InfoRow>,
    authors: FactoryVecDeque<InfoRow>,
}

#[derive(Debug)]
pub enum Msg {
    Row(RowAction),
    Open(Opens),
}

#[derive(Debug)]
pub enum Output {
    Toast(String),
    Row(RowAction, Box<Record>),
    Show(Query),
}

#[derive(Debug)]
pub enum Cmd {
    Loaded(Result<Record, String>),
}

impl PaperPane {
    /// The rows, from the record
    fn fill(&mut self) {
        let r = &self.record;
        self.title = heplio::plain(&r.title);
        self.abstract_ = r.abstract_.as_deref().map(heplio::plain).unwrap_or_default();
        let mut counts = self.counts.guard();
        counts.clear();
        if let Some(n) = r.citations {
            let without =
                r.citations_without_self.map(|s| format!(" · {} without self-citations", heplio::count(s)));
            let value = format!("{}{}", heplio::count(n), without.unwrap_or_default());
            counts.push_back(("Citations".into(), value, Opens::Query(r.citations_query()), true));
        }
        if let Some(n) = r.references {
            counts.push_back((
                "References".into(),
                heplio::count(n as u64),
                Opens::Query(r.references_query()),
                true,
            ));
        }
        drop(counts);
        let mut details = self.details.guard();
        details.clear();
        let mut add = |title: &str, value: Option<String>, opens: Opens| {
            if let Some(value) = value.filter(|v| !v.is_empty()) {
                details.push_back((title.into(), value, opens, true));
            }
        };
        add("Key", r.texkey.clone(), Opens::Nothing);
        add("Date", r.date.clone(), Opens::Nothing);
        for journal in &r.journals {
            add("Journal", Some(journal.clone()), Opens::Nothing);
        }
        if let Some(arxiv) = &r.arxiv {
            let categories =
                Some(r.categories.join(", ")).filter(|c| !c.is_empty()).map(|c| format!(" [{c}]"));
            let value = format!("{arxiv}{}", categories.unwrap_or_default());
            add("arXiv", Some(value), Opens::Uri(r.arxiv_url().unwrap_or_default()));
        }
        for doi in &r.dois {
            add("DOI", Some(doi.clone()), Opens::Uri(format!("https://doi.org/{doi}")));
        }
        add("Report Numbers", Some(r.report_numbers.join(", ")), Opens::Nothing);
        add("Pages", r.pages.map(|n| n.to_string()), Opens::Nothing);
        add("Type", Some(r.document_types.join(", ")), Opens::Nothing);
        add("Keywords", Some(r.keywords.join(", ")), Opens::Nothing);
        drop(details);
        let mut authors = self.authors.guard();
        authors.clear();
        for c in &r.collaborations {
            authors.push_back((
                c.clone(),
                "Collaboration".into(),
                Opens::Query(format!("cn \"{c}\"")),
                false,
            ));
        }
        for a in r.authors.iter().take(AUTHORS) {
            authors.push_back((
                a.full_name.clone(),
                a.affiliations.join("; "),
                Opens::Query(a.query()),
                false,
            ));
        }
        if r.author_count > AUTHORS && r.authors.len() > 1 {
            let more = format!("{} more on INSPIRE", heplio::count((r.author_count - AUTHORS) as u64));
            authors.push_back((more, String::new(), Opens::Uri(r.url()), false));
        }
    }

    /// The authors, as a line: the first 10, and how many more
    fn names(&self) -> String {
        let r = &self.record;
        let names: Vec<String> =
            r.authors.iter().take(AUTHORS).map(|a| heplio::short_name(&a.full_name)).collect();
        let more = match r.author_count.saturating_sub(names.len()) {
            0 => String::new(),
            n => format!(" and {} more", heplio::count(n as u64)),
        };
        let names = format!("{}{more}", names.join(", "));
        match r.collaborations.is_empty() {
            true => names,
            false => format!("{} · {names}", r.byline()),
        }
    }

    fn info(&self) -> String {
        let r = &self.record;
        let parts = [r.date.clone(), r.journals.first().cloned(), r.arxiv.clone()];
        parts.into_iter().flatten().collect::<Vec<_>>().join(" · ")
    }
}

#[relm4::component(pub)]
impl Component for PaperPane {
    type Init = Record;
    type Input = Msg;
    type Output = Output;
    type CommandOutput = Cmd;

    view! {
        adw::ToolbarView {
            // The title is the pane's heading: in the header bar it would be cut short
            add_top_bar = &adw::HeaderBar {
                set_show_title: false,
                pack_start = &adw::Spinner {
                    #[watch]
                    set_visible: model.loading,
                },
            },
            #[wrap(Some)]
            set_content = &gtk::ScrolledWindow {
                set_hscrollbar_policy: gtk::PolicyType::Never,
                adw::Clamp {
                    set_maximum_size: 720,
                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 24,
                        set_margin_top: 24,
                        set_margin_bottom: 24,
                        set_margin_start: 12,
                        set_margin_end: 12,
                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_spacing: 6,
                            gtk::Label {
                                set_wrap: true,
                                set_xalign: 0.0,
                                add_css_class: "title-2",
                                #[watch]
                                set_label: &model.title,
                            },
                            gtk::Label {
                                set_wrap: true,
                                set_xalign: 0.0,
                                #[watch]
                                set_label: &model.names(),
                            },
                            gtk::Label {
                                set_wrap: true,
                                set_xalign: 0.0,
                                add_css_class: "dim-label",
                                #[watch]
                                set_label: &model.info(),
                            },
                            // Wrapped in a narrow pane
                            adw::WrapBox {
                                set_child_spacing: 12,
                                set_line_spacing: 12,
                                set_margin_top: 12,
                                append = &gtk::Button {
                                    set_label: "Copy Key",
                                    set_tooltip_text: Some("Copy INSPIRE's citation key"),
                                    add_css_class: "pill",
                                    add_css_class: "suggested-action",
                                    #[watch]
                                    set_visible: model.record.texkey.is_some(),
                                    connect_clicked => Msg::Row(RowAction::CopyKey),
                                },
                                append = &gtk::Button {
                                    set_label: "Copy BibTeX",
                                    add_css_class: "pill",
                                    connect_clicked => Msg::Row(RowAction::CopyBibtex),
                                },
                                append = &gtk::Button {
                                    set_label: "PDF",
                                    set_tooltip_text: Some("Preview the PDF from arXiv"),
                                    add_css_class: "pill",
                                    #[watch]
                                    set_visible: model.record.arxiv.is_some(),
                                    connect_clicked => Msg::Row(RowAction::Preview),
                                },
                                append = &gtk::Button {
                                    set_label: "INSPIRE",
                                    add_css_class: "pill",
                                    connect_clicked => Msg::Row(RowAction::OpenInspire),
                                },
                            },
                        },
                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_spacing: 12,
                            #[watch]
                            set_visible: !model.abstract_.is_empty(),
                            heading("Abstract"),
                            gtk::Label {
                                set_wrap: true,
                                set_xalign: 0.0,
                                set_selectable: true,
                                #[watch]
                                set_label: &model.abstract_,
                            },
                        },
                        #[local_ref]
                        counts -> gtk::ListBox {
                            #[watch]
                            set_visible: !model.counts.is_empty(),
                        },
                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_spacing: 12,
                            #[watch]
                            set_visible: !model.details.is_empty(),
                            heading("Details"),
                            #[local_ref]
                            details -> gtk::ListBox {},
                        },
                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_spacing: 12,
                            #[watch]
                            set_visible: !model.authors.is_empty(),
                            heading("Authors"),
                            #[local_ref]
                            authors -> gtk::ListBox {},
                        },
                    },
                },
            },
        }
    }

    fn init(record: Record, root: Self::Root, sender: ComponentSender<Self>) -> ComponentParts<Self> {
        let rows =
            || FactoryVecDeque::builder().launch(boxed_list()).forward(sender.input_sender(), Msg::Open);
        let recid = record.recid;
        let mut model = PaperPane {
            record,
            title: String::new(),
            abstract_: String::new(),
            loading: true,
            counts: rows(),
            details: rows(),
            authors: rows(),
        };
        model.fill();
        let (counts, details, authors) =
            (model.counts.widget(), model.details.widget(), model.authors.widget());
        let widgets = view_output!();
        // The list's record has only the first author, and no details
        sender.spawn_oneshot_command(move || Cmd::Loaded(heplio::paper(recid)));
        ComponentParts { model, widgets }
    }

    fn update(&mut self, msg: Msg, sender: ComponentSender<Self>, root: &Self::Root) {
        match msg {
            Msg::Row(action) => drop(sender.output(Output::Row(action, Box::new(self.record.clone())))),
            Msg::Open(Opens::Query(q)) => drop(sender.output(Output::Show(Query::new(q, "mostrecent")))),
            Msg::Open(Opens::Uri(uri)) => open_uri(&uri, root),
            Msg::Open(Opens::Nothing) => {}
        }
    }

    fn update_cmd(&mut self, cmd: Cmd, sender: ComponentSender<Self>, _: &Self::Root) {
        let Cmd::Loaded(result) = cmd;
        self.loading = false;
        match result {
            Ok(record) => {
                self.record = record;
                self.fill();
            }
            Err(e) => drop(sender.output(Output::Toast(e))),
        }
    }
}
