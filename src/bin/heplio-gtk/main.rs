//! `heplio-gtk`: INSPIRE-HEP's search for GNOME, in three panes as GNOME's mail apps have them: the
//! places (INSPIRE, and the saved queries), the query's papers, and the paper chosen

mod paper;
mod preview;

use adw::prelude::*;
use gtk::{gdk, gio, glib};
use heplio::{Query, Record, settings};
use paper::PaperPane;
use relm4::actions::{AccelsPlus, RelmAction, RelmActionGroup};
use relm4::factory::{DynamicIndex, FactoryComponent, FactorySender, FactoryVecDeque};
use relm4::prelude::*;
use relm4::typed_view::list::{RelmListItem, TypedListView};
use std::path::{Path, PathBuf};

const APP_ID: &str = settings::ID;

relm4::new_action_group!(WindowActions, "win");
relm4::new_stateless_action!(SearchAction, WindowActions, "search");
relm4::new_stateless_action!(SaveAction, WindowActions, "save");
relm4::new_stateless_action!(CopyKeyAction, WindowActions, "copy-key");
relm4::new_stateless_action!(TipsAction, WindowActions, "tips");
relm4::new_stateless_action!(AboutAction, WindowActions, "about");
relm4::new_stateless_action!(QuitAction, WindowActions, "quit");

/// Opens a link in the browser
pub fn open_uri(uri: &str, parent: &impl IsA<gtk::Widget>) {
    let window = parent.root().and_downcast::<gtk::Window>();
    gtk::UriLauncher::new(uri).launch(window.as_ref(), gio::Cancellable::NONE, |_| {});
}

/// Opens a file in the app the user has for it
pub fn open_file(path: &Path, parent: &impl IsA<gtk::Widget>) {
    let window = parent.root().and_downcast::<gtk::Window>();
    let launcher = gtk::FileLauncher::new(Some(&gio::File::for_path(path)));
    launcher.launch(window.as_ref(), gio::Cancellable::NONE, |_| {});
}

/// A menu that opens at the pointer on a right click, or on a long press with a finger. Kept by
/// `widget`, which drops it with its children
fn context_menu(widget: &impl IsA<gtk::Widget>) -> gtk::PopoverMenu {
    let menu = gtk::PopoverMenu::from_model(None::<&gio::MenuModel>);
    menu.set_parent(widget);
    menu.set_has_arrow(false);
    menu.set_halign(gtk::Align::Start);
    let m = menu.clone();
    let show = move |x: f64, y: f64| {
        m.set_pointing_to(Some(&gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
        m.popup();
    };
    let click = gtk::GestureClick::builder().button(gdk::BUTTON_SECONDARY).build();
    let s = show.clone();
    click.connect_pressed(move |g, _, x, y| {
        g.set_state(gtk::EventSequenceState::Claimed);
        s(x, y);
    });
    let press = gtk::GestureLongPress::builder().touch_only(true).build();
    press.connect_pressed(move |g, x, y| {
        g.set_state(gtk::EventSequenceState::Claimed);
        show(x, y);
    });
    widget.add_controller(click);
    widget.add_controller(press);
    menu
}

/// A menu's sections of items, each a label, an action, and the action's text
fn menu(sections: &[&[(&str, &str, &str)]]) -> gio::Menu {
    let menu = gio::Menu::new();
    for items in sections.iter().filter(|s| !s.is_empty()) {
        let section = gio::Menu::new();
        for (label, action, target) in *items {
            let item = gio::MenuItem::new(Some(label), None);
            item.set_action_and_target_value(Some(action), Some(&target.to_variant()));
            section.append_item(&item);
        }
        menu.append_section(None, &section);
    }
    menu
}

/// What a row of the list, or the paper pane, does with a paper
#[derive(Debug, Clone, Copy)]
pub enum RowAction {
    /// Puts it in the pane, and shows its PDF over the window, or hides that
    Preview,
    CopyKey,
    CopyBibtex,
    OpenInspire,
    OpenArxiv,
}

fn sort_name(sort: &str) -> &str {
    heplio::SORTS.iter().find(|(s, _)| *s == sort).map_or(sort, |(_, name)| name)
}

/// A place of the sidebar: INSPIRE, or a saved query, by its index
struct PlaceRow {
    saved: Option<(usize, Query)>,
}

#[relm4::factory]
impl FactoryComponent for PlaceRow {
    type Init = Option<(usize, Query)>;
    type Input = ();
    type Output = ();
    type CommandOutput = ();
    type ParentWidget = gtk::ListBox;

    view! {
        gtk::ListBoxRow {
            // The kind of row, for the sidebar's heading
            set_widget_name: if self.saved.is_some() { "saved" } else { "inspire" },
            set_tooltip_text: self.saved.as_ref().map(|(_, q)| format!("{}\n{}", q.q, sort_name(&q.sort))).as_deref(),
            #[name = "inner"]
            gtk::Box {
                set_spacing: 12,
                gtk::Image {
                    set_icon_name: Some("system-search-symbolic"),
                    set_visible: self.saved.is_none(),
                },
                gtk::Label {
                    set_label: self.saved.as_ref().map_or("INSPIRE", |(_, q)| q.q.as_str()),
                    set_xalign: 0.0,
                    set_hexpand: true,
                    set_ellipsize: gtk::pango::EllipsizeMode::End,
                },
            },
        }
    }

    fn init_model(saved: Self::Init, _: &DynamicIndex, _: FactorySender<Self>) -> Self {
        PlaceRow { saved }
    }

    fn init_widgets(
        &mut self,
        _: &DynamicIndex,
        root: Self::Root,
        _: &gtk::ListBoxRow,
        _: FactorySender<Self>,
    ) -> Self::Widgets {
        let widgets = view_output!();
        if let Some((i, _)) = &self.saved {
            let i = i.to_string();
            let items: &[_] = &[("Remove", "win.query-remove", i.as_str())];
            context_menu(&widgets.inner).set_menu_model(Some(&menu(&[items])));
        }
        widgets
    }
}

/// A paper of the list, with what its row shows, made once
struct PaperItem {
    record: Record,
    title: String,
    subtitle: String,
    abstract_: String,
}

impl PaperItem {
    fn new(record: Record) -> Self {
        let citations = record.citations.map(|n| match n {
            1 => "1 citation".to_owned(),
            n => format!("{} citations", heplio::count(n)),
        });
        let subtitle = [Some(record.byline()), record.date.clone(), citations];
        // The start is enough for two lines, and is quicker to make
        let start: String = record.abstract_.as_deref().unwrap_or_default().chars().take(400).collect();
        PaperItem {
            title: heplio::plain(&record.title),
            subtitle: subtitle
                .into_iter()
                .flatten()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" · "),
            abstract_: heplio::plain(&start),
            record,
        }
    }
}

struct PaperWidgets {
    title: gtk::Label,
    subtitle: gtk::Label,
    abstract_: gtk::Label,
    menu: gtk::PopoverMenu,
}

impl RelmListItem for PaperItem {
    type Root = gtk::Box;
    type Widgets = PaperWidgets;

    fn setup(_: &gtk::ListItem) -> (gtk::Box, PaperWidgets) {
        relm4::view! {
            root = gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 2,
                set_margin_top: 8,
                set_margin_bottom: 8,
                set_margin_start: 6,
                set_margin_end: 6,
                #[name = "title"]
                gtk::Label {
                    set_xalign: 0.0,
                    set_wrap: true,
                    set_lines: 3,
                    set_ellipsize: gtk::pango::EllipsizeMode::End,
                },
                #[name = "subtitle"]
                gtk::Label {
                    set_xalign: 0.0,
                    set_ellipsize: gtk::pango::EllipsizeMode::End,
                    add_css_class: "dim-label",
                    add_css_class: "caption",
                },
                #[name = "abstract_"]
                gtk::Label {
                    set_xalign: 0.0,
                    set_wrap: true,
                    set_lines: 2,
                    set_ellipsize: gtk::pango::EllipsizeMode::End,
                    set_margin_top: 2,
                    add_css_class: "dim-label",
                    add_css_class: "caption",
                },
            }
        }
        let menu = context_menu(&root);
        (root, PaperWidgets { title, subtitle, abstract_, menu })
    }

    fn bind(&mut self, w: &mut PaperWidgets, root: &mut gtk::Box) {
        // Named by its recid, so that the space bar finds the row with the focus
        root.set_widget_name(&self.record.recid.to_string());
        w.title.set_label(&self.title);
        w.subtitle.set_label(&self.subtitle);
        w.abstract_.set_label(&self.abstract_);
        w.abstract_.set_visible(!self.abstract_.is_empty());
        let recid = self.record.recid.to_string();
        let r = recid.as_str();
        let key: &[_] =
            if self.record.texkey.is_some() { &[("Copy Key", "win.paper-copy-key", r)] } else { &[] };
        let copy: Vec<_> = key.iter().copied().chain([("Copy BibTeX", "win.paper-copy-bibtex", r)]).collect();
        let arxiv: &[_] = match self.record.arxiv {
            Some(_) => &[("Preview PDF", "win.paper-preview", r), ("Open on arXiv", "win.paper-arxiv", r)],
            None => &[],
        };
        let open: Vec<_> = arxiv[..arxiv.len().min(1)]
            .iter()
            .copied()
            .chain([("Open on INSPIRE", "win.paper-inspire", r)])
            .chain(arxiv.iter().skip(1).copied())
            .collect();
        w.menu.set_menu_model(Some(&menu(&[&copy, &open])));
    }
}

/// What the list shows
#[derive(Debug, Clone, PartialEq)]
enum State {
    /// Nothing searched yet
    Start,
    Loading,
    Failed(String),
    /// The pages loaded, of how many papers in all
    Shown {
        pages: u32,
        total: u64,
    },
}

struct App {
    settings: gio::Settings,
    saved: Vec<Query>,
    places: FactoryVecDeque<PlaceRow>,
    /// The query of the list, and what it shows
    query: Option<Query>,
    state: State,
    /// Whether the next page is being loaded
    more: bool,
    /// Each search is numbered, so that an answer to one replaced by another is dropped
    search: u32,
    list: TypedListView<PaperItem, gtk::SingleSelection>,
    paper: Option<Controller<PaperPane>>,
    previewer: Option<preview::Previewer>,
    /// The PDFs downloaded to preview, of this session: the folder is emptied at startup
    pdfs: PathBuf,
    /// The paper whose PDF is being downloaded to show, unless another was asked for since
    wanted: Option<u64>,
}

#[derive(Debug)]
enum Msg {
    /// The field's text
    Search(String),
    /// A query to show: a paper's citations, references, or author's papers, or a saved query
    Show(Query),
    /// The order in the settings changed
    Sort,
    /// The saved queries in the settings changed
    Saved,
    /// Saves the query shown, or removes it if it is saved
    ToggleSaved,
    RemoveSaved(usize),
    /// The next page, at the end of the list
    More,
    Retry,
    /// A row of the sidebar: INSPIRE, then the saved queries
    Place(usize),
    /// A row of the list, by its place
    Open(u32),
    /// What to do with a paper of the list, by its recid, or the pane's
    Row(RowAction, String),
    PaneRow(RowAction, Box<Record>),
    /// Copies the key of the paper in the pane
    CopyKey,
    /// Opens the paper before or after the one shown (-1, 1: the previewer's arrow keys), and
    /// previews it
    Step(i32),
    FocusSearch,
    Tips,
    About,
    Toast(String),
}

#[derive(Debug)]
enum Cmd {
    /// A page of a search, by the search's number
    Page(u32, u32, Result<(u64, Vec<Record>), String>),
    Bibtex(Result<String, String>),
    /// A paper's PDF, by its recid, and where to keep it
    Pdf(u64, PathBuf, Result<Vec<u8>, String>),
}

impl App {
    /// The list's page: what to search, loading, failed, no results, or the list
    fn page(&self) -> &'static str {
        match &self.state {
            State::Start => "start",
            State::Loading => "loading",
            State::Failed(_) => "failed",
            State::Shown { total: 0, .. } => "no-results",
            State::Shown { .. } => "list",
        }
    }

    fn error(&self) -> String {
        match &self.state {
            State::Failed(e) => glib::markup_escape_text(e).into(),
            _ => String::new(),
        }
    }

    fn results(&self) -> String {
        match &self.state {
            State::Shown { total: 1, .. } => "1 result".into(),
            State::Shown { total, .. } => format!("{} results", heplio::count(*total)),
            _ => String::new(),
        }
    }

    fn is_saved(&self) -> bool {
        self.query.as_ref().is_some_and(|q| self.saved.contains(q))
    }

    /// Searches INSPIRE for the query, from its first page, and shows it in the field, the sort,
    /// and the sidebar
    fn start(&mut self, widgets: &AppWidgets, sender: &ComponentSender<Self>, query: Query) {
        widgets.field.set_text(&query.q);
        self.query = Some(query.clone());
        // The sort is the query's; its change then searches nothing more, as it is the same
        self.settings.set_string("sort", &query.sort).ok();
        self.select_place(widgets);
        self.search += 1;
        self.state = State::Loading;
        self.more = false;
        self.list.clear();
        let search = self.search;
        sender.spawn_oneshot_command(move || Cmd::Page(search, 1, heplio::search(&query, 1)));
    }

    /// Selects the saved query shown, or else INSPIRE
    fn select_place(&self, widgets: &AppWidgets) {
        let saved = self.query.as_ref().and_then(|q| self.saved.iter().position(|s| s == q));
        let row = widgets.places.row_at_index(saved.map_or(0, |i| i as i32 + 1));
        widgets.places.select_row(row.as_ref());
    }

    fn write_saved(&self) {
        settings::set_saved(&self.settings, &self.saved);
    }

    fn fill_places(&mut self, widgets: &AppWidgets) {
        let mut places = self.places.guard();
        places.clear();
        places.push_back(None);
        self.saved.iter().cloned().enumerate().for_each(|s| drop(places.push_back(Some(s))));
        drop(places);
        // The factory names a row after inserting it: the headings are made again from the names
        widgets.places.invalidate_headers();
        self.select_place(widgets);
    }

    fn row_action(
        &mut self,
        widgets: &AppWidgets,
        sender: &ComponentSender<Self>,
        window: &adw::ApplicationWindow,
        action: RowAction,
        r: &Record,
    ) {
        let root = &widgets.toasts;
        match action {
            RowAction::Preview => {
                if let Some(position) = self.position(r.recid) {
                    self.put(widgets, sender, position);
                }
                self.preview(widgets, sender, window, r, true);
            }
            RowAction::CopyKey => match &r.texkey {
                Some(key) => {
                    WidgetExt::display(root).clipboard().set_text(key);
                    toast(root, &format!("{key} copied"));
                }
                None => toast(root, "It has no key on INSPIRE"),
            },
            RowAction::CopyBibtex => {
                let recid = r.recid;
                sender.spawn_oneshot_command(move || Cmd::Bibtex(heplio::bibtex(recid)));
            }
            RowAction::OpenInspire => open_uri(&r.url(), root),
            RowAction::OpenArxiv => r.arxiv_url().iter().for_each(|url| open_uri(url, root)),
        }
    }

    /// Where a paper is in the list
    fn position(&self, recid: u64) -> Option<u32> {
        (0..self.list.len()).find(|&i| self.list.get(i).is_some_and(|p| p.borrow().record.recid == recid))
    }

    /// Shows the list's paper in the pane, unless it shows it already, and selects it, staying
    /// where the window is: for previews
    fn put(&mut self, widgets: &AppWidgets, sender: &ComponentSender<Self>, position: u32) {
        let Some(record) = self.list.get(position).map(|p| p.borrow().record.clone()) else { return };
        if self.paper.as_ref().is_none_or(|p| p.model().record.recid != record.recid) {
            let pane = PaperPane::builder().launch(record).forward(sender.input_sender(), |o| match o {
                paper::Output::Toast(text) => Msg::Toast(text),
                paper::Output::Row(action, record) => Msg::PaneRow(action, record),
                paper::Output::Show(query) => Msg::Show(query),
            });
            // The focus in the pane gone is not left to the new one, whose selectable labels would
            // take it, all selected
            let root = widgets.paper_page.root();
            if root.as_ref().and_then(|r| r.focus()).is_some_and(|f| f.is_ancestor(&widgets.paper_page)) {
                root.iter().for_each(|r| r.set_focus(None::<&gtk::Widget>));
            }
            widgets.paper_page.set_child(Some(pane.widget()));
            self.paper = Some(pane);
        }
        self.list.selection_model.set_selected(position);
    }

    /// Shows a paper's PDF over the window once it is downloaded, or hides it if `toggle` and it is
    /// shown. Without the previewer, the PDF opens in the browser
    fn preview(
        &mut self,
        widgets: &AppWidgets,
        sender: &ComponentSender<Self>,
        window: &adw::ApplicationWindow,
        r: &Record,
        toggle: bool,
    ) {
        let Some(arxiv) = r.arxiv.clone() else { return toast(&widgets.toasts, "It has no PDF on arXiv") };
        let Some(previewer) = &self.previewer else { return open_uri(&heplio::pdf_url(&arxiv), window) };
        let file = self.pdfs.join(heplio::pdf_name(&arxiv));
        if file.exists() {
            preview::show(previewer, window.upcast_ref(), &file, toggle);
            self.wanted = None;
            return;
        }
        self.wanted = Some(r.recid);
        toast(&widgets.toasts, "Downloading the PDF…");
        let recid = r.recid;
        sender.spawn_oneshot_command(move || Cmd::Pdf(recid, file, heplio::pdf(&arxiv)));
    }

    fn show_list(&self, widgets: &AppWidgets) {
        widgets.outer.set_show_content(true);
        widgets.inner.set_show_content(false);
    }
}

fn placeholder() -> adw::ToolbarView {
    relm4::view! {
        view = adw::ToolbarView {
            add_top_bar = &adw::HeaderBar {
                set_show_title: false,
            },
            #[wrap(Some)]
            set_content = &adw::StatusPage {
                set_icon_name: Some("x-office-document-symbolic"),
                set_title: "No Paper Selected",
            },
        }
    }
    view
}

/// The orders, as choices of `win.sort`
fn sort_menu() -> gio::Menu {
    let menu = gio::Menu::new();
    for (sort, label) in heplio::SORTS {
        let item = gio::MenuItem::new(Some(label), None);
        item.set_action_and_target_value(Some("win.sort"), Some(&sort.to_variant()));
        menu.append_item(&item);
    }
    menu
}

fn toast(overlay: &adw::ToastOverlay, text: &str) {
    overlay.add_toast(adw::Toast::builder().title(text).priority(adw::ToastPriority::High).build());
}

#[relm4::component]
impl Component for App {
    type Init = ();
    type Input = Msg;
    type Output = ();
    type CommandOutput = Cmd;

    view! {
        #[root]
        window = adw::ApplicationWindow {
            set_title: Some("Heplio"),
            #[name = "toasts"]
            adw::ToastOverlay {
                #[name = "outer"]
                adw::NavigationSplitView {
                    set_min_sidebar_width: 200.0,
                    set_max_sidebar_width: 260.0,
                    set_show_content: true,
                    #[wrap(Some)]
                    set_sidebar = &adw::NavigationPage {
                        set_title: "Heplio",
                        #[wrap(Some)]
                        set_child = &adw::ToolbarView {
                            add_top_bar = &adw::HeaderBar {
                                pack_end = &gtk::MenuButton {
                                    set_icon_name: "open-menu-symbolic",
                                    set_tooltip_text: Some("Main Menu"),
                                    set_menu_model: Some(&main_menu),
                                },
                            },
                            #[wrap(Some)]
                            set_content = &gtk::ScrolledWindow {
                                set_hscrollbar_policy: gtk::PolicyType::Never,
                                #[local_ref]
                                places -> gtk::ListBox {
                                    add_css_class: "navigation-sidebar",
                                    // A heading over the first saved query
                                    set_header_func: |row, before| {
                                        let first = row.widget_name() == "saved"
                                            && before.is_none_or(|b| b.widget_name() != "saved");
                                        let label = gtk::Label::builder().label("Saved").xalign(0.0).margin_top(12).margin_start(12);
                                        row.set_header(first.then(|| label.css_classes(["heading", "dim-label"]).build()).as_ref());
                                    },
                                    connect_row_activated[sender] => move |_, row| sender.input(Msg::Place(row.index() as usize)),
                                },
                            },
                        },
                    },
                    #[wrap(Some)]
                    set_content = &adw::NavigationPage {
                        set_title: "Heplio",
                        #[wrap(Some)]
                        set_child: inner = &adw::NavigationSplitView {
                            set_min_sidebar_width: 320.0,
                            set_max_sidebar_width: 480.0,
                            set_sidebar_width_fraction: 0.42,
                            #[wrap(Some)]
                            set_sidebar = &adw::NavigationPage {
                                set_title: "INSPIRE",
                                #[wrap(Some)]
                                set_child = &adw::ToolbarView {
                                    add_top_bar = &adw::HeaderBar {
                                        #[wrap(Some)]
                                        set_title_widget = &adw::WindowTitle {
                                            set_title: "INSPIRE",
                                            #[watch]
                                            set_subtitle: &model.results(),
                                        },
                                        pack_start = &gtk::Button {
                                            #[watch]
                                            set_icon_name: if model.is_saved() { "starred-symbolic" } else { "non-starred-symbolic" },
                                            #[watch]
                                            set_tooltip_text: Some(if model.is_saved() { "Remove Saved Query" } else { "Save Query" }),
                                            #[watch]
                                            set_sensitive: model.query.is_some(),
                                            connect_clicked => Msg::ToggleSaved,
                                        },
                                        pack_end = &gtk::MenuButton {
                                            set_icon_name: "view-sort-descending-symbolic",
                                            set_tooltip_text: Some("Sort"),
                                            set_menu_model: Some(&sort_menu()),
                                        },
                                    },
                                    add_top_bar: field = &gtk::SearchEntry {
                                        set_placeholder_text: Some("Search INSPIRE"),
                                        set_margin_start: 12,
                                        set_margin_end: 12,
                                        set_margin_bottom: 6,
                                        connect_activate[sender] => move |f| sender.input(Msg::Search(f.text().into())),
                                    },
                                    #[wrap(Some)]
                                    set_content = &gtk::Stack {
                                        add_named[Some("list")] = &gtk::Overlay {
                                            #[wrap(Some)]
                                            set_child: scroll = &gtk::ScrolledWindow {
                                                set_hscrollbar_policy: gtk::PolicyType::Never,
                                                connect_edge_reached[sender] => move |_, edge| if edge == gtk::PositionType::Bottom {
                                                    sender.input(Msg::More)
                                                },
                                                #[local_ref]
                                                list -> gtk::ListView {
                                                    add_css_class: "navigation-sidebar",
                                                    set_single_click_activate: true,
                                                    connect_activate[sender] => move |_, position| sender.input(Msg::Open(position)),
                                                },
                                            },
                                            // The next page, being loaded
                                            add_overlay = &adw::Spinner {
                                                set_halign: gtk::Align::Center,
                                                set_valign: gtk::Align::End,
                                                set_margin_bottom: 12,
                                                set_width_request: 24,
                                                set_height_request: 24,
                                                #[watch]
                                                set_visible: model.more,
                                            },
                                        },
                                        add_named[Some("start")] = &adw::StatusPage {
                                            set_icon_name: Some("system-search-symbolic"),
                                            set_title: "Search INSPIRE",
                                            set_description: Some(&format!(
                                                "By title, author, arXiv number, DOI, texkey, or link, \
                                                in INSPIRE's <a href=\"{}\">search syntax</a>", heplio::SEARCH_TIPS
                                            )),
                                        },
                                        add_named[Some("loading")] = &adw::Spinner {
                                            set_halign: gtk::Align::Center,
                                            set_valign: gtk::Align::Center,
                                            set_width_request: 32,
                                            set_height_request: 32,
                                        },
                                        add_named[Some("failed")] = &adw::StatusPage {
                                            set_icon_name: Some("network-error-symbolic"),
                                            set_title: "Could Not Search",
                                            #[watch]
                                            set_description: Some(&model.error()),
                                            #[wrap(Some)]
                                            set_child = &gtk::Button {
                                                set_label: "Try Again",
                                                set_halign: gtk::Align::Center,
                                                add_css_class: "pill",
                                                connect_clicked => Msg::Retry,
                                            },
                                        },
                                        add_named[Some("no-results")] = &adw::StatusPage {
                                            set_icon_name: Some("edit-find-symbolic"),
                                            set_title: "No Results",
                                        },
                                        // After the pages, which must be there to be shown
                                        #[watch]
                                        set_visible_child_name: model.page(),
                                    },
                                },
                            },
                            #[wrap(Some)]
                            set_content: paper_page = &adw::NavigationPage {
                                set_title: "Paper",
                                set_child: Some(&placeholder()),
                            },
                        },
                    },
                },
            },
        }
    }

    menu! {
        main_menu: {
            "Search Tips" => TipsAction,
            "About Heplio" => AboutAction,
        }
    }

    fn init(_: (), root: Self::Root, sender: ComponentSender<Self>) -> ComponentParts<Self> {
        // The app's icon, where the app is not installed
        #[cfg(debug_assertions)]
        gtk::IconTheme::for_display(&WidgetExt::display(&root))
            .add_search_path(concat!(env!("CARGO_MANIFEST_DIR"), "/data/icons"));

        let settings = settings::open().expect("the app's settings schema");
        let s = sender.clone();
        settings.connect_changed(Some("sort"), move |_, _| s.input(Msg::Sort));
        let s = sender.clone();
        settings.connect_changed(Some("queries"), move |_, _| s.input(Msg::Saved));
        let list: TypedListView<PaperItem, gtk::SingleSelection> = TypedListView::new();
        list.selection_model.set_autoselect(false);
        list.selection_model.set_can_unselect(true);
        let mut model = App {
            saved: settings::saved(&settings),
            settings,
            places: FactoryVecDeque::builder().launch(gtk::ListBox::new()).detach(),
            query: None,
            state: State::Start,
            more: false,
            search: 0,
            list,
            paper: None,
            previewer: {
                let s = sender.input_sender().clone();
                preview::previewer(move |step| s.emit(Msg::Step(step)))
            },
            pdfs: glib::user_cache_dir().join("heplio"),
            wanted: None,
        };
        std::fs::remove_dir_all(&model.pdfs).ok();
        let (places, list) = (model.places.widget(), &model.list.view);
        let widgets = view_output!();
        let space = gtk::EventControllerKey::new();
        space.set_propagation_phase(gtk::PropagationPhase::Capture);
        let s = sender.clone();
        // The row with the focus, which the list does not tell: a hovered row is the one selected
        space.connect_key_pressed(move |c, key, _, _| {
            let focus = c.widget().and_then(|w| w.root()).and_then(|r| r.focus());
            match focus.and_then(|f| f.first_child()) {
                Some(row) if key == gdk::Key::space => {
                    s.input(Msg::Row(RowAction::Preview, row.widget_name().into()));
                    glib::Propagation::Stop
                }
                _ => glib::Propagation::Proceed,
            }
        });
        model.list.view.add_controller(space);
        // The window's size, as it was last
        for (key, property) in [
            ("window-width", "default-width"),
            ("window-height", "default-height"),
            ("window-maximized", "maximized"),
        ] {
            model.settings.bind(key, &root, property).build();
        }

        // The paper goes over the list in a smaller window, and the list over the places in a
        // narrow one; the header bars' back buttons then walk back
        let breakpoint = |width: &str, collapsed: &[&adw::NavigationSplitView]| {
            let b = adw::Breakpoint::new(adw::BreakpointCondition::parse(width).unwrap());
            collapsed.iter().for_each(|v| b.add_setter(*v, "collapsed", Some(&true.to_value())));
            b
        };
        root.add_breakpoint(breakpoint("max-width: 860sp", &[&widgets.inner]));
        root.add_breakpoint(breakpoint("max-width: 560sp", &[&widgets.inner, &widgets.outer]));

        let mut actions = RelmActionGroup::<WindowActions>::new();
        let action = |msg: fn() -> Msg| {
            let s = sender.clone();
            move |_: &gio::SimpleAction| s.input(msg())
        };
        actions.add_action(RelmAction::<SearchAction>::new_stateless(action(|| Msg::FocusSearch)));
        actions.add_action(RelmAction::<SaveAction>::new_stateless(action(|| Msg::ToggleSaved)));
        actions.add_action(RelmAction::<CopyKeyAction>::new_stateless(action(|| Msg::CopyKey)));
        actions.add_action(RelmAction::<TipsAction>::new_stateless(action(|| Msg::Tips)));
        actions.add_action(RelmAction::<AboutAction>::new_stateless(action(|| Msg::About)));
        actions.add_action(RelmAction::<QuitAction>::new_stateless(|_| relm4::main_application().quit()));
        // The order is the setting's own action, a choice of its values
        let group = actions.into_action_group();
        group.add_action(&model.settings.create_action("sort"));
        // The rows' menus: their paper's recid, or their saved query's index
        type ToMsg = fn(String) -> Msg;
        let row_actions: [(&str, ToMsg); 6] = [
            ("paper-preview", |r| Msg::Row(RowAction::Preview, r)),
            ("paper-copy-key", |r| Msg::Row(RowAction::CopyKey, r)),
            ("paper-copy-bibtex", |r| Msg::Row(RowAction::CopyBibtex, r)),
            ("paper-inspire", |r| Msg::Row(RowAction::OpenInspire, r)),
            ("paper-arxiv", |r| Msg::Row(RowAction::OpenArxiv, r)),
            ("query-remove", |i| Msg::RemoveSaved(i.parse().unwrap_or(usize::MAX))),
        ];
        for (name, msg) in row_actions {
            let action = gio::SimpleAction::new(name, Some(glib::VariantTy::STRING));
            let s = sender.clone();
            action.connect_activate(move |_, v| {
                if let Some(v) = v.and_then(|v| v.get::<String>()) {
                    s.input(msg(v));
                }
            });
            group.add_action(&action);
        }
        root.insert_action_group("win", Some(&group));
        let app = relm4::main_application();
        app.set_accelerators_for_action::<SearchAction>(&["<Control>f", "<Control>l"]);
        app.set_accelerators_for_action::<SaveAction>(&["<Control>d"]);
        app.set_accelerators_for_action::<CopyKeyAction>(&["<Control><Shift>c"]);
        app.set_accelerators_for_action::<QuitAction>(&["<Control>q"]);

        model.fill_places(&widgets);
        widgets.field.grab_focus();
        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        msg: Msg,
        sender: ComponentSender<Self>,
        root: &Self::Root,
    ) {
        match msg {
            Msg::Search(text) => {
                let q = heplio::query(&text);
                if q.is_empty() {
                    widgets.field.set_text("");
                } else {
                    let sort = self.settings.string("sort").into();
                    self.start(widgets, &sender, Query { q, sort });
                }
            }
            Msg::Show(query) => {
                self.start(widgets, &sender, query);
                self.show_list(widgets);
            }
            Msg::Sort => {
                let sort: String = self.settings.string("sort").into();
                if let Some(query) = self.query.clone().filter(|q| q.sort != sort) {
                    self.start(widgets, &sender, Query { sort, ..query });
                }
            }
            Msg::Saved => {
                self.saved = settings::saved(&self.settings);
                self.fill_places(widgets);
            }
            Msg::ToggleSaved => {
                if let Some(query) = &self.query {
                    heplio::toggle(&mut self.saved, query);
                    self.write_saved();
                }
            }
            Msg::RemoveSaved(i) if i < self.saved.len() => {
                let query = self.saved[i].clone();
                heplio::toggle(&mut self.saved, &query);
                self.write_saved();
            }
            Msg::RemoveSaved(_) => {}
            Msg::More => {
                if let (State::Shown { pages, total }, Some(query)) = (&self.state, &self.query)
                    && !self.more
                    && heplio::has_more(*total, *pages)
                {
                    self.more = true;
                    let (search, page, query) = (self.search, pages + 1, query.clone());
                    sender
                        .spawn_oneshot_command(move || Cmd::Page(search, page, heplio::search(&query, page)));
                }
            }
            Msg::Retry => {
                if let Some(query) = self.query.clone() {
                    self.start(widgets, &sender, query);
                }
            }
            // INSPIRE keeps the search shown, unless that is a saved query's
            Msg::Place(0) if !self.is_saved() => self.show_list(widgets),
            Msg::Place(0) => {
                self.query = None;
                self.search += 1;
                self.state = State::Start;
                self.list.clear();
                widgets.field.set_text("");
                widgets.field.grab_focus();
                self.show_list(widgets);
            }
            Msg::Place(i) => {
                if let Some(query) = self.saved.get(i - 1).cloned() {
                    sender.input(Msg::Show(query));
                }
            }
            Msg::Open(position) => {
                self.put(widgets, &sender, position);
                widgets.inner.set_show_content(true);
            }
            Msg::Row(action, recid) => {
                let found = (0..self.list.len())
                    .filter_map(|i| self.list.get(i))
                    .find(|p| p.borrow().record.recid.to_string() == recid);
                if let Some(record) = found.map(|p| p.borrow().record.clone()) {
                    self.row_action(widgets, &sender, root, action, &record);
                }
            }
            Msg::PaneRow(action, record) => self.row_action(widgets, &sender, root, action, &record),
            Msg::CopyKey => {
                let record = self.paper.as_ref().map(|p| p.model().record.clone());
                match record {
                    Some(r) => self.row_action(widgets, &sender, root, RowAction::CopyKey, &r),
                    None => toast(&widgets.toasts, "No paper is shown"),
                }
            }
            Msg::Step(step) => {
                let at = self.paper.as_ref().and_then(|p| self.position(p.model().record.recid));
                let to = at.and_then(|a| a.checked_add_signed(step)).filter(|&to| to < self.list.len());
                if let Some(to) = to {
                    self.put(widgets, &sender, to);
                    // The list's focus follows, for its arrow keys after the previewer closes
                    self.list.view.grab_focus();
                    self.list.view.scroll_to(to, gtk::ListScrollFlags::FOCUS, None);
                    let record = self.paper.as_ref().map(|p| p.model().record.clone()).unwrap_or_default();
                    self.preview(widgets, &sender, root, &record, false);
                }
            }
            Msg::FocusSearch => {
                widgets.field.grab_focus();
                self.show_list(widgets);
            }
            Msg::Tips => open_uri(heplio::SEARCH_TIPS, root),
            Msg::About => adw::AboutDialog::builder()
                .application_name("Heplio")
                .application_icon(APP_ID)
                .version(env!("CARGO_PKG_VERSION"))
                .comments("A search of INSPIRE-HEP. Heplio is not affiliated with INSPIRE.")
                .website("https://github.com/xiupos/heplio-gtk")
                .license_type(gtk::License::MitX11)
                .build()
                .present(Some(root)),
            Msg::Toast(text) => toast(&widgets.toasts, &text),
        }
        self.update_view(widgets, sender);
    }

    fn update_cmd_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        cmd: Cmd,
        sender: ComponentSender<Self>,
        root: &Self::Root,
    ) {
        match cmd {
            Cmd::Page(search, _, _) if search != self.search => {}
            Cmd::Page(_, page, Ok((total, records))) => {
                self.list.extend_from_iter(records.into_iter().map(PaperItem::new));
                self.state = State::Shown { pages: page, total };
                self.more = false;
            }
            Cmd::Page(_, 1, Err(e)) => self.state = State::Failed(e),
            // A list that fails to load more keeps what it has; reaching its end again tries again
            Cmd::Page(_, _, Err(e)) => {
                self.more = false;
                toast(&widgets.toasts, &e);
            }
            Cmd::Bibtex(Ok(bibtex)) => {
                WidgetExt::display(root).clipboard().set_text(&bibtex);
                toast(&widgets.toasts, "BibTeX copied");
            }
            Cmd::Bibtex(Err(e)) => toast(&widgets.toasts, &e),
            Cmd::Pdf(recid, file, Ok(data)) => {
                let part = file.with_extension("part");
                let written = std::fs::create_dir_all(&self.pdfs)
                    .and_then(|()| std::fs::write(&part, data))
                    .and_then(|()| std::fs::rename(&part, &file));
                match (written, &self.previewer) {
                    (Err(e), _) => toast(&widgets.toasts, &format!("Could not keep the PDF: {e}")),
                    (Ok(()), Some(previewer)) if self.wanted == Some(recid) => {
                        self.wanted = None;
                        preview::show(previewer, root.upcast_ref(), &file, false);
                    }
                    _ => {}
                }
            }
            Cmd::Pdf(recid, _, Err(e)) => {
                if self.wanted == Some(recid) {
                    self.wanted = None;
                }
                toast(&widgets.toasts, &e);
            }
        }
        self.update_view(widgets, sender);
    }
}

fn main() {
    relm4::RelmApp::new(APP_ID).run::<App>(());
}
