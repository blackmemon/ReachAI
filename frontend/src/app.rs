//! ReachAI frontend (Iced). One generic, table-driven app: every page is read from `shared::registry`.
//! Look follows the ReachAI design artifact: dark theme, sidebar groups, frozen first column.
use crate::{api, platform, theme, ui};
use api::Api;
use iced::widget::{column, container, row, scrollable, text, Space};
use ui::{input as text_input, pick as pick_list};

fn button<'a>(c: impl Into<El<'a>>) -> iced::widget::Button<'a, Msg> {
    iced::widget::button(c)
        .padding([8, 16])
        .style(ui::kind_style(ui::K::Pri))
}
fn checkbox<'a>(on: bool) -> iced::widget::Checkbox<'a, Msg> {
    ui::check(on)
}
use iced::{Element, Length, Task, Theme};
use serde_json::{json, Map, Value};
use shared::{registry, ColKind, Filter, ListQuery, Me, Page, Row, SortKey};
use std::collections::{BTreeMap, BTreeSet};

type El<'a> = Element<'a, Msg>;

const SETTINGS_TABS: &[(&str, &str)] = &[
    ("company", "Company Details"),
    ("users", "Users"),
    ("ai", "AI Assistant"),
    ("usage", "AI Usage"),
    ("roles", "Roles"),
    ("perms", "Permissions"),
    ("profile", "Profile"),
    ("notif", "Notifications"),
    ("grid", "Data Grid"),
    ("support", "Help & Support"),
    ("integrations", "Integrations"),
];
const SETTING_FIELDS: &[(&str, &[(&str, &str)])] = &[
    (
        "company",
        &[
            ("name", "Company name"),
            ("website", "Website"),
            ("industry", "Industry"),
            ("country", "Country"),
            ("timezone", "Time zone"),
            ("address", "Address"),
        ],
    ),
    (
        "profile",
        &[("name", "Name"), ("title", "Job title"), ("phone", "Phone")],
    ),
    ("grid", &[("pageSize", "Rows per page")]),
    (
        "support",
        &[
            ("email", "Support email"),
            ("phone", "Support phone"),
            ("hours", "Support hours"),
        ],
    ),
    (
        "ai",
        &[("model", "Model"), ("monthlyLimit", "Monthly token limit")],
    ),
];
const NOTIF_FIELDS: &[(&str, &str)] = &[
    ("replies", "New replies"),
    ("meetings", "Meeting bookings"),
    ("tasks", "Task reminders"),
    ("digest", "Daily summary"),
];
pub const PAGE_KEYS: &[(&str, &str)] = &[
    ("dashboard", "Dashboard"),
    ("tasks", "Tasks"),
    ("people", "People"),
    ("companies", "Companies"),
    ("lists", "Lists"),
    ("emails", "Emails"),
    ("sequences", "Sequences"),
    ("calls", "Calls"),
    ("conversations", "Conversations"),
    ("meetings", "Meetings"),
    ("contracts", "Contracts"),
    ("followups", "Follow-ups"),
    ("research", "Research"),
    ("campaigns", "All Campaigns"),
    ("reports", "Reports"),
];
const OPS: &[&str] = &[
    "contains",
    "eq",
    "neq",
    "starts",
    "gt",
    "lt",
    "empty",
    "not_empty",
];

#[derive(Default)]
struct Table {
    res: String,
    q: ListQuery,
    data: Option<Page>,
    search: String,
    f_col: Option<String>,
    f_op: Option<String>,
    f_val: String,
    selected: BTreeSet<String>,
}

struct RecordView {
    res: String,
    id: Option<String>,
    fields: BTreeMap<String, String>,
    version: i32,
    confirm_delete: bool,
}

#[derive(Default)]
struct ExportDlg {
    res: String,
    format: String,
    all_fields: bool,
    selected_only: bool,
    job: Option<Value>,
}

/// One cell of the import preview: the file value, the automatically formatted values (one box each),
/// and the values as the user left them.
struct PvCell {
    key: String,
    label: String,
    original: String,
    formatted: Vec<String>,
    parts: Vec<String>,
}

struct PvRow {
    row: usize,
    cells: Vec<PvCell>,
}

#[derive(Default)]
struct ImportDlg {
    preview: Vec<PvRow>,
    res: String,
    upload: Option<Value>,
    mapping: Vec<Option<String>>,
    on_dup: String,
    summary: Option<Value>,
    job: Option<String>,
    running: bool,
    ran: bool,
    failed_job: Option<String>,
}

struct IntegDlg {
    key: String,
    provider: String,
    creds: BTreeMap<String, String>,
    config: BTreeMap<String, String>,
    mode: String,
}

enum Dialog {
    None,
    Export(ExportDlg),
    Import(ImportDlg),
    Integ(IntegDlg),
    AddContacts(AcDlg),
    AddToList(AddToListDlg),
    /// View (false) or edit (true) the assistant's system prompt
    Prompt(bool),
}

/// "Add contacts to a sequence" dialog (Follow-ups): pick a sequence, tick people, enroll them.
#[derive(Default)]
struct AcDlg {
    seqs: Vec<(String, String)>,
    people: Vec<(String, String, String, String)>,
    seq: Option<String>,
    q: String,
    sel: std::collections::BTreeSet<String>,
}

struct AddToListDlg {
    resource: String,
    record_ids: Vec<String>,
    lists: Vec<(String, String)>,
    selected: std::collections::BTreeSet<String>,
}

#[derive(Default)]
struct Settings {
    tab: String,
    values: BTreeMap<String, String>,
    users: Vec<Value>,
    roles: Value,
    usage: Value,
    prompt: Value,
    prompt_text: String,
    integ: Vec<Value>,
    inv_name: String,
    inv_email: String,
    inv_role: Option<String>,
    inv_code: String,
    new_role: String,
    pw_cur: String,
    company_saved: bool,
    perm_role: String,
    grid_page: i64,
    grid: Value,
    editors: std::collections::HashMap<String, iced::widget::text_editor::Content>,
    pw_new: String,
}

#[derive(Default, Clone)]
struct StepEd {
    name: String,
    wait_value: String,
    wait_unit: String,
    business: bool,
    subject: String,
    body: String,
    reply: bool,
}

#[derive(Default)]
struct Extra {
    steps: Vec<StepEd>,
    enrolls: Vec<Value>,
    enroll_emails: String,
    step_open: Option<usize>,
    domain_in: String,
    miles: Vec<Value>,
    m_title: String,
    m_amount: String,
    m_due: String,
    chat: Vec<Value>,
    chat_in: String,
    busy: bool,
}

struct State {
    /// a dropdown menu is open (Escape closes it before the drawer or dialog)
    menu_open: bool,
    active_dropdown: Option<u32>,
    active_dropdown_multi: bool,
    dropdown_search: String,
    tbl_x: f32,
    tbl_y: f32,
    extra: Extra,
    api: Api,
    me: Option<Me>,
    auth_tab: u8,
    /// secret fields currently shown as plain text (Show / Hide)
    revealed: std::collections::BTreeSet<String>,
    booted: bool,
    dark: bool,
    sb_open: bool,
    ptab: usize,
    kpi: BTreeMap<String, i64>,
    edit_drawer: bool,
    cal_sel: Option<String>,
    conv_table: bool,
    fopen: bool,
    faq: Option<usize>,
    cal_off: i32,
    dash_tasks: Vec<Row>,
    dash_fu: Vec<Row>,
    f: BTreeMap<&'static str, String>,
    notice: Option<(bool, String)>,
    page: String,
    research_tab: usize,
    dash: Value,
    tbl: Table,
    record: Option<RecordView>,
    pending_record_resource: Option<String>,
    list_members: Vec<Value>,
    dialog: Dialog,
    set: Settings,
}

#[derive(Debug, Clone)]
enum Msg {
    AuthTab(u8),
    ToggleTheme,
    SetTheme(bool),
    Editor(String, iced::widget::text_editor::Action),
    UserAct(String, String),
    UserCode(Result<Value, String>),
    OpenPrompt(Option<bool>),
    GridReset,
    GridCol(String, String, bool),
    GridMove(String, String, i32),
    StartPage(String),
    ProfileLoaded(Result<Value, String>),
    PermRole(String),
    ToggleSidebar,
    PTab(usize),
    Kpi(String, Result<Value, String>),
    QuickFilter(String, String),
    EditDrawer(bool),
    CalSel(Option<String>),
    ConvTable(bool),
    ToggleFilters,
    Faq(usize),
    CalMove(i32),
    DashTasks(Result<Value, String>),
    DashFu(Result<Value, String>),
    IntBanner(Result<Value, String>),
    CompanyLoaded(Result<Value, String>),
    GridLoaded(Result<Value, String>),
    Act(String, Option<Value>),
    ActDone(Result<Value, String>),
    EnrolledDone(Result<Value, String>),
    StepsGot(Result<Value, String>),
    EnrollsGot(Result<Value, String>),
    MilesGot(Result<Value, String>),
    StepSet(usize, u8, String),
    StepFlag(usize, u8, bool),
    StepAdd,
    StepDel(usize),
    StepOpen(usize),
    OpenAddContacts,
    Reveal(String),
    /// Tab (false) or Shift+Tab (true): move the focus between inputs.
    TabKey(bool),
    /// Escape: close the dialog, the filter drawer or the open drawer.
    EscKey,
    /// A dropdown menu opened or closed.
    Menu(u32, bool, bool),
    DropdownSearch(u32, String),
    /// Contract detail: set the status to Completed and save.
    CompleteContract,
    ImPreview(Result<Value, String>),
    /// preview row, cell, value (box) and the new text
    PvEdit(usize, usize, usize, String),
    /// A table piece scrolled (x, y, source: 0 header, 1 middle, 2 name column, 3 Actions column): keeps the others in step.
    TblScroll(Option<f32>, Option<f32>, u8),
    /// Ctrl/Cmd+V pressed: tell the user if the browser refused clipboard access.
    PasteKey,
    AcSeqs(Result<Value, String>),
    AcPeople(Result<Value, String>),
    AcSeq(String),
    AcQuery(String),
    AcToggle(String, bool),
    AcSubmit,
    OpenAddToList,
    ListOptions(Result<Value, String>),
    ListToggle(String, bool),
    ListSubmit,
    ListAdded(Result<Value, String>),
    ListMembers(Result<Value, String>),
    DomainInput(String),
    CheckDomain,
    DomainMade(Result<Value, String>),
    StepDup(usize),
    StepMove(usize, i32),
    StepsSave,
    EnrollEmails(String),
    Enroll,
    MTitle(String),
    MAmount(String),
    MDue(String),
    MAdd,
    MAct(String, String),
    ChatIn(String),
    ChatSend,
    ChatGot(Result<Value, String>),
    ChatSent(Result<Value, String>),
    ChatClear,
    Field(&'static str, String),
    Submit,
    LoggedIn(Result<Value, String>),
    LoggedOut,
    Logout,
    Go(String),
    Dash(Result<Value, String>),
    Search(String),
    RunSearch,
    FCol(String),
    FilterPick(String, String),
    FOp(String),
    FVal(String),
    AddFilter,
    ClearFilters,
    Sort(String),
    PageTo(i64),
    Rows(Result<Value, String>),
    Toggle(String, bool),
    ToggleAll(bool),
    Open(String),
    New,
    Rec(Result<Value, String>),
    Edit(String, String),
    ContactValue(String, usize, String),
    ContactAdd(String),
    ContactRemove(String, usize),
    Save,
    Saved(Result<Value, String>),
    AskDelete,
    Delete,
    Deleted(Result<Value, String>),
    Close,
    // export
    OpenExport,
    ExFormat(String),
    ExAll(bool),
    ExSel(bool),
    ExStart,
    ExStarted(Result<Value, String>),
    ExPoll,
    ExPolled(Result<Value, String>),
    ExFile(Result<api::Bytes, String>),
    // import
    OpenImport,
    Template,
    TemplateGot(Result<api::Bytes, String>),
    Pick,
    Picked(Option<(String, Vec<u8>)>),
    Uploaded(Result<Value, String>),
    Map(usize, String),
    OnDup(String),
    ImCheck,
    ImStarted(Result<Value, String>),
    ImPoll,
    ImPolled(Result<Value, String>),
    ImFailed,
    DlgClose,
    // settings
    Tab(String),
    SetLoaded(Result<Value, String>),
    SetField(String, String),
    SetBool(String, bool),
    SetSave,
    SetSaved(Result<Value, String>),
    PromptEdit(String),
    PromptSave,
    PromptReset,
    PromptDone(Result<Value, String>),
    InvName(String),
    InvEmail(String),
    InvRole(String),
    Invite,
    Invited(Result<Value, String>),
    UserActive(String, bool),
    UserDone(Result<Value, String>),
    NewRole(String),
    RoleAdd,
    PermToggle(String, String, String, bool),
    RoleSave(String),
    RoleDel(String),
    RoleDone(Result<Value, String>),
    PwCur(String),
    PwNew(String),
    PwSave,
    PwDone(Result<Value, String>),
    // integrations
    IntOpen(String, String),
    IntProvider(String),
    IntCred(String, String),
    IntCfg(String, String),
    IntConnect,
    IntTest(String),
    IntDisc(String),
    IntSaveCfg,
    IntDone(Result<Value, String>),
}

pub fn run() -> iced::Result {
    #[cfg(target_arch = "wasm32")]
    console_error_panic_hook::set_once();
    iced::application(boot, update, view)
        .title("ReachAI")
        .theme(app_theme)
        .font(theme::REGULAR)
        .font(theme::MEDIUM)
        .font(theme::SEMIBOLD)
        .font(theme::MONO)
        .default_font(theme::GEIST)
        .subscription(subscription)
        .run()
}

fn subscription(_s: &State) -> iced::Subscription<Msg> {
    // listen_with sees the key even when a focused text input captured it (an input captures Escape)
    iced::event::listen_with(|ev, _status, _window| match ev {
        iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
            key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Tab),
            modifiers,
            ..
        }) => Some(Msg::TabKey(modifiers.shift())),
        iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
            key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
            ..
        }) => Some(Msg::EscKey),
        iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
            key: iced::keyboard::Key::Character(c),
            modifiers,
            ..
        }) if modifiers.command() && c.as_str().eq_ignore_ascii_case("v") => Some(Msg::PasteKey),
        _ => None,
    })
}

fn boot() -> (State, Task<Msg>) {
    let api = Api::new();
    let st = State {
        extra: Extra::default(),
        api: api.clone(),
        me: None,
        auth_tab: 0,
        revealed: Default::default(),
        menu_open: false,
        active_dropdown: None,
        active_dropdown_multi: false,
        dropdown_search: String::new(),
        tbl_x: 0.0,
        tbl_y: 0.0,
        booted: false,
        dark: theme::saved_dark(),
        sb_open: false,
        ptab: 0,
        kpi: BTreeMap::new(),
        edit_drawer: false,
        cal_sel: None,
        conv_table: false,
        fopen: false,
        faq: Some(0),
        cal_off: 0,
        dash_tasks: vec![],
        dash_fu: vec![],
        f: BTreeMap::new(),
        notice: None,
        page: "dashboard".into(),
        research_tab: 0,
        dash: Value::Null,
        tbl: Table::default(),
        record: None,
        pending_record_resource: None,
        list_members: Vec::new(),
        dialog: Dialog::None,
        set: Settings::default(),
    };
    // A browser that already has a session cookie signs straight in.
    (
        st,
        Task::perform(api.call("GET", "/api/me".into(), None), Msg::LoggedIn),
    )
}

fn call(
    s: &State,
    m: &'static str,
    p: String,
    b: Option<Value>,
    f: fn(Result<Value, String>) -> Msg,
) -> Task<Msg> {
    Task::perform(s.api.clone().call(m, p, b), f)
}
fn load_extras(s: &State, res: &str, id: &str) -> Task<Msg> {
    match res {
        "sequences" => Task::batch([
            call(
                s,
                "GET",
                format!("/api/sequences/{id}/steps"),
                None,
                Msg::StepsGot,
            ),
            call(
                s,
                "GET",
                format!("/api/sequences/{id}/enrollments"),
                None,
                Msg::EnrollsGot,
            ),
        ]),
        "contracts" => call(
            s,
            "GET",
            format!("/api/contracts/{id}/milestones"),
            None,
            Msg::MilesGot,
        ),
        _ => Task::none(),
    }
}
fn err(s: &mut State, e: String) {
    s.notice = Some((false, e));
}
fn ok(s: &mut State, m: &str) {
    s.notice = Some((true, m.to_string()));
}
fn can(s: &State, res: &str, act: &str) -> bool {
    s.me.as_ref()
        .map(|m| shared::perms::allows(&m.perms, res, act))
        .unwrap_or(false)
}
fn rows_of(v: &Value) -> Vec<Row> {
    serde_json::from_value::<Page>(v.clone())
        .map(|p| p.rows)
        .unwrap_or_default()
}
fn sv(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        o => o.to_string(),
    }
}

fn contact_values(value: &str) -> Vec<String> {
    if value.is_empty() {
        vec![String::new()]
    } else {
        value
            .split(';')
            .map(|part| part.trim().to_string())
            .collect()
    }
}

fn is_multi_contact_field(resource: &str, key: &str) -> bool {
    matches!(resource, "people" | "companies")
        && matches!(key, "phone_number" | "email" | "links" | "website")
}
fn page_perm(page: &str) -> &'static str {
    registry::resource(page)
        .map(|r| r.perm)
        .unwrap_or(match page {
            "research" => "research",
            "reports" => "research",
            _ => "",
        })
}

fn load_table(s: &mut State) -> Task<Msg> {
    let body = serde_json::to_value(&s.tbl.q).unwrap_or(Value::Null);
    call(
        s,
        "POST",
        format!("/api/records/{}/query", s.tbl.res),
        Some(body),
        Msg::Rows,
    )
}

fn go(s: &mut State, page: String) -> Task<Msg> {
    s.revealed.clear();
    s.tbl_x = 0.0;
    s.tbl_y = 0.0;
    s.record = None;
    s.dialog = Dialog::None;
    s.notice = None;
    s.tbl.selected.clear();
    s.page = page.clone();
    s.ptab = 0;
    s.edit_drawer = false;
    s.cal_sel = None;
    s.faq = Some(0);
    s.fopen = false;
    s.cal_off = 0;
    let banner = if matches!(
        page.as_str(),
        "emails"
            | "templates"
            | "sequences"
            | "calls"
            | "conversations"
            | "followups"
            | "meetings"
            | "contracts"
    ) {
        call(s, "GET", "/api/integrations".into(), None, Msg::IntBanner)
    } else {
        Task::none()
    };
    let kp = kpi_loads(s, &page);
    let reset_scroll = iced::widget::operation::scroll_to(
        iced::widget::Id::new("main-page-scroll"),
        iced::widget::scrollable::AbsoluteOffset {
            x: None,
            y: Some(0.0),
        },
    );
    Task::batch([banner, kp, go_inner(s, page), reset_scroll])
}

/// Exact counts for the numbers shown on a page (one small query each: page size 1, total only).
fn kpi_loads(s: &State, page: &str) -> Task<Msg> {
    let list: &[(&str, &str, &str)] = match page {
        "lists" => &[
            ("lists", "type", "Contacts"),
            ("lists", "type", "Companies"),
        ],
        "enrichment" => &[
            ("enrichment", "kind", "People"),
            ("enrichment", "kind", "Companies"),
        ],
        "tasks" => &[
            ("tasks", "status", "Open"),
            ("tasks", "status", "In progress"),
            ("tasks", "status", "Done"),
        ],
        "contracts" => &[
            ("contracts", "status", "Active"),
            ("contracts", "status", "Offer sent"),
            ("contracts", "status", "Completed"),
            ("contracts", "status", "Closed"),
            ("contracts", "type", "Fixed price"),
            ("contracts", "type", "Hourly"),
        ],
        "followups" => &[
            ("followups", "status", "Active"),
            ("followups", "status", "Paused"),
            ("followups", "replied", "Yes"),
            ("sequences", "status", "Active"),
            ("sequences", "status", "Paused"),
            ("sequences", "status", "Completed"),
            ("tasks", "status", "Open"),
        ],
        "meetings" => &[
            ("meetings", "status", "Scheduled"),
            ("meetings", "status", "Held"),
        ],
        "domains" => &[("domains", "status", "Active")],
        "research" => &[
            ("r_ai", "status", "Active"),
            ("r_comp", "threat_level", "High"),
            ("r_data", "status", "Active"),
            ("r_data", "status", "Completed"),
        ],
        _ => &[],
    };
    let mut v = vec![];
    for (res, col, val) in list {
        let key = format!("{res}:{col}:{val}");
        let body = json!({"page": 1, "page_size": 1, "search": "", "sort": [],
            "filters": [{"col": col, "op": "eq", "value": val}]});
        let k = key.clone();
        v.push(Task::perform(
            s.api
                .clone()
                .call("POST", format!("/api/records/{res}/query"), Some(body)),
            move |r| Msg::Kpi(k.clone(), r),
        ));
    }
    if page == "tasks" {
        let body = json!({"page": 1, "page_size": 1, "search": "", "sort": [],
            "filters": [{"col": "due", "op": "lt", "value": today_iso()},
                        {"col": "status", "op": "in", "value": "Open,In progress"}]});
        v.push(Task::perform(
            s.api
                .clone()
                .call("POST", "/api/records/tasks/query".to_string(), Some(body)),
            |r| Msg::Kpi("tasks:due:overdue".into(), r),
        ));
    }
    Task::batch(v)
}

fn mini_q(res: &str) -> Value {
    {
        let _ = res;
        json!({"page": 1, "page_size": 4, "search": "", "filters": [], "sort": []})
    }
}

fn go_inner(s: &mut State, page: String) -> Task<Msg> {
    match page.as_str() {
        "dashboard" => Task::batch([
            call(s, "GET", "/api/dashboard".into(), None, Msg::Dash),
            call(
                s,
                "POST",
                "/api/records/tasks/query".into(),
                Some(mini_q("tasks")),
                Msg::DashTasks,
            ),
            call(
                s,
                "POST",
                "/api/records/followups/query".into(),
                Some(mini_q("followups")),
                Msg::DashFu,
            ),
        ]),
        "settings" => {
            // a role without Settings access starts on its first allowed tab
            s.set.tab = if can(s, "settings", "view") {
                "company"
            } else {
                "profile"
            }
            .into();
            settings_load(s)
        }
        "help" => Task::none(),
        "research" => {
            s.tbl = Table {
                res: registry::RESEARCH_TABS[s.research_tab].1.into(),
                q: ListQuery {
                    page: 1,
                    page_size: if s.set.grid_page > 0 {
                        s.set.grid_page
                    } else {
                        25
                    },
                    ..Default::default()
                },
                ..Default::default()
            };
            load_table(s)
        }
        _ if registry::resource(&page).is_some() => {
            // Lists opens on the People lists tab.
            let filters = if page == "lists" || page == "enrichment" {
                vec![Filter {
                    col: if page == "lists" { "type" } else { "kind" }.into(),
                    op: "eq".into(),
                    value: if page == "lists" {
                        "Contacts"
                    } else {
                        "People"
                    }
                    .into(),
                }]
            } else if page == "emails" {
                // Emails opens on the Inbox folder (no received mail is stored, so it is empty).
                vec![Filter {
                    col: "status".into(),
                    op: "eq".into(),
                    value: "-inbox".into(),
                }]
            } else {
                vec![]
            };
            s.tbl = Table {
                res: page,
                q: ListQuery {
                    page: 1,
                    page_size: if s.set.grid_page > 0 {
                        s.set.grid_page
                    } else {
                        25
                    },
                    filters,
                    ..Default::default()
                },
                ..Default::default()
            };
            load_table(s)
        }
        _ => Task::none(),
    }
}

fn settings_load(s: &mut State) -> Task<Msg> {
    let t = s.set.tab.clone();
    s.set.values.clear();
    match t.as_str() {
        "company" | "profile" | "grid" | "support" => {
            call(s, "GET", format!("/api/settings/{t}"), None, Msg::SetLoaded)
        }
        "ai" => Task::batch([
            call(
                s,
                "GET",
                "/api/assistant/history".into(),
                None,
                Msg::ChatGot,
            ),
            call(s, "GET", "/api/settings/ai".into(), None, Msg::SetLoaded),
            call(s, "GET", "/api/integrations".into(), None, Msg::IntBanner),
            call(
                s,
                "GET",
                "/api/settings/company".into(),
                None,
                Msg::CompanyLoaded,
            ),
            call(s, "GET", "/api/assistant/prompt".into(), None, |r| {
                Msg::PromptDone(r)
            }),
        ]),
        "users" => Task::batch([
            call(s, "GET", "/api/users".into(), None, Msg::SetLoaded),
            call(s, "GET", "/api/roles".into(), None, Msg::RoleDone),
        ]),
        "roles" | "perms" => call(s, "GET", "/api/roles".into(), None, Msg::RoleDone),
        "notif" => Task::batch([
            call(s, "GET", "/api/settings/notif".into(), None, Msg::SetLoaded),
            call(s, "GET", "/api/integrations".into(), None, Msg::IntBanner),
        ]),
        "usage" => call(
            s,
            "GET",
            "/api/assistant/usage".into(),
            None,
            Msg::SetLoaded,
        ),
        "integrations" => call(s, "GET", "/api/integrations".into(), None, Msg::SetLoaded),
        _ => Task::none(),
    }
}

fn update(s: &mut State, m: Msg) -> Task<Msg> {
    // Keep a multi-select menu open while its options or search field are being changed.
    let dropdown_selection = matches!(
        &m,
        Msg::Edit(..)
            | Msg::FilterPick(..)
            | Msg::QuickFilter(..)
            | Msg::FCol(..)
            | Msg::FOp(..)
            | Msg::SetField(..)
            | Msg::ExFormat(..)
            | Msg::Map(..)
            | Msg::OnDup(..)
            | Msg::AcSeq(..)
            | Msg::IntProvider(..)
            | Msg::InvRole(..)
            | Msg::PermRole(..)
    );
    if s.menu_open
        && !matches!(
            &m,
            Msg::Menu(..)
                | Msg::DropdownSearch(..)
                | Msg::EscKey
                | Msg::TabKey(_)
                | Msg::PasteKey
                | Msg::TblScroll(..)
        )
        && !(s.active_dropdown_multi && dropdown_selection)
    {
        s.menu_open = false;
        s.active_dropdown = None;
        s.active_dropdown_multi = false;
        s.dropdown_search.clear();
    }
    match m {
        Msg::Reveal(k) => {
            if !s.revealed.remove(&k) {
                s.revealed.insert(k);
            }
        }
        Msg::AuthTab(t) => {
            s.revealed.clear();
            s.auth_tab = t;
            s.notice = None;
        }
        Msg::Field(k, v) => {
            s.f.insert(k, v);
        }
        Msg::Submit => {
            let g = |k: &str| s.f.get(k).cloned().unwrap_or_default();
            let (path, body) = match s.auth_tab {
                0 => (
                    "/api/auth/login",
                    json!({"email": g("email"), "password": g("password")}),
                ),
                1 => (
                    "/api/auth/signup",
                    json!({"company": g("company"), "name": g("name"), "email": g("email"), "password": g("password")}),
                ),
                _ => (
                    "/api/auth/accept-invite",
                    json!({"email": g("email"), "code": g("code"), "password": g("password")}),
                ),
            };
            return call(s, "POST", path.into(), Some(body), Msg::LoggedIn);
        }
        Msg::LoggedIn(Ok(v)) => {
            s.booted = true;
            if let Some(t) = v.get("token").and_then(|t| t.as_str()) {
                s.api.bearer = Some(t.to_string());
            }
            match serde_json::from_value::<Me>(v) {
                Ok(me) => {
                    s.api.csrf = me.csrf.clone();
                    s.me = Some(me);
                    s.f.clear();
                    return Task::batch([
                        go(s, "dashboard".into()),
                        call(s, "GET", "/api/settings/grid".into(), None, Msg::GridLoaded),
                        call(
                            s,
                            "GET",
                            "/api/settings/profile".into(),
                            None,
                            Msg::ProfileLoaded,
                        ),
                    ]);
                }
                Err(_) => err(s, "The server answer was not understood.".into()),
            }
        }
        Msg::LoggedIn(Err(e)) => {
            if s.booted {
                err(s, e)
            } else {
                s.booted = true
            }
        }
        Msg::Logout => {
            return Task::perform(
                s.api
                    .clone()
                    .call("POST", "/api/auth/logout".into(), Some(json!({}))),
                |_| Msg::LoggedOut,
            )
        }
        Msg::LoggedOut => {
            s.me = None;
            s.api.bearer = None;
            s.api.csrf.clear();
            s.notice = None;
        }
        Msg::Go(p) => {
            s.sb_open = false;
            if let Some(k) = p.strip_prefix("research-view:") {
                // Research > ReachAI: switch between companies, contacts and lists
                s.tbl = Table {
                    res: k.into(),
                    q: ListQuery {
                        page: 1,
                        page_size: if s.set.grid_page > 0 {
                            s.set.grid_page
                        } else {
                            25
                        },
                        ..Default::default()
                    },
                    ..Default::default()
                };
                return load_table(s);
            }
            if let Some(tab) = p.strip_prefix("settings:") {
                let _ = go(s, "settings".into());
                s.set.tab = tab.into();
                return settings_load(s);
            }
            if let Some(i) = p
                .strip_prefix("research:")
                .and_then(|i| i.parse::<usize>().ok())
            {
                s.research_tab = i.min(registry::RESEARCH_TABS.len() - 1);
                return go(s, "research".into());
            }
            return go(s, p);
        }
        Msg::Dash(Ok(v)) => s.dash = v,
        Msg::Dash(Err(e)) => err(s, e),

        // ---- table ----
        Msg::Search(v) => s.tbl.search = v,
        Msg::RunSearch => {
            s.tbl.q.search = s.tbl.search.clone();
            s.tbl.q.page = 1;
            return load_table(s);
        }
        Msg::FCol(c) => s.tbl.f_col = Some(c),
        Msg::FilterPick(c, v) => {
            s.tbl.q.filters.retain(|f| f.col != c);
            if !v.is_empty() && v != "Any" {
                let op = if v.contains(',') { "in" } else { "eq" };
                s.tbl.q.filters.push(Filter {
                    col: c,
                    op: op.into(),
                    value: v,
                });
            }
            s.tbl.q.page = 1;
            return load_table(s);
        }
        Msg::FOp(o) => s.tbl.f_op = Some(o),
        Msg::FVal(v) => s.tbl.f_val = v,
        Msg::AddFilter => {
            if let (Some(c), Some(o)) = (s.tbl.f_col.clone(), s.tbl.f_op.clone()) {
                s.tbl.q.filters.push(Filter {
                    col: c,
                    op: o,
                    value: s.tbl.f_val.clone(),
                });
                s.tbl.f_val.clear();
                s.tbl.q.page = 1;
                return load_table(s);
            }
            err(s, "Choose a column and a condition first.".into());
        }
        Msg::ClearFilters => {
            s.tbl.q.filters.clear();
            s.tbl.q.search.clear();
            s.tbl.search.clear();
            s.tbl.q.page = 1;
            return load_table(s);
        }
        Msg::Sort(c) => {
            let desc = matches!(s.tbl.q.sort.first(), Some(k) if k.col == c && !k.desc);
            s.tbl.q.sort = vec![SortKey { col: c, desc }];
            return load_table(s);
        }
        Msg::PageTo(p) => {
            s.tbl.q.page = p.max(1);
            return load_table(s);
        }
        Msg::Rows(Ok(v)) => match serde_json::from_value::<Page>(v) {
            Ok(p) => s.tbl.data = Some(p),
            Err(_) => err(s, "The table answer was not understood.".into()),
        },
        Msg::Rows(Err(e)) => err(s, e),
        Msg::Toggle(id, on) => {
            if on {
                s.tbl.selected.insert(id);
            } else {
                s.tbl.selected.remove(&id);
            }
        }
        Msg::ToggleAll(on) => {
            s.tbl.selected.clear();
            if on {
                if let Some(d) = &s.tbl.data {
                    for r in &d.rows {
                        s.tbl.selected.insert(r.id.clone());
                    }
                }
            }
        }

        // ---- record ----
        Msg::Open(id) => {
            s.ptab = 0;
            let resource = if s.tbl.res == "enrichment" {
                s.tbl
                    .data
                    .as_ref()
                    .and_then(|page| page.rows.iter().find(|row| row.id == id))
                    .map(|row| {
                        if row.data.get("kind").map(sv).as_deref() == Some("People") {
                            "people".to_string()
                        } else {
                            "companies".to_string()
                        }
                    })
                    .unwrap_or_else(|| s.tbl.res.clone())
            } else {
                s.tbl.res.clone()
            };
            s.pending_record_resource = Some(resource.clone());
            let record = call(
                s,
                "GET",
                format!("/api/records/{resource}/{id}"),
                None,
                Msg::Rec,
            );
            if resource == "lists" {
                s.list_members.clear();
                return Task::batch([
                    record,
                    call(
                        s,
                        "GET",
                        format!("/api/lists/{id}/members"),
                        None,
                        Msg::ListMembers,
                    ),
                ]);
            }
            s.list_members.clear();
            return record;
        }
        Msg::New if s.page == "followups" && s.ptab == 0 => {
            return update(s, Msg::OpenAddContacts);
        }
        Msg::New => {
            s.list_members.clear();
            s.pending_record_resource = None;
            let mut fields = BTreeMap::new();
            if s.tbl.res == "templates" {
                // the artifact's editor starts on Intro / Active
                fields.insert("category".to_string(), "Intro".to_string());
                fields.insert("status".to_string(), "Active".to_string());
            }
            s.record = Some(RecordView {
                res: s.tbl.res.clone(),
                id: None,
                fields,
                version: 0,
                confirm_delete: false,
            });
        }
        Msg::OpenAddToList => {
            if !matches!(s.tbl.res.as_str(), "people" | "companies") || s.tbl.selected.is_empty() {
                return Task::none();
            }
            let resource = s.tbl.res.clone();
            let kind = if resource == "people" {
                "Contacts"
            } else {
                "Companies"
            };
            s.dialog = Dialog::AddToList(AddToListDlg {
                resource,
                record_ids: s.tbl.selected.iter().cloned().collect(),
                lists: Vec::new(),
                selected: BTreeSet::new(),
            });
            let body = json!({
                "page": 1,
                "page_size": 100,
                "search": "",
                "filters": [{"col": "type", "op": "eq", "value": kind}],
                "sort": []
            });
            return call(
                s,
                "POST",
                "/api/records/lists/query".into(),
                Some(body),
                Msg::ListOptions,
            );
        }
        Msg::ListOptions(Ok(value)) => {
            let parsed = serde_json::from_value::<Page>(value);
            match parsed {
                Ok(page) => {
                    if let Dialog::AddToList(d) = &mut s.dialog {
                        d.lists = page
                            .rows
                            .into_iter()
                            .map(|r| (r.id, r.data.get("list").map(sv).unwrap_or_default()))
                            .collect();
                    }
                }
                Err(_) => err(s, "The list options could not be understood.".into()),
            }
        }
        Msg::ListOptions(Err(error)) => err(s, error),
        Msg::ListToggle(id, on) => {
            if let Dialog::AddToList(d) = &mut s.dialog {
                if on {
                    d.selected.insert(id);
                } else {
                    d.selected.remove(&id);
                }
            }
        }
        Msg::ListSubmit => {
            let Dialog::AddToList(d) = &s.dialog else {
                return Task::none();
            };
            if d.selected.is_empty() {
                err(s, "Choose at least one list.".into());
                return Task::none();
            }
            let body = json!({
                "list_ids": d.selected.iter().collect::<Vec<_>>(),
                "resource": d.resource,
                "record_ids": d.record_ids
            });
            return call(
                s,
                "POST",
                "/api/lists/members".into(),
                Some(body),
                Msg::ListAdded,
            );
        }
        Msg::ListAdded(Ok(value)) => {
            let added = sv(&value["added"]);
            s.dialog = Dialog::None;
            s.tbl.selected.clear();
            ok(s, &format!("Added {added} record memberships."));
            return load_table(s);
        }
        Msg::ListAdded(Err(error)) => err(s, error),
        Msg::ListMembers(Ok(value)) => match serde_json::from_value::<Vec<Value>>(value) {
            Ok(members) => s.list_members = members,
            Err(_) => err(s, "The list members could not be understood.".into()),
        },
        Msg::ListMembers(Err(error)) => err(s, error),
        Msg::Rec(Ok(v)) => {
            if let Ok(r) = serde_json::from_value::<shared::Row>(v) {
                let fields = r.data.iter().map(|(k, v)| (k.clone(), sv(v))).collect();
                let id = r.id.clone();
                let res = s
                    .pending_record_resource
                    .take()
                    .or_else(|| s.record.as_ref().map(|record| record.res.clone()))
                    .unwrap_or_else(|| s.tbl.res.clone());
                s.record = Some(RecordView {
                    res: res.clone(),
                    id: Some(r.id),
                    fields,
                    version: r.row_version,
                    confirm_delete: false,
                });
                s.extra = Extra::default();
                return load_extras(s, &res, &id);
            }
        }
        Msg::Rec(Err(e)) => err(s, e),
        Msg::ToggleSidebar => s.sb_open = !s.sb_open,
        Msg::PTab(i) => {
            s.ptab = i;
            if s.page == "followups" {
                // Follow-ups tabs read their own table: sequences, tasks.
                let res = match i {
                    1 => "sequences",
                    2 => "tasks",
                    _ => "followups",
                };
                if s.tbl.res != res {
                    s.tbl = Table {
                        res: res.into(),
                        q: ListQuery {
                            page: 1,
                            page_size: if s.set.grid_page > 0 {
                                s.set.grid_page
                            } else {
                                25
                            },
                            ..Default::default()
                        },
                        ..Default::default()
                    };
                    return load_table(s);
                }
            }
        }
        Msg::Kpi(k, Ok(v)) => {
            if let Some(n) = v.get("total").and_then(|t| t.as_i64()) {
                s.kpi.insert(k, n);
            }
        }
        Msg::Kpi(_, Err(_)) => {}
        Msg::EditDrawer(b) => s.edit_drawer = b,
        Msg::CalSel(d) => s.cal_sel = d,
        Msg::ConvTable(b) => s.conv_table = b,
        Msg::QuickFilter(c, v) => {
            s.tbl.q.filters.clear();
            if c == "due" && v == "overdue" {
                s.tbl.q.filters.push(Filter {
                    col: "due".into(),
                    op: "lt".into(),
                    value: today_iso(),
                });
                s.tbl.q.filters.push(Filter {
                    col: "status".into(),
                    op: "in".into(),
                    value: "Open,In progress".into(),
                });
            } else if !v.is_empty() {
                let op = if v.contains(',') { "in" } else { "eq" };
                s.tbl.q.filters.push(Filter {
                    col: c,
                    op: op.into(),
                    value: v,
                });
            }
            s.tbl.q.page = 1;
            return load_table(s);
        }
        Msg::ToggleFilters => s.fopen = !s.fopen,
        Msg::Faq(i) => s.faq = if s.faq == Some(i) { None } else { Some(i) },
        Msg::CalMove(d) => s.cal_off = if d == 0 { 0 } else { s.cal_off + d },
        Msg::DashTasks(Ok(v)) => s.dash_tasks = rows_of(&v),
        Msg::DashFu(Ok(v)) => s.dash_fu = rows_of(&v),
        Msg::DashTasks(Err(_)) | Msg::DashFu(Err(_)) | Msg::IntBanner(Err(_)) => {}
        Msg::CompanyLoaded(Ok(v)) => {
            s.set.company_saved = v
                .as_object()
                .map(|o| {
                    o.values()
                        .any(|x| x.as_str().map(|t| !t.trim().is_empty()).unwrap_or(false))
                })
                .unwrap_or(false);
        }
        Msg::CompanyLoaded(Err(_)) | Msg::GridLoaded(Err(_)) => {}
        Msg::GridLoaded(Ok(v)) => {
            s.set.grid = v.clone();
            s.set.grid_page = v["pageSize"]
                .as_str()
                .and_then(|x| x.trim().parse::<i64>().ok())
                .filter(|n| (5..=200).contains(n))
                .unwrap_or(0);
        }
        Msg::IntBanner(Ok(v)) => s.set.integ = v.as_array().cloned().unwrap_or_default(),
        Msg::PermRole(r) => s.set.perm_role = r,
        Msg::GridReset => {
            for k in [
                "density",
                "rowHeight",
                "pageSize",
                "cols_people",
                "cols_companies",
            ] {
                s.set.values.remove(k);
            }
            return update(s, Msg::SetSave);
        }
        Msg::GridCol(res, key, on) => {
            let mut v = grid_order(&s.set.values, &res);
            if let Some(e) = v.iter_mut().find(|(k, _)| *k == key) {
                e.1 = on;
            }
            s.set.values.insert(format!("cols_{res}"), grid_spec(&v));
        }
        Msg::GridMove(res, key, d) => {
            let mut v = grid_order(&s.set.values, &res);
            if let Some(i) = v.iter().position(|(k, _)| *k == key) {
                let j = i as i32 + d;
                if i > 0 && j >= 1 && (j as usize) < v.len() {
                    v.swap(i, j as usize);
                }
            }
            s.set.values.insert(format!("cols_{res}"), grid_spec(&v));
        }
        Msg::Editor(k, a) => {
            let edit = a.is_edit();
            let c = s.set.editors.entry(k.clone()).or_default();
            c.perform(a);
            if edit {
                let txt = c.text();
                let txt = txt.strip_suffix(char::from(10)).unwrap_or(&txt).to_string();
                if k == "prompt" {
                    s.set.prompt_text = txt;
                } else {
                    s.set.values.insert(k, txt);
                }
            }
        }
        Msg::OpenPrompt(m) => match m {
            Some(edit) => {
                let txt = s.set.prompt_text.clone();
                s.set.editors.insert(
                    "prompt".into(),
                    iced::widget::text_editor::Content::with_text(&txt),
                );
                s.dialog = Dialog::Prompt(edit);
            }
            None => s.dialog = Dialog::None,
        },
        Msg::UserAct(id, choice) => {
            let roles: Vec<Value> = s.set.roles["roles"].as_array().cloned().unwrap_or_default();
            if choice == "Resend invite" {
                return call(
                    s,
                    "POST",
                    format!("/api/users/{id}/resend-invite"),
                    Some(json!({})),
                    Msg::UserCode,
                );
            } else if choice == "Switch off" || choice == "Switch on" {
                return update(s, Msg::UserActive(id, choice == "Switch on"));
            } else if let Some(name) = choice.strip_prefix("Make ") {
                if let Some(r) = roles.iter().find(|r| sv(&r["name"]) == name) {
                    let rid = sv(&r["id"]);
                    return call(
                        s,
                        "PATCH",
                        format!("/api/users/{id}"),
                        Some(json!({"role_id": rid})),
                        Msg::UserDone,
                    );
                }
            }
        }
        Msg::UserCode(Ok(v)) => {
            s.set.inv_code = sv(&v["invite_code"]);
            ok(s, "New invite code made. It is shown below, once.");
        }
        Msg::UserCode(Err(e)) => err(s, e),
        Msg::StartPage(v) => {
            s.set.values.insert("startPage".into(), v);
            return update(s, Msg::SetSave);
        }
        Msg::ProfileLoaded(Ok(v)) => {
            let p = sv(&v["startPage"]);
            if !p.is_empty() && s.page == "dashboard" && PAGE_KEYS.iter().any(|(k, _)| *k == p) {
                return go(s, p);
            }
        }
        Msg::ProfileLoaded(Err(_)) => {}
        Msg::SetTheme(d) => {
            s.dark = d;
            theme::save_dark(d);
        }
        Msg::ToggleTheme => {
            s.dark = !s.dark;
            theme::save_dark(s.dark);
        }
        Msg::Act(path, body) => {
            s.extra.busy = true;
            return call(s, "POST", path, body.or(Some(json!({}))), Msg::ActDone);
        }
        Msg::ActDone(r) => {
            s.extra.busy = false;
            match r {
                Ok(v) => {
                    let mut m = "Done.".to_string();
                    if v.get("sent") == Some(&json!(true)) {
                        m = "Email sent.".into();
                    }
                    if let Some(c) = v.get("call_id") {
                        m = format!("Call started ({}).", sv(c));
                    }
                    if let Some(u) = v.get("join_url") {
                        m = format!("Meeting created: {}", sv(u));
                    }
                    if let Some(u) = v.get("url").and_then(|u| u.as_str()) {
                        let _ = platform::open_url(u);
                        m = format!("Payment page: {u}");
                    }
                    if let Some(p) = v.get("paid") {
                        m = if p == &json!(true) {
                            "The provider says this is paid.".into()
                        } else {
                            "The provider says this is not paid yet.".into()
                        };
                    }
                    if v.get("spf").is_some() {
                        m = format!(
                            "SPF: {}, DKIM: {}, DMARC: {}, reputation: {}.",
                            sv(&v["spf"]),
                            sv(&v["dkim"]),
                            sv(&v["dmarc"]),
                            sv(&v["reputation"])
                        );
                    }
                    if let Some(n) = v.get("stopped") {
                        m = format!("Stopped {} running follow-up(s).", sv(n));
                    }
                    ok(s, &m);
                    if let Some(r) = &s.record {
                        if let Some(id) = r.id.clone() {
                            let res = r.res.clone();
                            return Task::batch([
                                load_extras(s, &res, &id),
                                call(s, "GET", format!("/api/records/{res}/{id}"), None, Msg::Rec),
                            ]);
                        }
                    }
                }
                Err(e) => err(s, e),
            }
        }
        Msg::EnrolledDone(r) => match r {
            Ok(v) => {
                let n = sv(&v["enrolled"]);
                let sk = v["skipped"].as_array().cloned().unwrap_or_default();
                let why: Vec<String> = sk
                    .iter()
                    .map(|x| format!("{}: {}", sv(&x["person"]), sv(&x["reason"])))
                    .collect();
                ok(
                    s,
                    &format!(
                        "Enrolled {n}.{}",
                        if why.is_empty() {
                            String::new()
                        } else {
                            format!(" Skipped: {}", why.join("; "))
                        }
                    ),
                );
                if let Some(r) = &s.record {
                    if let Some(id) = r.id.clone() {
                        let res = r.res.clone();
                        return load_extras(s, &res, &id);
                    }
                }
            }
            Err(e) => err(s, e),
        },
        Msg::StepsGot(Ok(v)) => {
            s.extra.steps = v
                .as_array()
                .cloned()
                .unwrap_or_default()
                .iter()
                .map(|x| StepEd {
                    name: sv(&x["name"]),
                    wait_value: sv(&x["wait_value"]),
                    wait_unit: sv(&x["wait_unit"]),
                    business: x["business_days"] == json!(true),
                    subject: sv(&x["subject"]),
                    body: sv(&x["body"]),
                    reply: x["reply_to_previous"] == json!(true),
                })
                .collect();
        }
        Msg::StepsGot(Err(e)) | Msg::EnrollsGot(Err(e)) | Msg::MilesGot(Err(e)) => err(s, e),
        Msg::EnrollsGot(Ok(v)) => s.extra.enrolls = v.as_array().cloned().unwrap_or_default(),
        Msg::MilesGot(Ok(v)) => s.extra.miles = v.as_array().cloned().unwrap_or_default(),
        Msg::StepSet(i, f, v) => {
            if let Some(x) = s.extra.steps.get_mut(i) {
                match f {
                    0 => x.name = v,
                    1 => x.wait_value = v,
                    2 => x.wait_unit = v,
                    3 => x.subject = v,
                    _ => x.body = v,
                }
            }
        }
        Msg::StepFlag(i, f, v) => {
            if let Some(x) = s.extra.steps.get_mut(i) {
                if f == 0 {
                    x.business = v
                } else {
                    x.reply = v
                }
            }
        }
        Msg::StepAdd => s.extra.steps.push(StepEd {
            wait_value: "1".into(),
            wait_unit: "days".into(),
            ..Default::default()
        }),
        Msg::StepDel(i) => {
            if i < s.extra.steps.len() {
                s.extra.steps.remove(i);
                s.extra.step_open = None;
            }
        }
        Msg::TabKey(back) => {
            return if back {
                iced::widget::operation::focus_previous()
            } else {
                iced::widget::operation::focus_next()
            };
        }
        Msg::PasteKey =>
        {
            #[cfg(target_arch = "wasm32")]
            if window_clipboard::take_paste_denied() {
                err(
                    s,
                    "Paste is blocked. Allow clipboard access for this site in the browser (lock icon next to the address), then try again.".into(),
                );
            }
        }
        Msg::Menu(id, open, multi) => {
            s.menu_open = open;
            s.active_dropdown = open.then_some(id);
            s.active_dropdown_multi = open && multi;
            s.dropdown_search.clear();
        }
        Msg::DropdownSearch(id, value) => {
            if s.active_dropdown == Some(id) {
                s.dropdown_search = value;
            }
        }
        Msg::CompleteContract => {
            if let Some(r) = &mut s.record {
                if r.res == "contracts" {
                    r.fields.insert("status".into(), "Completed".into());
                    return update(s, Msg::Save);
                }
            }
        }
        Msg::TblScroll(x, y, src) => {
            let nx = x.unwrap_or(s.tbl_x);
            let ny = y.unwrap_or(s.tbl_y);
            let (dx, dy) = ((nx - s.tbl_x).abs() > 0.5, (ny - s.tbl_y).abs() > 0.5);
            if !dx && !dy {
                return Task::none();
            }
            s.tbl_x = nx;
            s.tbl_y = ny;
            let to = |id: &'static str, x: Option<f32>, y: Option<f32>| -> Task<Msg> {
                iced::widget::operation::scroll_to(
                    iced::widget::Id::new(id),
                    iced::widget::scrollable::AbsoluteOffset { x, y },
                )
            };
            let mut tasks = vec![];
            if src != 0 && dx {
                tasks.push(to("tbl-head", Some(nx), None));
            }
            if src != 1 {
                tasks.push(to("tbl-mid", dx.then_some(nx), dy.then_some(ny)));
            }
            if src != 2 && dy {
                tasks.push(to("tbl-left", None, Some(ny)));
            }
            if src != 3 && dy {
                tasks.push(to("tbl-acts", None, Some(ny)));
            }
            return Task::batch(tasks);
        }
        Msg::EscKey if s.menu_open => {
            // the top layer is the dropdown: close only that
            s.menu_open = false;
            s.active_dropdown = None;
            s.active_dropdown_multi = false;
            s.dropdown_search.clear();
            ui::reset_menus();
        }
        Msg::EscKey => {
            if !matches!(s.dialog, Dialog::None) {
                s.dialog = Dialog::None;
            } else if s.fopen {
                s.fopen = false;
            } else if s.record.is_some() {
                s.edit_drawer = false;
                s.record = None;
                s.notice = None;
            }
        }
        Msg::OpenAddContacts => {
            s.dialog = Dialog::AddContacts(AcDlg::default());
            let body =
                json!({"page": 1, "page_size": 100, "search": "", "sort": [], "filters": []});
            return Task::batch([
                call(
                    s,
                    "POST",
                    "/api/records/sequences/query".into(),
                    Some(body.clone()),
                    Msg::AcSeqs,
                ),
                call(
                    s,
                    "POST",
                    "/api/records/people/query".into(),
                    Some(body),
                    Msg::AcPeople,
                ),
            ]);
        }
        Msg::AcSeqs(Ok(v)) => {
            if let Dialog::AddContacts(d) = &mut s.dialog {
                d.seqs = rows_of(&v)
                    .iter()
                    .map(|r| {
                        (
                            r.id.clone(),
                            r.data.get("sequence").map(sv).unwrap_or_default(),
                        )
                    })
                    .collect();
            }
        }
        Msg::AcPeople(Ok(v)) => {
            if let Dialog::AddContacts(d) = &mut s.dialog {
                d.people = rows_of(&v)
                    .iter()
                    .map(|r| {
                        let g = |k: &str| r.data.get(k).map(sv).unwrap_or_default();
                        (r.id.clone(), g("name"), g("company"), g("email"))
                    })
                    .collect();
            }
        }
        Msg::AcSeqs(Err(e)) | Msg::AcPeople(Err(e)) => err(s, e),
        Msg::AcSeq(n) => {
            if let Dialog::AddContacts(d) = &mut s.dialog {
                d.seq = d.seqs.iter().find(|(_, x)| *x == n).map(|(i, _)| i.clone());
            }
        }
        Msg::AcQuery(q) => {
            if let Dialog::AddContacts(d) = &mut s.dialog {
                d.q = q;
            }
        }
        Msg::AcToggle(id, on) => {
            if let Dialog::AddContacts(d) = &mut s.dialog {
                if on {
                    d.sel.insert(id);
                } else {
                    d.sel.remove(&id);
                }
            }
        }
        Msg::AcSubmit => {
            if let Dialog::AddContacts(d) = &s.dialog {
                match (&d.seq, d.sel.is_empty()) {
                    (Some(seq), false) => {
                        let path = format!("/api/sequences/{seq}/enroll");
                        let ids: Vec<String> = d.sel.iter().cloned().collect();
                        s.dialog = Dialog::None;
                        return Task::batch([
                            call(s, "POST", path, Some(json!({"people": ids})), Msg::ActDone),
                            load_table(s),
                        ]);
                    }
                    _ => err(s, "Choose a sequence and tick at least one contact.".into()),
                }
            }
        }
        Msg::DomainInput(v) => s.extra.domain_in = v,
        Msg::CheckDomain => {
            let d = s.extra.domain_in.trim().to_lowercase();
            if d.is_empty() {
                err(s, "Enter a domain, for example example.com.".into());
            } else {
                s.extra.busy = true;
                return call(
                    s,
                    "POST",
                    "/api/records/domains".into(),
                    Some(json!({"domain": d, "status": "Active"})),
                    Msg::DomainMade,
                );
            }
        }
        Msg::DomainMade(Ok(v)) => {
            let id = sv(&v["id"]);
            return call(
                s,
                "POST",
                format!("/api/domains/{id}/check"),
                Some(json!({})),
                Msg::ActDone,
            );
        }
        Msg::DomainMade(Err(e)) => {
            s.extra.busy = false;
            err(s, e);
        }
        Msg::StepOpen(i) => {
            s.extra.step_open = if s.extra.step_open == Some(i) {
                None
            } else {
                Some(i)
            }
        }
        Msg::StepDup(i) => {
            if let Some(x) = s.extra.steps.get(i) {
                let c = StepEd {
                    name: format!("{} (copy)", x.name),
                    wait_value: x.wait_value.clone(),
                    wait_unit: x.wait_unit.clone(),
                    business: x.business,
                    subject: x.subject.clone(),
                    body: x.body.clone(),
                    reply: x.reply,
                };
                s.extra.steps.insert(i + 1, c);
            }
        }
        Msg::StepMove(i, d) => {
            let j = i as i32 + d;
            if j >= 0 && (j as usize) < s.extra.steps.len() {
                s.extra.steps.swap(i, j as usize);
                s.extra.step_open = None;
            }
        }
        Msg::StepsSave => {
            if let Some(r) = &s.record {
                if let Some(id) = &r.id {
                    let steps: Vec<Value> = s.extra.steps.iter().map(|x| json!({"name": x.name, "wait_value": x.wait_value.trim().parse::<i64>().unwrap_or(-1), "wait_unit": x.wait_unit, "business_days": x.business, "subject": x.subject, "body": x.body, "reply_to_previous": x.reply})).collect();
                    return call(
                        s,
                        "PUT",
                        format!("/api/sequences/{id}/steps"),
                        Some(json!({"steps": steps})),
                        Msg::ActDone,
                    );
                }
            }
        }
        Msg::EnrollEmails(v) => s.extra.enroll_emails = v,
        Msg::Enroll => {
            if let Some(r) = &s.record {
                if let Some(id) = &r.id {
                    let emails: Vec<String> = s
                        .extra
                        .enroll_emails
                        .split([',', ';', '\n', ' '])
                        .filter(|e| !e.trim().is_empty())
                        .map(|e| e.trim().to_string())
                        .collect();

                    s.extra.enroll_emails.clear();
                    return call(
                        s,
                        "POST",
                        format!("/api/sequences/{id}/enroll"),
                        Some(json!({"emails": emails})),
                        Msg::EnrolledDone,
                    );
                }
            }
        }
        Msg::MTitle(v) => s.extra.m_title = v,
        Msg::MAmount(v) => s.extra.m_amount = v,
        Msg::MDue(v) => s.extra.m_due = v,
        Msg::MAdd => {
            if let Some(r) = &s.record {
                if let Some(id) = &r.id {
                    let cents = (s
                        .extra
                        .m_amount
                        .trim()
                        .replace(',', ".")
                        .parse::<f64>()
                        .unwrap_or(0.0)
                        * 100.0)
                        .round() as i64;
                    let mut b = json!({"title": s.extra.m_title, "amount_cents": cents});
                    if !s.extra.m_due.trim().is_empty() {
                        b["due"] = json!(s.extra.m_due.trim());
                    }
                    s.extra.m_title.clear();
                    s.extra.m_amount.clear();
                    s.extra.m_due.clear();
                    return call(
                        s,
                        "POST",
                        format!("/api/contracts/{id}/milestones"),
                        Some(b),
                        Msg::ActDone,
                    );
                }
            }
        }
        Msg::MAct(kind, id) => {
            return match kind.as_str() {
                "delete" => call(
                    s,
                    "DELETE",
                    format!("/api/milestones/{id}"),
                    None,
                    Msg::ActDone,
                ),
                "link" => call(
                    s,
                    "POST",
                    format!("/api/milestones/{id}/payment-link"),
                    Some(json!({})),
                    Msg::ActDone,
                ),
                _ => call(
                    s,
                    "POST",
                    format!("/api/milestones/{id}/refresh"),
                    Some(json!({})),
                    Msg::ActDone,
                ),
            };
        }
        Msg::ChatIn(v) => s.extra.chat_in = v,
        Msg::ChatSend => {
            let m = s.extra.chat_in.trim().to_string();
            if !m.is_empty() {
                s.extra.busy = true;
                s.extra.chat.push(json!({"role": "user", "content": m}));
                s.extra.chat_in.clear();
                return call(
                    s,
                    "POST",
                    "/api/assistant/chat".into(),
                    Some(json!({"message": m})),
                    Msg::ChatSent,
                );
            }
        }
        Msg::ChatSent(r) => {
            s.extra.busy = false;
            match r {
                Ok(v) => s
                    .extra
                    .chat
                    .push(json!({"role": "assistant", "content": sv(&v["reply"])})),
                Err(e) => err(s, e),
            }
        }
        Msg::ChatGot(Ok(v)) => s.extra.chat = v.as_array().cloned().unwrap_or_default(),
        Msg::ChatGot(Err(e)) => err(s, e),
        Msg::ChatClear => {
            return call(
                s,
                "DELETE",
                "/api/assistant/history".into(),
                None,
                Msg::ChatGot,
            )
        }
        Msg::Edit(k, v) => {
            if let Some(r) = &mut s.record {
                r.fields.insert(k, v);
            }
        }
        Msg::ContactValue(key, index, value) => {
            if let Some(r) = &mut s.record {
                let mut values =
                    contact_values(r.fields.get(&key).map(String::as_str).unwrap_or(""));
                if let Some(current) = values.get_mut(index) {
                    *current = value;
                    r.fields.insert(key, values.join("; "));
                }
            }
        }
        Msg::ContactAdd(key) => {
            if let Some(r) = &mut s.record {
                let value = r.fields.entry(key).or_default();
                value.push_str("; ");
            }
        }
        Msg::ContactRemove(key, index) => {
            if let Some(r) = &mut s.record {
                let mut values =
                    contact_values(r.fields.get(&key).map(String::as_str).unwrap_or(""));
                if index < values.len() {
                    values.remove(index);
                    r.fields.insert(key, values.join("; "));
                }
            }
        }
        Msg::Save => {
            if let Some(r) = &s.record {
                let res = registry::resource(&r.res).unwrap();
                let mut data = Map::new();
                for c in res.cols {
                    if let Some(v) = r.fields.get(c.key) {
                        data.insert(
                            c.key.into(),
                            if c.kind == ColKind::Number && !v.is_empty() {
                                v.parse::<f64>().map(|n| json!(n)).unwrap_or(json!(v))
                            } else {
                                json!(v)
                            },
                        );
                    }
                }
                let (m, p, body) = match &r.id {
                    Some(id) => (
                        "PUT",
                        format!("/api/records/{}/{}", r.res, id),
                        json!({"data": data, "row_version": r.version}),
                    ),
                    None => (
                        "POST",
                        format!("/api/records/{}", r.res),
                        Value::Object(data.clone()),
                    ),
                };
                return call(s, m, p, Some(body), Msg::Saved);
            }
        }
        Msg::Saved(Ok(_)) => {
            s.record = None;
            ok(s, "Saved.");
            return load_table(s);
        }
        Msg::Saved(Err(e)) => err(s, e),
        Msg::AskDelete => {
            if let Some(r) = &mut s.record {
                r.confirm_delete = true;
            }
        }
        Msg::Delete => {
            if let Some(r) = &s.record {
                if let Some(id) = &r.id {
                    return call(
                        s,
                        "DELETE",
                        format!("/api/records/{}/{}", r.res, id),
                        None,
                        Msg::Deleted,
                    );
                }
            }
        }
        Msg::Deleted(Ok(_)) => {
            s.record = None;
            ok(s, "Deleted.");
            return load_table(s);
        }
        Msg::Deleted(Err(e)) => err(s, e),
        Msg::Close => {
            s.edit_drawer = false;
            s.record = None;
            s.notice = None;
        }

        // ---- export ----
        Msg::OpenExport => {
            s.dialog = Dialog::Export(ExportDlg {
                res: s.tbl.res.clone(),
                format: "csv".into(),
                ..Default::default()
            });
            s.notice = None;
        }
        Msg::ExFormat(f) => {
            if let Dialog::Export(d) = &mut s.dialog {
                d.format = f
            }
        }
        Msg::ExAll(v) => {
            if let Dialog::Export(d) = &mut s.dialog {
                d.all_fields = v
            }
        }
        Msg::ExSel(v) => {
            if let Dialog::Export(d) = &mut s.dialog {
                d.selected_only = v
            }
        }
        Msg::ExStart => {
            if let Dialog::Export(d) = &s.dialog {
                let res = registry::resource(&d.res).unwrap();
                let cols: Vec<String> = res.table_cols().map(|c| c.key.to_string()).collect();
                let ids: Vec<String> = if d.selected_only {
                    s.tbl.selected.iter().cloned().collect()
                } else {
                    vec![]
                };
                let req = shared::ExportRequest {
                    format: d.format.clone(),
                    ids,
                    query: s.tbl.q.clone(),
                    all_fields: d.all_fields,
                    columns: cols,
                };
                return call(
                    s,
                    "POST",
                    format!("/api/records/{}/export", d.res),
                    serde_json::to_value(req).ok(),
                    Msg::ExStarted,
                );
            }
        }
        Msg::ExStarted(Ok(v)) | Msg::ExPolled(Ok(v)) => {
            let state = v
                .get("state")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            let id = sv(&v["id"]);
            if let Dialog::Export(d) = &mut s.dialog {
                d.job = Some(v);
            }
            match state.as_str() {
                "done" => {
                    return Task::perform(
                        s.api.clone().download(format!("/api/jobs/{id}/file")),
                        Msg::ExFile,
                    )
                }
                "failed" => {}
                _ => return Task::perform(async { sleep_ms(700).await }, |_| Msg::ExPoll),
            }
        }
        Msg::ExPoll => {
            if let Dialog::Export(d) = &s.dialog {
                if let Some(j) = &d.job {
                    return call(
                        s,
                        "GET",
                        format!("/api/jobs/{}", sv(&j["id"])),
                        None,
                        Msg::ExPolled,
                    );
                }
            }
        }
        Msg::ExStarted(Err(e)) | Msg::ExPolled(Err(e)) => err(s, e),
        Msg::ExFile(Ok(f)) => match platform::save_file(&f.name, &f.data) {
            Ok(n) => {
                s.dialog = Dialog::None;
                ok(s, &format!("Exported: {n}"));
            }
            Err(e) => err(s, e),
        },
        Msg::ExFile(Err(e)) => err(s, e),

        // ---- import ----
        Msg::OpenImport => {
            s.dialog = Dialog::Import(ImportDlg {
                res: s.tbl.res.clone(),
                on_dup: "skip".into(),
                ..Default::default()
            });
            s.notice = None;
        }
        Msg::Template => {
            return Task::perform(
                s.api
                    .clone()
                    .download(format!("/api/records/{}/import/template", s.tbl.res)),
                Msg::TemplateGot,
            );
        }
        Msg::TemplateGot(Ok(f)) => match platform::save_file(&f.name, &f.data) {
            Ok(n) => ok(s, &format!("Template saved: {n}")),
            Err(e) => err(s, e),
        },
        Msg::TemplateGot(Err(e)) => err(s, e),
        Msg::Pick => return Task::perform(platform::pick_file(), Msg::Picked),
        Msg::Picked(Some((name, data))) => {
            if let Dialog::Import(d) = &s.dialog {
                return Task::perform(
                    s.api.clone().upload(
                        format!("/api/records/{}/import/upload", d.res),
                        name,
                        data,
                    ),
                    Msg::Uploaded,
                );
            }
        }
        Msg::Picked(None) => {}
        Msg::Uploaded(Ok(v)) => {
            if let Dialog::Import(d) = &mut s.dialog {
                d.mapping = v["suggested"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .map(|x| x.as_str().map(|s| s.to_string()))
                            .collect()
                    })
                    .unwrap_or_default();
                d.job = Some(sv(&v["job_id"]));
                d.upload = Some(v);
                d.summary = None;
                d.ran = false;
            }
            return import_preview(s);
        }
        Msg::Uploaded(Err(e)) => err(s, e),
        Msg::Map(i, label) => {
            if let Dialog::Import(d) = &mut s.dialog {
                let res = registry::resource(&d.res).unwrap();
                if let Some(slot) = d.mapping.get_mut(i) {
                    *slot = res
                        .cols
                        .iter()
                        .find(|c| c.label == label)
                        .map(|c| c.key.to_string());
                }
                d.summary = None;
            }
            return import_preview(s);
        }
        Msg::ImPreview(Ok(v)) => {
            if let Dialog::Import(d) = &mut s.dialog {
                d.preview = v["rows"]
                    .as_array()
                    .map(|rows| {
                        rows.iter()
                            .map(|r| PvRow {
                                row: r["row"].as_u64().unwrap_or(0) as usize,
                                cells: r["cells"]
                                    .as_array()
                                    .map(|cs| {
                                        cs.iter()
                                            .map(|c| {
                                                let f = sv(&c["formatted"]);
                                                let parts: Vec<String> = f
                                                    .split("; ")
                                                    .filter(|x| !x.is_empty())
                                                    .map(|x| x.to_string())
                                                    .collect();
                                                PvCell {
                                                    key: sv(&c["key"]),
                                                    label: sv(&c["label"]),
                                                    original: sv(&c["original"]),
                                                    formatted: parts.clone(),
                                                    parts,
                                                }
                                            })
                                            .collect()
                                    })
                                    .unwrap_or_default(),
                            })
                            .collect()
                    })
                    .unwrap_or_default();
            }
        }
        Msg::ImPreview(Err(e)) => err(s, e),
        Msg::PvEdit(r, c, p, v) => {
            if let Dialog::Import(d) = &mut s.dialog {
                if let Some(x) = d
                    .preview
                    .get_mut(r)
                    .and_then(|row| row.cells.get_mut(c))
                    .and_then(|cell| cell.parts.get_mut(p))
                {
                    *x = v;
                }
                // a corrected value changes what the check would say
                d.summary = None;
            }
        }
        Msg::OnDup(v) => {
            if let Dialog::Import(d) = &mut s.dialog {
                d.on_dup = v
            }
        }
        Msg::ImCheck => return import_go(s),
        Msg::ImStarted(Ok(v)) | Msg::ImPolled(Ok(v)) => {
            let state = v
                .get("state")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            if let Dialog::Import(d) = &mut s.dialog {
                if state == "done" || state == "failed" || v.get("created").is_some() {
                    d.running = false;
                    d.summary = Some(
                        if v.get("summary").map(|x| !x.is_null()).unwrap_or(false)
                            && !state.is_empty()
                        {
                            let mut sm = v["summary"].clone();
                            sm["message"] = v["message"].clone();
                            sm["state"] = v["state"].clone();
                            sm
                        } else {
                            v
                        },
                    );
                    d.failed_job = d.job.clone();
                } else {
                    d.running = true;
                    return Task::perform(async { sleep_ms(700).await }, |_| Msg::ImPoll);
                }
            }
        }
        Msg::ImPoll => {
            if let Dialog::Import(d) = &s.dialog {
                if let Some(j) = &d.job {
                    return call(s, "GET", format!("/api/jobs/{j}"), None, Msg::ImPolled);
                }
            }
        }
        Msg::ImStarted(Err(e)) | Msg::ImPolled(Err(e)) => {
            if let Dialog::Import(d) = &mut s.dialog {
                d.running = false;
            }
            err(s, e)
        }
        Msg::ImFailed => {
            if let Dialog::Import(d) = &s.dialog {
                if let Some(j) = &d.failed_job {
                    return Task::perform(
                        s.api.clone().download(format!("/api/jobs/{j}/file")),
                        Msg::TemplateGot,
                    );
                }
            }
        }
        Msg::DlgClose => {
            s.revealed.clear();
            let reload = matches!(s.dialog, Dialog::Import(_));
            s.dialog = Dialog::None;
            if reload && !s.tbl.res.is_empty() {
                return load_table(s);
            }
        }

        // ---- settings ----
        Msg::Tab(t) => {
            s.revealed.clear();
            s.set.values.clear(); // each tab starts from what the server has, so values never leak between tabs
            s.set.tab = t;
            s.notice = None;
            return settings_load(s);
        }
        Msg::SetLoaded(Ok(v)) => match s.set.tab.as_str() {
            "users" => s.set.users = v.as_array().cloned().unwrap_or_default(),
            "usage" => s.set.usage = v,
            "integrations" => s.set.integ = v.as_array().cloned().unwrap_or_default(),
            _ => {
                if let Some(o) = v.as_object() {
                    for (k, x) in o {
                        s.set.values.insert(k.clone(), sv(x));
                    }
                }
                if s.set.tab == "company" {
                    for k in ["description", "products", "audience", "usp", "advantages"] {
                        let txt = s.set.values.get(k).cloned().unwrap_or_default();
                        s.set.editors.insert(
                            k.into(),
                            iced::widget::text_editor::Content::with_text(&txt),
                        );
                    }
                }
                if s.set.tab == "profile"
                    && s.set
                        .values
                        .get("name")
                        .map(|n| n.is_empty())
                        .unwrap_or(true)
                {
                    let n = s.me.as_ref().map(|m| m.name.clone()).unwrap_or_default();
                    s.set.values.insert("name".into(), n);
                }
            }
        },
        Msg::SetLoaded(Err(e)) => err(s, e),
        Msg::SetField(k, v) => {
            s.set.values.insert(k, v);
        }
        Msg::SetBool(k, v) => {
            s.set.values.insert(k, v.to_string());
        }
        Msg::SetSave => {
            let t = s.set.tab.clone();
            let mut o = Map::new();
            for (k, v) in &s.set.values {
                o.insert(
                    k.clone(),
                    if v == "true" || v == "false" {
                        json!(v == "true")
                    } else {
                        json!(v)
                    },
                );
            }
            return call(
                s,
                "PUT",
                format!("/api/settings/{t}"),
                Some(Value::Object(o)),
                Msg::SetSaved,
            );
        }
        Msg::SetSaved(Ok(_)) => {
            if s.set.tab == "grid" {
                let mut o = Map::new();
                for (k, v) in &s.set.values {
                    o.insert(k.clone(), json!(v));
                }
                s.set.grid = Value::Object(o);
                s.set.grid_page = s
                    .set
                    .values
                    .get("pageSize")
                    .and_then(|x| x.trim().parse::<i64>().ok())
                    .filter(|n| (5..=200).contains(n))
                    .unwrap_or(0);
            }
            ok(s, "Settings saved.")
        }
        Msg::SetSaved(Err(e)) => err(s, e),
        Msg::PromptEdit(v) => s.set.prompt_text = v,
        Msg::PromptSave => {
            return call(
                s,
                "PUT",
                "/api/assistant/prompt".into(),
                Some(json!({"prompt": s.set.prompt_text})),
                Msg::PromptDone,
            )
        }
        Msg::PromptReset => {
            return call(
                s,
                "DELETE",
                "/api/assistant/prompt".into(),
                None,
                Msg::PromptDone,
            )
        }
        Msg::PromptDone(Ok(v)) => {
            if v.get("effective").is_some() {
                s.set.prompt_text = sv(&v["effective"]);
                s.set.prompt = v;
                if matches!(s.dialog, Dialog::Prompt(_)) {
                    s.dialog = Dialog::None;
                }
            } else if v.get("roles").is_some() {
                s.set.roles = v;
            } else {
                s.set.prompt_text = sv(&s.set.prompt["effective"]);
                return call(
                    s,
                    "GET",
                    "/api/assistant/prompt".into(),
                    None,
                    Msg::PromptDone,
                );
            }
        }
        Msg::PromptDone(Err(e)) => err(s, e),
        Msg::InvName(v) => s.set.inv_name = v,
        Msg::InvEmail(v) => s.set.inv_email = v,
        Msg::InvRole(v) => s.set.inv_role = Some(v),
        Msg::Invite => {
            let rid = s.set.roles["roles"]
                .as_array()
                .and_then(|a| a.iter().find(|r| Some(sv(&r["name"])) == s.set.inv_role))
                .map(|r| sv(&r["id"]))
                .unwrap_or_default();
            return call(
                s,
                "POST",
                "/api/users".into(),
                Some(json!({"name": s.set.inv_name, "email": s.set.inv_email, "role_id": rid})),
                Msg::Invited,
            );
        }
        Msg::Invited(Ok(v)) => {
            s.set.inv_code = sv(&v["invite_code"]);
            s.set.inv_name.clear();
            s.set.inv_email.clear();
            return settings_load(s);
        }
        Msg::Invited(Err(e)) => err(s, e),
        Msg::UserActive(id, a) => {
            return call(
                s,
                "PATCH",
                format!("/api/users/{id}"),
                Some(json!({"active": a})),
                Msg::UserDone,
            )
        }
        Msg::UserDone(Ok(_)) => return settings_load(s),
        Msg::UserDone(Err(e)) => err(s, e),
        Msg::RoleDone(Ok(v)) => {
            if v.get("roles").is_some() {
                s.set.roles = v;
            } else {
                return settings_load(s);
            }
        }
        Msg::RoleDone(Err(e)) => err(s, e),
        Msg::NewRole(v) => s.set.new_role = v,
        Msg::RoleAdd => {
            return call(
                s,
                "POST",
                "/api/roles".into(),
                Some(json!({"name": s.set.new_role, "perms": {}})),
                Msg::RoleDone,
            )
        }
        Msg::PermToggle(rid, res, act, on) => {
            if let Some(roles) = s.set.roles["roles"].as_array_mut() {
                if let Some(r) = roles.iter_mut().find(|r| sv(&r["id"]) == rid) {
                    let list = r["perms"][&res].as_array().cloned().unwrap_or_default();
                    let mut l: Vec<Value> = list
                        .into_iter()
                        .filter(|x| x.as_str() != Some(&act))
                        .collect();
                    if on {
                        l.push(json!(act));
                    }
                    r["perms"][&res] = Value::Array(l);
                }
            }
        }
        Msg::RoleSave(rid) => {
            if let Some(r) = s.set.roles["roles"]
                .as_array()
                .and_then(|a| a.iter().find(|r| sv(&r["id"]) == rid))
            {
                return call(
                    s,
                    "PUT",
                    format!("/api/roles/{rid}"),
                    Some(json!({"name": r["name"], "perms": r["perms"]})),
                    Msg::RoleDone,
                );
            }
        }
        Msg::RoleDel(rid) => {
            return call(
                s,
                "DELETE",
                format!("/api/roles/{rid}"),
                None,
                Msg::RoleDone,
            )
        }
        Msg::PwCur(v) => s.set.pw_cur = v,
        Msg::PwNew(v) => s.set.pw_new = v,
        Msg::PwSave => {
            return call(
                s,
                "POST",
                "/api/auth/password".into(),
                Some(json!({"current": s.set.pw_cur, "new": s.set.pw_new})),
                Msg::PwDone,
            )
        }
        Msg::PwDone(Ok(_)) => {
            s.set.pw_cur.clear();
            s.set.pw_new.clear();
            ok(s, "Password changed.");
        }
        Msg::PwDone(Err(e)) => err(s, e),

        // ---- integrations ----
        Msg::IntOpen(key, mode) => {
            let row = s
                .set
                .integ
                .iter()
                .find(|r| sv(&r["key"]) == key)
                .cloned()
                .unwrap_or(Value::Null);
            let provider = if sv(&row["provider"]).is_empty() {
                row["providers"][0]["id"].as_str().unwrap_or("").to_string()
            } else {
                sv(&row["provider"])
            };
            let config = row["config"]
                .as_object()
                .map(|o| o.iter().map(|(k, v)| (k.clone(), sv(v))).collect())
                .unwrap_or_default();
            s.revealed.clear();
            s.dialog = Dialog::Integ(IntegDlg {
                key,
                provider,
                creds: BTreeMap::new(),
                config,
                mode,
            });
            s.notice = None;
        }
        Msg::IntProvider(p) => {
            if let Dialog::Integ(d) = &mut s.dialog {
                d.provider = p;
                d.creds.clear();
            }
        }
        Msg::IntCred(k, v) => {
            if let Dialog::Integ(d) = &mut s.dialog {
                d.creds.insert(k, v);
            }
        }
        Msg::IntCfg(k, v) => {
            if let Dialog::Integ(d) = &mut s.dialog {
                d.config.insert(k, v);
            }
        }
        Msg::IntConnect => {
            if let Dialog::Integ(d) = &s.dialog {
                return call(
                    s,
                    "POST",
                    format!("/api/integrations/{}/connect", d.key),
                    Some(json!({"provider": d.provider, "credentials": d.creds})),
                    Msg::IntDone,
                );
            }
        }
        Msg::IntSaveCfg => {
            if let Dialog::Integ(d) = &s.dialog {
                return call(
                    s,
                    "PUT",
                    format!("/api/integrations/{}/config", d.key),
                    Some(json!({"config": d.config})),
                    Msg::IntDone,
                );
            }
        }
        Msg::IntTest(k) => {
            return call(
                s,
                "POST",
                format!("/api/integrations/{k}/test"),
                Some(json!({})),
                Msg::IntDone,
            )
        }
        Msg::IntDisc(k) => {
            return call(
                s,
                "POST",
                format!("/api/integrations/{k}/disconnect"),
                Some(json!({})),
                Msg::IntDone,
            )
        }
        Msg::IntDone(Ok(v)) => {
            if let Some(url) = v.get("url").and_then(|u| u.as_str()) {
                return match platform::open_url(url) {
                    Ok(_) => Task::none(),
                    Err(e) => {
                        err(s, e);
                        Task::none()
                    }
                };
            } else {
                s.dialog = Dialog::None;
                ok(
                    s,
                    v.get("message").and_then(|x| x.as_str()).unwrap_or("Done."),
                );
            }
            return settings_load(s);
        }
        Msg::IntDone(Err(e)) => err(s, e),
    }
    Task::none()
}

fn import_go(s: &mut State) -> Task<Msg> {
    // The first press checks the file and saves nothing. The second press imports.
    if let Dialog::Import(d) = &mut s.dialog {
        let Some(job) = d.job.clone() else {
            return Task::none();
        };
        let check_only = d.summary.is_none();
        // values the user corrected in the preview
        let overrides: Vec<Value> = d
            .preview
            .iter()
            .flat_map(|r| {
                r.cells.iter().filter_map(move |c| {
                    let now = c.parts.join("; ");
                    (now != c.formatted.join("; "))
                        .then(|| json!({"row": r.row, "key": c.key, "value": now}))
                })
            })
            .collect();
        let body = json!({"mapping": d.mapping, "on_duplicate": d.on_dup, "overrides": overrides});
        if check_only {
            return Task::perform(
                s.api
                    .clone()
                    .call("POST", format!("/api/imports/{job}/check"), Some(body)),
                Msg::ImStarted,
            );
        }
        d.running = true;
        d.ran = true;
        return Task::perform(
            s.api
                .clone()
                .call("POST", format!("/api/imports/{job}/run"), Some(body)),
            Msg::ImStarted,
        );
    }
    Task::none()
}

/// Asks the server for the first rows of the file with the automatically formatted values.
fn import_preview(s: &mut State) -> Task<Msg> {
    if let Dialog::Import(d) = &s.dialog {
        if let Some(job) = d.job.clone() {
            return Task::perform(
                s.api.clone().call(
                    "POST",
                    format!("/api/imports/{job}/preview"),
                    Some(json!({"mapping": d.mapping})),
                ),
                Msg::ImPreview,
            );
        }
    }
    Task::none()
}

async fn sleep_ms(ms: u64) {
    #[cfg(target_arch = "wasm32")]
    {
        let p = js_sys::Promise::new(&mut |res, _| {
            if let Some(w) = web_sys::window() {
                let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(&res, ms as i32);
            }
        });
        let _ = wasm_bindgen_futures::JsFuture::from(p).await;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::thread::sleep(std::time::Duration::from_millis(ms));
    }
}

// ================= view =================

fn nav_icon(k: &str) -> &'static str {
    match k {
        "dashboard" => "dash",
        "tasks" => "check",
        "people" => "user",
        "companies" => "box",
        "lists" => "list",
        "enrichment" => "sparkle",
        "emails" => "mail",
        "templates" => "file",
        "sequences" => "layers",
        "domains" => "shield",
        "calls" => "phone",
        "conversations" => "chat",
        "meetings" => "cal",
        "contracts" => "brief",
        "followups" => "refresh",
        "research" => "globe",
        "campaigns" => "send",
        "schedule" => "clock",
        "reports" => "receipt",
        "settings" => "cog",
        "help" => "book",
        _ => "file",
    }
}

fn meta(k: &str) -> (&'static str, &'static str) {
    match k {
        "dashboard" => ("Dashboard", "A quick look at your workspace."),
        "tasks" => ("Tasks", "Work that needs to be done."),
        "people" => ("People", "Everyone in your contact database."),
        "companies" => ("Companies", "The companies your contacts work for."),
        "lists" => ("Lists", "Saved groups of contacts."),
        "enrichment" => ("Enrichment", "Add missing details to your records."),
        "emails" => ("Emails", "Email inbox and messages."),
        "templates" => ("Templates", "Reusable email templates."),
        "sequences" => ("Sequences", "Step-by-step email sequences."),
        "domains" => ("Domain Health", "Check your sending domains."),
        "calls" => ("Calls", "Calls with your contacts."),
        "conversations" => ("Conversations", "Messages and conversations."),
        "meetings" => ("Meetings", "Schedule and manage meetings."),
        "contracts" => (
            "Contracts",
            "Fixed-price and hourly contracts, from offer to closure.",
        ),
        "followups" => ("Follow-ups", "Contacts waiting for a follow-up."),
        "research" => ("Research", "Notes, competitors and data collections."),
        "campaigns" => ("All Campaigns", "Every campaign in one place."),
        "schedule" => ("Schedule", "When your campaigns go out."),
        "reports" => ("Reports", "Saved reports."),
        "settings" => ("Settings", "Your workspace details."),
        "help" => ("Help", "Answers to common questions."),
        _ => ("", ""),
    }
}

thread_local! { static WIDTH: std::cell::Cell<f32> = const { std::cell::Cell::new(1440.0) }; }
thread_local! { static HEIGHT: std::cell::Cell<f32> = const { std::cell::Cell::new(900.0) }; }
fn narrow() -> bool {
    WIDTH.with(|w| w.get()) < 1024.0
}
fn phone() -> bool {
    WIDTH.with(|w| w.get()) < 700.0
}

#[path = "pages.rs"]
mod pages;

fn view(s: &State) -> El<'_> {
    if s.me.is_none() {
        return view_login(s);
    }
    iced::widget::responsive(move |size| {
        WIDTH.with(|w| w.set(size.width));
        HEIGHT.with(|h| h.set(size.height));
        view_inner(s)
    })
    .into()
}

fn view_inner(s: &State) -> El<'_> {
    ui::begin_pick_pass(s.active_dropdown, &s.dropdown_search, s.dark);
    let p = ui::pal_of(s.dark);
    let main: El = scrollable(
        container({
            let add_meeting = s.page == "meetings" && s.ptab < 2 && can(s, "meetings", "create");
            let head: El = if add_meeting && phone() {
                // phone: the button sits at the right of the title line, as in the reference
                row![
                    container(page_header(s, p)).width(Length::Fill),
                    container(
                        ui::btn(p, ui::K::Pri, "Add Meeting", Some("plus"), true)
                            .on_press(Msg::New)
                    )
                    .padding(iced::Padding {
                        top: 22.0,
                        ..iced::Padding::ZERO
                    })
                ]
                .align_y(iced::Alignment::Start)
                .into()
            } else if add_meeting {
                row![
                    container(page_header(s, p)).width(Length::Fill),
                    container(
                        ui::btn(p, ui::K::Pri, "Add Meeting", Some("plus"), false)
                            .on_press(Msg::New)
                    )
                    .padding(iced::Padding {
                        top: 6.0,
                        ..iced::Padding::ZERO
                    })
                ]
                .align_y(iced::Alignment::Start)
                .into()
            } else {
                page_header(s, p)
            };
            let mut c = column![head].spacing(12);
            if s.notice.is_some() {
                c = c.push(notice(s));
            }
            c.push(view_page(s))
        })
        .padding(iced::Padding {
            top: 13.0,
            right: 16.0,
            bottom: 12.0,
            left: 15.0,
        })
        .width(Length::Fill),
    )
    .style(ui::scroll_style)
    .width(Length::Fill)
    .height(Length::Fill)
    .id(iced::widget::Id::new("main-page-scroll"))
    .into();
    let right = column![header_bar(s, p), main]
        .width(Length::Fill)
        .height(Length::Fill);
    let base: El = if narrow() {
        if s.sb_open {
            iced::widget::stack![
                container(right).width(Length::Fill).height(Length::Fill),
                container(Space::new())
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .style(ui::scrim_s),
                row![sidebar(s, p), vline_sb()]
            ]
            .into()
        } else {
            container(right)
                .width(Length::Fill)
                .height(Length::Fill)
                .style(ui::fill(|p| p.bg, 0.0))
                .into()
        }
    } else {
        container(row![sidebar(s, p), vline_sb(), right])
            .width(Length::Fill)
            .height(Length::Fill)
            .style(ui::fill(|p| p.bg, 0.0))
            .into()
    };
    let drawer_rec = s.record.as_ref().filter(|r| {
        (r.id.is_none() && r.res != "templates")
            || s.edit_drawer
            || !(pages::has_detail(&s.page) || r.res == "people")
    });
    if s.fopen && drawer_rec.is_none() {
        iced::widget::stack![
            base,
            scrim(),
            container(
                container(pages::filter_drawer(s))
                    .width(if phone() {
                        Length::Fill
                    } else {
                        Length::Fixed(420.0)
                    })
                    .height(Length::Fill)
                    .style(ui::drawer_s)
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .align_right(Length::Fill)
        ]
        .into()
    } else if let Some(r) = drawer_rec.filter(|r| r.res == "tasks") {
        // Tasks add/edit is a centred dialog in the artifact, not a side drawer.
        iced::widget::stack![
            base,
            scrim(),
            container(
                container(view_task_dialog(s, r))
                    .max_width(720)
                    .style(ui::modal_s)
            )
            .center(Length::Fill)
            .padding(24)
        ]
        .into()
    } else if let Some(r) = drawer_rec {
        iced::widget::stack![
            base,
            scrim(),
            container(
                container(view_record(s, r))
                    .width(if phone() {
                        Length::Fill
                    } else {
                        Length::Fixed(480.0)
                    })
                    .height(Length::Fill)
                    .style(ui::drawer_s)
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .align_right(Length::Fill)
        ]
        .into()
    } else if let Some(r) = s
        .record
        .as_ref()
        .filter(|r| r.res == "people" && r.id.is_some() && !s.edit_drawer)
    {
        iced::widget::stack![
            base,
            scrim(),
            container(
                container(pages::person_panel(s, r))
                    .width(if phone() {
                        Length::Fill
                    } else {
                        Length::Fixed(620.0)
                    })
                    .height(Length::Fill)
                    .style(ui::drawer_s)
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .align_right(Length::Fill)
        ]
        .into()
    } else if !matches!(s.dialog, Dialog::None) {
        iced::widget::stack![
            base,
            scrim(),
            container(
                container(
                    scrollable(container(view_dialog(s, &s.dialog)).padding(24))
                        .style(ui::scroll_style)
                )
                .max_width(if matches!(&s.dialog, Dialog::Import(_)) {
                    760
                } else {
                    640
                })
                .max_height(680)
                .style(ui::modal_s)
            )
            .center(Length::Fill)
            .padding(24)
        ]
        .into()
    } else {
        base
    }
}

/// Dark backdrop behind a drawer or dialog. It takes the clicks (nothing behind it reacts)
/// and a click on it closes the drawer or dialog.
fn scrim<'a>() -> El<'a> {
    iced::widget::mouse_area(
        container(Space::new())
            .width(Length::Fill)
            .height(Length::Fill)
            .style(ui::scrim_s),
    )
    .on_press(Msg::EscKey)
    .into()
}

fn vline_sb<'a>() -> El<'a> {
    ui::vline(|p| p.sbb, Length::Fill)
}

fn header_bar(s: &State, p: ui::P) -> El<'_> {
    let can_add = registry::resource(&s.tbl.res)
        .map(|r| can(s, r.perm, "create"))
        .unwrap_or(false)
        && matches!(
            s.page.as_str(),
            "people" | "companies" | "campaigns" | "schedule" | "reports"
        );
    let mut r = row![
        ui::icon_btn(p, "panel", 36.0).on_press(Msg::ToggleSidebar),
        ui::tb("ReachAI", 16.0).color(p.fg),
        Space::new().width(4),
        container(
            row![
                ui::icon("search", 16.0, p.mfg),
                ui::muted(
                    p,
                    if phone() {
                        "Search"
                    } else {
                        "Search anything..."
                    },
                    14.0
                )
                .width(Length::Fill),
                if phone() {
                    Element::from(Space::new())
                } else {
                    container(ui::muted(p, "⌘K", 11.0))
                        .padding([2, 6])
                        .style(ui::outline(|p| p.mutc, |p| p.bd, 5.0))
                        .into()
                },
            ]
            .spacing(8)
            .align_y(iced::Alignment::Center)
        )
        .padding([0, 12])
        .center_y(36)
        .width(if phone() {
            Length::Fixed(150.0)
        } else {
            Length::FillPortion(1)
        })
        .style(ui::outline(|p| ui::mix(p.bg, p.card, 0.4), |p| p.bd, 8.0)),
        Space::new().width(Length::Fill),
    ]
    .spacing(12)
    .align_y(iced::Alignment::Center);
    if can_add {
        let one = registry::resource(&s.tbl.res)
            .map(|r| r.one.to_lowercase())
            .unwrap_or_default();
        r = r.push(
            ui::btn(p, ui::K::Pri, &format!("Add {}", one), Some("plus"), true).on_press(Msg::New),
        );
    }
    r = r
        .push(ui::vline(|p| p.bd, 24.into()))
        .push(ui::icon_btn(p, if s.dark { "sun" } else { "moon" }, 36.0).on_press(Msg::ToggleTheme))
        .push(iced::widget::stack![
            ui::icon_btn(p, "bell", 36.0).on_press(Msg::Go("settings:notif".into())),
            container(
                container(Space::new())
                    .width(8)
                    .height(8)
                    .style(ui::fill(|p| p.des, 4.0))
            )
            .align_right(Length::Fill)
            .align_top(Length::Fill)
            .padding([8, 9])
        ])
        .push(
            button(ui::avatar_tint(
                &s.me
                    .as_ref()
                    .map(|m| ui::user_initials(&m.name))
                    .unwrap_or_default(),
                32.0,
            ))
            .padding(0)
            .style(ui::kind_style(ui::K::Ghost))
            .on_press(Msg::Go("settings:profile".into())),
        );
    column![
        container(r)
            .padding(iced::Padding {
                top: 0.0,
                right: 24.0,
                bottom: 0.0,
                left: 20.0,
            })
            .height(63)
            .center_y(63)
            .width(Length::Fill)
            .style(ui::fill(|p| p.bg, 0.0)),
        ui::hline(|p| p.bd)
    ]
    .into()
}

fn page_header(s: &State, p: ui::P) -> El<'_> {
    let key = if s.record.is_some() {
        s.tbl.res.as_str()
    } else {
        s.page.as_str()
    };
    let (title, sub) = meta(if key == "research" || s.page == "research" {
        "research"
    } else {
        key
    });
    let (title, sub) = if title.is_empty() {
        (s.page.as_str(), "")
    } else {
        (title, sub)
    };
    column![
        if s.page == "dashboard" {
            Space::new().height(0).into()
        } else {
            let group = registry::NAV
                .iter()
                .find(|(_, it)| it.iter().any(|(k, _)| *k == s.page.as_str()))
                .map(|(g, _)| *g)
                .unwrap_or("");
            let mut b = row![ui::muted(p, "Dashboard", 12.0)]
                .spacing(6)
                .align_y(iced::Alignment::Center);
            if s.page != "dashboard" {
                if !group.is_empty() {
                    b = b
                        .push(ui::icon("chevR", 12.0, p.mfg))
                        .push(ui::muted(p, group, 12.0));
                }
                b = b
                    .push(ui::icon("chevR", 12.0, p.mfg))
                    .push(ui::t(title, 12.0).color(p.fg));
            }
            El::from(container(b).height(20).center_y(20))
        },
        ui::tb(title, 22.0).color(p.fg),
        ui::muted(p, sub, 14.0),
    ]
    .spacing(2)
    .into()
}

fn notice(s: &State) -> El<'_> {
    let p = ui::pal_of(s.dark);
    match &s.notice {
        Some((good, m)) => {
            container(ui::t(m.clone(), 14.0).color(if *good { p.suc } else { p.des }))
                .padding([8, 12])
                .width(Length::Fill)
                .style({
                    let g = *good;
                    ui::outline(|p| p.card, move |p| if g { p.suc } else { p.des }, 8.0)
                })
                .into()
        }
        None => Space::new().into(),
    }
}

fn view_login(s: &State) -> El<'_> {
    let p = ui::pal_of(s.dark);
    let tabs = row![
        tab_btn("Sign in", s.auth_tab == 0, Msg::AuthTab(0)),
        tab_btn("Create company", s.auth_tab == 1, Msg::AuthTab(1)),
        tab_btn("Accept invite", s.auth_tab == 2, Msg::AuthTab(2))
    ]
    .spacing(4);
    let inp = |k: &'static str, label: &'static str, secret: bool| -> El<'_> {
        let t = ui::input(label, s.f.get(k).map(|x| x.as_str()).unwrap_or(""))
            .on_input(move |v| Msg::Field(k, v))
            .on_submit(Msg::Submit);
        let t: El = if secret {
            ui::secret_row(p, t, s.revealed.contains(k), Msg::Reveal(k.to_string()))
        } else {
            t.into()
        };
        column![ui::label(label), t].spacing(8).into()
    };
    let mut c = column![
        row![
            ui::icon("zap", 24.0, p.pri),
            ui::tb("ReachAI", 22.0).color(p.fg)
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center),
        tabs
    ]
    .spacing(16);
    if s.auth_tab == 1 {
        c = c
            .push(inp("company", "Company name", false))
            .push(inp("name", "Your name", false));
    }
    c = c.push(inp("email", "Email", false));
    if s.auth_tab == 2 {
        c = c.push(inp("code", "Invite code", false));
    }
    c = c.push(inp("password", "Password", true));
    c = c.push(
        ui::btn(
            p,
            ui::K::Pri,
            match s.auth_tab {
                0 => "Sign in",
                1 => "Create company",
                _ => "Join",
            },
            None,
            false,
        )
        .width(Length::Fill)
        .on_press(Msg::Submit),
    );
    if let Some((_, m)) = &s.notice {
        c = c.push(ui::t(m.clone(), 14.0).color(p.des));
    }
    container(container(c.width(380)).padding(28).style(ui::card_s))
        .center(Length::Fill)
        .style(ui::fill(|p| p.bg, 0.0))
        .into()
}

fn tab_pill<'a>(tabs: Vec<El<'a>>) -> El<'a> {
    let mut r = row![].spacing(2);
    for t in tabs {
        r = r.push(t);
    }
    let pill = container(r).padding(3).style(ui::fill(|p| p.mutc, 10.0));
    if narrow() {
        scrollable(pill)
            .direction(scrollable::Direction::Horizontal(
                scrollable::Scrollbar::new().width(0).scroller_width(0),
            ))
            .into()
    } else {
        pill.into()
    }
}

fn tab_btn(label: &str, on: bool, m: Msg) -> El<'static> {
    button(container(ui::tm(label.to_string(), 13.0)).center_y(Length::Fill))
        .padding([0, 12])
        .height(30)
        .style(ui::seg_style(on))
        .on_press(m)
        .into()
}

fn sidebar<'a>(s: &'a State, p: ui::P) -> El<'a> {
    let mut c = column![].spacing(2);
    for (group, items) in registry::NAV {
        let shown: Vec<&(&str, &str)> = items
            .iter()
            .filter(|(k, _)| {
                let pm = page_perm(k);
                pm.is_empty() || can(s, pm, "view")
            })
            .collect();
        if shown.is_empty() {
            continue;
        }
        if let Some((group_page, _)) = shown.first() {
            c = c.push(
                button(
                    container(
                        row![
                            ui::tm(group.to_uppercase(), 11.0)
                                .color(p.sbm)
                                .width(Length::Fill),
                            ui::icon("chevD", 12.0, p.sbm)
                        ]
                        .align_y(iced::Alignment::Center),
                    )
                    .padding(iced::Padding {
                        top: 10.0,
                        right: 12.0,
                        bottom: 4.0,
                        left: 12.0,
                    }),
                )
                .padding(0)
                .style(ui::kind_style(ui::K::Ghost))
                .width(Length::Fill)
                .on_press(Msg::Go((*group_page).to_string())),
            );
        }
        for (k, label) in shown {
            let on = s.page == *k;
            let col = if on { p.pri_ink } else { p.sbi };
            c = c.push(
                button(
                    container(
                        row![
                            ui::icon(nav_icon(k), 18.0, col),
                            ui::tm(label.to_string(), 14.0)
                        ]
                        .spacing(12)
                        .align_y(iced::Alignment::Center),
                    )
                    .center_y(Length::Fill),
                )
                .width(Length::Fill)
                .height(36)
                .padding([0, 12])
                .style(ui::nav_style(on))
                .on_press(Msg::Go(k.to_string())),
            );
        }
    }
    let name = s.me.as_ref().map(|m| m.name.clone()).unwrap_or_default();
    let role = s.me.as_ref().map(|m| m.role.clone()).unwrap_or_default();
    let foot = container(
        row![
            ui::avatar_tint(&ui::user_initials(&name), 32.0),
            column![
                ui::tm(name, 14.0).color(p.sbt),
                ui::t(role, 12.0).color(p.sbm)
            ]
            .spacing(0)
            .width(Length::Fill),
            ui::icon_btn(p, "x", 28.0).on_press(Msg::Logout),
        ]
        .spacing(10)
        .align_y(iced::Alignment::Center),
    )
    .padding(12);
    let head = container(
        container(ui::tb("blackmemon", 26.0).color(iced::Color::WHITE))
            .width(Length::Fill)
            .height(Length::Fill)
            .center(Length::Fill)
            .style(|_: &Theme| container::Style {
                background: Some(iced::Background::Color(iced::Color::BLACK)),
                border: iced::border::rounded(6),
                ..Default::default()
            }),
    )
    .padding([4, 18])
    .height(63);
    container(column![
        head,
        ui::hline(|p| p.sbb),
        scrollable(container(c).padding(iced::Padding {
            top: 12.0,
            right: 12.0,
            bottom: 8.0,
            left: 12.0,
        }))
        .direction(scrollable::Direction::Vertical(
            scrollable::Scrollbar::new()
                .width(4)
                .scroller_width(4)
                .margin(2)
        ))
        .style(ui::scroll_style)
        .height(Length::Fill),
        ui::hline(|p| p.sbb),
        foot
    ])
    .width(259)
    .height(Length::Fill)
    .style(ui::fill(|p| p.sb, 0.0))
    .into()
}

fn view_page(s: &State) -> El<'_> {
    let p = ui::pal_of(s.dark);
    if let Some(r) = &s.record {
        if (r.id.is_some() || r.res == "templates") && !s.edit_drawer && pages::has_detail(&s.page)
        {
            return pages::detail(s, r);
        }
    }
    if let Some(v) = pages::page(s) {
        return v;
    }
    match s.page.as_str() {
        "dashboard" => view_dash(s),
        "settings" => view_settings(s),
        "help" => container(ui::t("Use the sidebar to open a page. Click a name to open its full record. Use Import and Export above each table for People and Companies files. Ask your Owner for access if a page is missing.", 14.0).color(p.fg))
            .padding(20)
            .width(Length::Fill)
            .style(ui::card_s)
            .into(),
        "research" => {
            let mut r = row![].spacing(2);
            for (i, (l, key)) in registry::RESEARCH_TABS.iter().enumerate() {
                r = r.push(tab_btn(l, s.tbl.res == *key, Msg::Go(format!("research:{i}"))));
            }
            column![
                container(r).padding(3).style(ui::fill(|p| p.mutc, 10.0)),
                view_table(s)
            ]
            .spacing(16)
            .into()
        }
        _ => view_table(s),
    }
}

fn stat_card<'a>(p: ui::P, label: &str, value: String, ic: &str, tone: usize) -> El<'a> {
    let tones = [p.pri, p.c3, p.av[2], p.av[4]];
    let tc = tones[tone % 4];
    container(
        column![row![
            column![
                ui::muted(p, label.to_string(), 12.0),
                ui::tb(value, 26.0).color(p.fg)
            ]
            .spacing(2)
            .width(Length::Fill),
            container(ui::icon(ic, 20.0, tc))
                .center(40)
                .style(move |_: &Theme| container::Style {
                    background: Some(iced::Background::Color(ui::alpha(tc, 0.16))),
                    border: iced::border::rounded(10),
                    ..Default::default()
                }),
        ]
        .align_y(iced::Alignment::Start),]
        .spacing(8),
    )
    .padding(20)
    .width(Length::Fill)
    .height(100)
    .style(ui::card_s)
    .into()
}

fn view_dash(s: &State) -> El<'_> {
    let p = ui::pal_of(s.dark);
    let mut cards: Vec<El> = vec![];
    if let Some(counts) = s.dash.get("counts").and_then(|c| c.as_object()) {
        let picks = [
            ("people", "People", "user"),
            ("companies", "Companies", "box"),
            ("emails", "Emails", "mail"),
            ("meetings", "Meetings", "cal"),
        ];
        let mut n = 0;
        for (k, label, ic) in picks {
            if counts.contains_key(k) {
                cards.push(stat_card(p, label, sv(&counts[k]), ic, n));
                n += 1;
            }
        }
    }
    let line = |label: String, v: String| -> El<'_> {
        row![
            ui::t(label, 14.0).color(p.fg).width(Length::Fill),
            ui::tm(v, 14.0).color(p.fg)
        ]
        .into()
    };
    let mut left = column![ui::tb("Tasks", 16.0).color(p.fg)].spacing(12);
    if !s.dash["open_tasks"].is_null() {
        left = left.push(line("Open tasks".into(), sv(&s.dash["open_tasks"])));
    }
    if !s.dash["upcoming_meetings"].is_null() {
        left = left.push(line(
            "Upcoming meetings".into(),
            sv(&s.dash["upcoming_meetings"]),
        ));
    }
    let mut right = column![ui::tb("Emails", 16.0).color(p.fg)].spacing(12);
    if let Some(m) = s.dash["emails_by_status"].as_object() {
        for (k, v) in m {
            right = right.push(
                row![
                    ui::badge(k.clone(), ui::status_kind(k)),
                    Space::new().width(Length::Fill),
                    ui::tm(sv(v), 14.0).color(p.fg)
                ]
                .align_y(iced::Alignment::Center),
            );
        }
    }
    let per = if phone() {
        1
    } else if narrow() {
        2
    } else {
        4
    };
    let mut stats = column![].spacing(16);
    let mut it = cards.into_iter().peekable();
    while it.peek().is_some() {
        let mut r = row![].spacing(16);
        for _ in 0..per {
            match it.next() {
                Some(c) => r = r.push(c),
                None => r = r.push(Space::new().width(Length::Fill)),
            }
        }
        stats = stats.push(r);
    }
    column![
        stats,
        row![
            container(left)
                .padding(20)
                .width(Length::Fill)
                .style(ui::card_s),
            container(right)
                .padding(20)
                .width(Length::Fill)
                .style(ui::card_s)
        ]
        .spacing(16)
    ]
    .spacing(16)
    .into()
}

const ROW_H: f32 = 65.0;
const HEAD_H: f32 = 36.0;

/// Cuts a text to fit `max` pixels and ends it with an ellipsis. The bool says if it was cut.
fn ellipsize(v: &str, size: f32, max: f32) -> (String, bool) {
    if ui::text_w(v, size) <= max {
        return (v.to_string(), false);
    }
    let dots = ui::text_w("…", size);
    let mut out = String::new();
    for ch in v.chars() {
        out.push(ch);
        if ui::text_w(&out, size) + dots > max {
            out.pop();
            break;
        }
    }
    (format!("{}…", out.trim_end()), true)
}

fn cell<'a>(
    p: ui::P,
    c: &shared::Column,
    v: String,
    link: bool,
    o: &TblOpts,
    max_w: f32,
) -> El<'a> {
    if c.key == "missing" && !v.is_empty() {
        let mut r = row![].spacing(6).align_y(iced::Alignment::Center);
        for part in v.split(", ") {
            r = r.push(ui::badge(part.to_string(), ui::BK::Warn));
        }
        return r.into();
    }
    if c.key == "fields_found" && o.fields_of > 0 && !v.is_empty() {
        return ui::t(format!("{} of {} fields", v, o.fields_of), 14.0)
            .color(p.fg)
            .wrapping(iced::widget::text::Wrapping::None)
            .into();
    }
    if v.is_empty() {
        return if o.dash {
            ui::t("-", 14.0).color(p.fg).into()
        } else {
            Space::new().into()
        };
    }
    let v = if c.kind == ColKind::Number && c.key != "progress" {
        commas(&v)
    } else {
        v
    };
    let v = match o.prefix.iter().find(|(k, _)| *k == c.key) {
        Some((_, pre)) => format!("{pre}{v}"),
        None => v,
    };
    let v = match o.suffix.iter().find(|(k, _)| *k == c.key) {
        Some((_, sfx)) if v == "1" => format!("{v} {}", sfx.trim_end_matches('s')),
        Some((_, sfx)) => format!("{v} {sfx}"),
        None => v,
    };
    // Websites are shown without the scheme, like the artifact (https://acme.com -> acme.com).
    let v = if c.kind == ColKind::Url {
        v.trim_start_matches("https://")
            .trim_start_matches("http://")
            .trim_end_matches('/')
            .to_string()
    } else {
        v
    };
    let v = if c.kind == ColKind::Time && o.ampm {
        // 09:30 -> 9:30 AM
        match v
            .split_once(':')
            .and_then(|(h, m)| Some((h.parse::<u32>().ok()?, m)))
        {
            Some((h, m)) => format!(
                "{}:{} {}",
                if h % 12 == 0 { 12 } else { h % 12 },
                m,
                if h < 12 { "AM" } else { "PM" }
            ),
            None => v,
        }
    } else {
        v
    };
    let v = if c.kind == ColKind::Date && !o.raw_dates {
        fmt_date(&v, o.short_dates)
    } else {
        v
    };
    // Several values in one cell (separated by ; or |) are shown as separate boxes.
    if c.kind == ColKind::Text && !c.key.ends_with("size") {
        let parts: Vec<String> = v
            .split([';', '|'])
            .map(|x| x.trim().to_string())
            .filter(|x| !x.is_empty())
            .collect();
        if parts.len() > 1 {
            return ui::chips(p, &parts, max_w);
        }
    }
    // Long text is cut with an ellipsis so it never runs into the next column; the full text is a tooltip.
    let is_badge = c.key == "status"
        || (c.kind == ColKind::Select && ["priority", "outcome", "state"].contains(&c.key));
    let (shown, cut) = if is_badge {
        (v.clone(), false)
    } else {
        ellipsize(&v, 14.0, max_w)
    };
    let full = v.clone();
    let tip = move |e: El<'a>| -> El<'a> {
        if cut {
            iced::widget::tooltip(
                e,
                container(ui::t(full.clone(), 12.0).color(p.fg))
                    .padding([4, 8])
                    .style(ui::card_s),
                iced::widget::tooltip::Position::Top,
            )
            .into()
        } else {
            e
        }
    };
    let v = shown;
    if link {
        return tip(button(ui::link_text(v, 14.0, ui::link_color(p)))
            .style(ui::plain_style)
            .padding(0)
            .into());
    }
    if c.key == "status"
        || (c.kind == ColKind::Select && ["priority", "outcome", "state"].contains(&c.key))
    {
        let shown = o
            .status_map
            .iter()
            .find(|(k, _)| *k == v)
            .map(|(_, l)| l.to_string())
            .unwrap_or_else(|| v.clone());
        let kind = if shown == "Scheduled" && !o.status_map.is_empty() {
            ui::BK::Warn
        } else {
            ui::status_kind(&shown)
        };
        return ui::badge(shown, kind);
    }
    tip(ui::t(v, 14.0)
        .color(p.fg)
        .wrapping(iced::widget::text::Wrapping::None)
        .into())
}

/// Width of one table column: widest of header and cells (like the artifact's auto-sized table).
fn col_width(c: &shared::Column, rows: &[Row], o: &TblOpts) -> f32 {
    let mut w = ui::text_w(c.label, 12.0) * 1.1 + 18.0;
    for r in rows {
        let v = r.data.get(c.key).map(sv).unwrap_or_default();
        let cw = if c.key == "missing" {
            v.split(", ")
                .filter(|x| !x.is_empty())
                .map(|x| ui::text_w(x, 12.0) * 1.1 + 24.0)
                .sum::<f32>()
        } else if c.key == "fields_found" && o.fields_of > 0 {
            ui::text_w(&format!("{} of {} fields", v, o.fields_of), 14.0)
        } else if c.key == "status" || (c.kind == ColKind::Select && c.key != "company_size") {
            ui::text_w(&v, 12.0) * 1.1 + 18.0
        } else {
            ui::text_w(&v, 14.0)
        };
        w = w.max(cw);
    }
    (w + 24.0).clamp(80.0, 360.0)
}

#[derive(Default, Clone)]
pub struct TblOpts {
    pub title: Option<String>,
    pub sub: Option<String>,
    /// quick filters: (label, column, value); empty value = all
    pub chips: Vec<(String, String, String)>,
    pub avatars: Option<bool>,
    pub square: bool,
    pub add_label: Option<String>,
    pub plain_name: bool,
    /// no checkbox column
    pub no_select: bool,
    /// show "-" in empty cells (some artifact tables do, record tables stay blank)
    pub dash: bool,
    /// column key shown as a muted second line under the name
    pub sub_key: Option<&'static str>,
    pub bold_name: bool,
    /// dates as "Dec 3" instead of "Dec 3, 2026"
    pub short_dates: bool,
    /// do not print the quick-filter line (a tab already shows it)
    pub quiet_filters: bool,
    /// artifact layout where the header row touches the search row
    pub tight: bool,
    /// show only these columns (key, label) in this order
    pub cols: Option<Vec<(&'static str, &'static str)>>,
    /// row action button: (label, left icon); default is "Actions" with a chevron
    pub action: Option<(&'static str, &'static str)>,
    /// "N of M fields" total for the Fields found column
    pub fields_of: u32,
    pub no_add: bool,
    /// text added after a value, e.g. ("used_in", "steps")
    pub suffix: Vec<(&'static str, &'static str)>,
    /// extra outline button before the add button: (label, page to open)
    pub top_extra: Option<(&'static str, &'static str)>,
    /// sequence rows: Open, Activate/Pause and a delete icon instead of the Actions menu
    pub seq_actions: bool,
    /// text put before a value, e.g. ("value", "$")
    pub prefix: Vec<(&'static str, &'static str)>,
    /// columns shown as underlined links
    pub link_cols: Vec<&'static str>,
    /// show dates as stored (2026-11-20)
    pub raw_dates: bool,
    /// text shown under the header row when there are no records
    pub empty_text: Option<String>,
    /// switch in the card header: (label, page message, selected)
    pub seg: Vec<(String, String, bool)>,
    /// dropdown filters beside the search box: (column key, label for "all")
    pub filters: Vec<(&'static str, &'static str)>,
    /// placeholder of the search box
    pub search_hint: Option<String>,
    /// times as 9:00 AM
    pub ampm: bool,
    /// how a stored status is shown: (stored, shown)
    pub status_map: Vec<(&'static str, &'static str)>,
}

/// 1840 -> "1,840"
fn commas(v: &str) -> String {
    let (int, rest) = match v.find('.') {
        Some(i) => (&v[..i], &v[i..]),
        None => (v, ""),
    };
    if int.is_empty() || !int.chars().all(|c| c.is_ascii_digit()) || int.len() < 4 {
        return v.to_string();
    }
    let mut out = String::new();
    for (i, ch) in int.chars().enumerate() {
        if i > 0 && (int.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out + rest
}

fn today_iso() -> String {
    let (y, m, d) = platform::today();
    format!("{y:04}-{m:02}-{d:02}")
}

/// Tasks: how the stored values are shown (the database keeps Open / In progress / Done).
/// Open and In progress tasks past their due date show as Overdue.
fn task_display(key: &str, v: &str, r: &Row) -> String {
    match key {
        "due" => fmt_date(v, true),
        "status" => {
            let due = r.data.get("due").map(sv).unwrap_or_default();
            if v != "Done" && !due.is_empty() && due.as_str() < today_iso().as_str() {
                return "Overdue".into();
            }
            match v {
                "Open" => "Pending".into(),
                "In progress" => "In Progress".into(),
                "Done" => "Completed".into(),
                o => o.to_string(),
            }
        }
        _ => v.to_string(),
    }
}

fn fmt_date(v: &str, short: bool) -> String {
    const M: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let p: Vec<&str> = v.split('-').collect();
    if p.len() == 3 {
        if let (Ok(y), Ok(m), Ok(d)) = (
            p[0].parse::<u32>(),
            p[1].parse::<usize>(),
            p[2].parse::<u32>(),
        ) {
            if (1..=12).contains(&m) {
                return if short {
                    format!("{} {}", M[m - 1], d)
                } else {
                    format!("{} {}, {}", M[m - 1], d, y)
                };
            }
        }
    }
    v.to_string()
}

fn view_table(s: &State) -> El<'_> {
    table_card(s, &TblOpts::default())
}

fn table_card<'a>(s: &'a State, o: &TblOpts) -> El<'a> {
    let p = ui::pal_of(s.dark);
    let Some(res) = registry::resource(&s.tbl.res) else {
        return Space::new().into();
    };
    let owned: Vec<shared::Column> = match &o.cols {
        Some(list) => list
            .iter()
            .filter_map(|(k, l)| res.col(k).map(|c| shared::Column { label: l, ..*c }))
            .collect(),
        None => res.table_cols().copied().collect(),
    };
    let owned = if matches!(res.key, "people" | "companies") {
        apply_cols_spec(owned, &sv(&s.set.grid[format!("cols_{}", res.key)]))
    } else {
        owned
    };
    let cols: Vec<&shared::Column> = owned.iter().collect();
    let perm = res.perm;
    let row_h = grid_row_h(s);
    let (total, pg, size) = s
        .tbl
        .data
        .as_ref()
        .map(|d| (d.total, d.page, d.page_size.max(1)))
        .unwrap_or((0, 1, 25));
    let pages = ((total + size - 1) / size).max(1);

    // title row: title + count, Import / Add
    let sub_line: El = if o.sub.as_deref() == Some("") {
        Space::new().into()
    } else if o.chips.is_empty() {
        ui::muted(
            p,
            o.sub.clone().unwrap_or(format!("{} records", total)),
            12.0,
        )
        .into()
    } else {
        let mut cr = row![].spacing(6);
        for (l, col, val) in &o.chips {
            let on = if val.is_empty() {
                s.tbl.q.filters.is_empty()
            } else {
                s.tbl.q.filters.iter().any(|f| {
                    &f.col == col && (&f.value == val || (val == "overdue" && f.op == "lt"))
                })
            };
            cr = cr.push(
                button(ui::tm(l.clone(), 12.0))
                    .padding([2, 10])
                    .style(ui::seg_style(on))
                    .on_press(Msg::QuickFilter(col.clone(), val.clone())),
            );
        }
        if phone() {
            // a phone shows all chips, in as many lines as needed
            cr.wrap().vertical_spacing(6).into()
        } else if narrow() {
            scrollable(cr)
                .direction(scrollable::Direction::Horizontal(
                    scrollable::Scrollbar::new().width(0).scroller_width(0),
                ))
                .width(Length::Fill)
                .into()
        } else {
            cr.into()
        }
    };
    let title_col = column![
        ui::tb(o.title.clone().unwrap_or(res.label.to_string()), 16.0).color(p.fg),
        sub_line
    ]
    .spacing(4)
    .width(Length::Fill);
    let mut btns: Vec<El> = vec![];
    let mut btns_w = 0.0f32;
    if !o.seg.is_empty() {
        btns_w += o
            .seg
            .iter()
            .map(|(l, _, _)| ui::text_w(l, 12.0) + 28.0)
            .sum::<f32>()
            + 6.0;
    }
    if !o.seg.is_empty() {
        let mut sg = row![].spacing(2);
        for (l, m, on) in &o.seg {
            sg = sg.push(tab_btn(l, *on, Msg::Go(m.clone())));
        }
        btns.push(
            container(sg)
                .padding(3)
                .style(ui::fill(|p| p.mutc, 10.0))
                .into(),
        );
    }
    if res.import && can(s, perm, "create") {
        btns_w += ui::text_w("Import", 12.0) + 28.0;
        btns.push(
            ui::btn(p, ui::K::Out, "Import", None, true)
                .on_press(Msg::OpenImport)
                .into(),
        );
    }
    if let Some((l, pg)) = o.top_extra.filter(|_| !phone()) {
        btns.push(
            ui::btn(p, ui::K::Out, l, None, true)
                .on_press(Msg::Go(pg.into()))
                .into(),
        );
    }
    if can(s, perm, "create") && !o.no_add {
        btns_w += ui::text_w(
            &o.add_label
                .clone()
                .unwrap_or(format!("Add {}", res.one.to_lowercase())),
            12.0,
        ) + 50.0;
        btns.push(
            ui::btn(
                p,
                ui::K::Pri,
                &o.add_label
                    .clone()
                    .unwrap_or(format!("Add {}", res.one.to_lowercase())),
                Some("plus"),
                true,
            )
            .on_press(Msg::New)
            .into(),
        );
    }
    // on a phone the buttons go under the title, in as many lines as they need (like the reference)
    // (like the reference, which wraps only when title and buttons do not fit on one line)
    let sub_w = if o.chips.is_empty() {
        ui::text_w(&o.sub.clone().unwrap_or(format!("{total} records")), 12.0)
    } else {
        o.chips
            .iter()
            .map(|(l, _, _)| ui::text_w(l, 12.0) + 26.0)
            .sum::<f32>()
    };
    let title_w = ui::text_w(&o.title.clone().unwrap_or(res.label.to_string()), 16.0).max(sub_w);
    let fits = title_w + btns_w + 24.0 < WIDTH.with(|w| w.get()) - 33.0 - 40.0;
    let top: El = if phone() && !fits {
        let mut r = row![].spacing(8);
        for b in btns {
            r = r.push(b);
        }
        column![title_col, r.wrap().vertical_spacing(8)]
            .spacing(12)
            .into()
    } else {
        let mut r = row![title_col].spacing(8).align_y(iced::Alignment::Start);
        for b in btns {
            r = r.push(b);
        }
        r.into()
    };

    // tools row: search + Export + filter
    let search_box: El = container(
        row![
            ui::icon("search", 16.0, p.mfg),
            ui::input(o.search_hint.as_deref().unwrap_or("Search"), &s.tbl.search)
                .on_input(Msg::Search)
                .on_submit(Msg::RunSearch)
                .style(|th, st| {
                    let mut x = ui::input_style(th, st);
                    x.border.width = 0.0;
                    x.background = iced::Background::Color(iced::Color::TRANSPARENT);
                    x
                })
        ]
        .spacing(0)
        .align_y(iced::Alignment::Center),
    )
    .padding([0, 10])
    .width(if phone() {
        Length::Fill
    } else if o.filters.is_empty() {
        Length::Fixed(360.0)
    } else {
        Length::Fixed(340.0)
    })
    .style(ui::outline(|p| ui::mix(p.bg, p.card, 0.4), |p| p.bd, 8.0))
    .into();
    let mut ef = row![].spacing(8).align_y(iced::Alignment::Center);
    if can(s, perm, "export") {
        ef = ef.push(
            ui::btn(p, ui::K::Out, "Export", Some("download"), true).on_press(Msg::OpenExport),
        );
    }
    ef = ef
        .push(ui::btn(p, ui::K::Out, "Filter", Some("filter"), true).on_press(Msg::ToggleFilters));
    let tools: El = if phone() {
        // phone: search on its own line, Export and Filter under it on the right
        column![search_box, row![Space::new().width(Length::Fill), ef]]
            .spacing(12)
            .into()
    } else {
        row![
            search_box,
            if o.filters.is_empty() {
                Element::from(Space::new())
            } else {
                pages::filter_row(s, p, &o.filters)
            },
            Space::new().width(Length::Fill),
            ef
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center)
        .into()
    };

    let active: Vec<String> = s
        .tbl
        .q
        .filters
        .iter()
        .map(|f| {
            format!(
                "{} {} {}",
                res.col(&f.col).map(|c| c.label).unwrap_or(&f.col),
                f.op,
                f.value
            )
        })
        .collect();

    // table: frozen first column + horizontally scrolling rest, fixed row height so both line up
    let sort_btn = |c: &shared::Column, w: f32, lp: f32| -> El<'_> {
        let arrow = match s.tbl.q.sort.first() {
            Some(k) if k.col == c.key => {
                if k.desc {
                    "  ▼"
                } else {
                    "  ▲"
                }
            }
            _ => "",
        };
        button(container(ui::tm(format!("{}{}", c.label, arrow), 12.0)).center_y(Length::Fill))
            .style(|th, st| {
                let mut x = ui::kind_style(ui::K::Ghost)(th, st);
                x.background = None;
                x.text_color = ui::pal(th).mfg;
                x
            })
            .padding(iced::Padding {
                top: 0.0,
                right: 12.0,
                bottom: 0.0,
                left: lp,
            })
            .width(w)
            .height(HEAD_H)
            .on_press(Msg::Sort(c.key.to_string()))
            .into()
    };
    let rows = s
        .tbl
        .data
        .as_ref()
        .map(|d| d.rows.as_slice())
        .unwrap_or(&[]);
    let all_sel = !rows.is_empty() && rows.iter().all(|r| s.tbl.selected.contains(&r.id));
    let show_av = o
        .avatars
        .unwrap_or(matches!(res.key, "people" | "companies"));
    let widths: Vec<f32> = cols.iter().map(|c| col_width(c, rows, o)).collect();
    let name_w =
        widths[0].max(120.0 + if show_av { 40.0 } else { 0.0 }) + if show_av { 40.0 } else { 0.0 };
    let name_w = if let Some(k) = o.sub_key {
        let sub = rows
            .iter()
            .map(|r| ui::text_w(&r.data.get(k).map(sv).unwrap_or_default(), 12.0))
            .fold(0.0, f32::max);
        name_w.max(sub + 44.0)
    } else {
        name_w
    };
    let name_w = name_w.max(if show_av { 220.0 } else { 228.0 });
    let mut widths = widths;
    let seq_act = o.seq_actions && !phone();
    let mut act_w = if seq_act { 200.0_f32 } else { 117.0_f32 };
    {
        // The artifact's table fills the card: spare width is shared in proportion to content width.
        let sidebar = if narrow() { 0.0 } else { 260.0 };
        let avail = WIDTH.with(|w| w.get()) - sidebar - 33.0 - if o.no_select { 0.0 } else { 56.0 };
        let rest = widths.iter().skip(1).sum::<f32>() + act_w;
        if name_w + rest < avail {
            let k = (avail - name_w) / rest;
            for w in widths.iter_mut().skip(1) {
                *w *= k;
            }
            act_w *= k;
        } else if narrow() && !phone() {
            // tablet: squeeze the middle columns (down to 70%) so more of the table is visible without scrolling
            let mid = widths.iter().skip(1).sum::<f32>();
            let k = ((avail - name_w - act_w) / mid).clamp(0.7, 1.0);
            for w in widths.iter_mut().skip(1) {
                *w *= k;
            }
        }
    }
    let chk_pad = iced::Padding {
        top: 0.0,
        right: 12.0,
        bottom: 0.0,
        left: 20.0,
    };
    let chk_w = if o.no_select { 0.0 } else { 56.0 };
    let name_pad = iced::Padding {
        top: 0.0,
        right: 12.0,
        bottom: 0.0,
        left: if o.no_select { 20.0 } else { 12.0 },
    };
    let left_head = column![
        container(
            row![
                if o.no_select {
                    Element::from(Space::new())
                } else {
                    container(ui::check(all_sel).on_toggle(Msg::ToggleAll))
                        .width(56)
                        .padding(chk_pad)
                        .into()
                },
                sort_btn(cols[0], name_w, if o.no_select { 20.0 } else { 12.0 })
            ]
            .align_y(iced::Alignment::Center)
        )
        .width(Length::Fill)
        .height(HEAD_H)
        .center_y(HEAD_H),
        ui::hline(|p| p.bd)
    ];
    let mid_w = widths.iter().skip(1).sum::<f32>() + if phone() { act_w } else { 0.0 };
    let mut left = column![];
    let mut right_head = row![];
    for (i, c) in cols.iter().enumerate().skip(1) {
        right_head = right_head.push(sort_btn(c, widths[i], 12.0));
    }
    let act_head = container(ui::tm("Actions", 12.0).color(p.mfg))
        .width(act_w)
        .padding(iced::Padding {
            top: 0.0,
            right: 20.0,
            bottom: 0.0,
            left: 12.0,
        })
        .height(HEAD_H)
        .center_y(HEAD_H)
        .align_x(if seq_act {
            iced::alignment::Horizontal::Left
        } else {
            iced::alignment::Horizontal::Right
        });
    // The Actions column is frozen on the right edge (always visible, like the frozen name column).
    // On a phone there is no room for it, so it scrolls with the row.
    let act_head: El = if phone() {
        right_head = right_head.push(act_head);
        Space::new().into()
    } else {
        act_head.into()
    };
    let acts_head = column![
        container(act_head).height(HEAD_H).center_y(HEAD_H),
        ui::hline(|p| p.bd)
    ];
    let mut acts = column![];
    let right_head_col = column![
        container(right_head).height(HEAD_H).center_y(HEAD_H),
        ui::hline(|p| p.bd)
    ];
    let mut right = column![];
    for r in rows {
        let name = r.data.get(cols[0].key).map(sv).unwrap_or_default();
        let id = r.id.clone();
        let shown = if name.is_empty() {
            "(no name)".to_string()
        } else {
            name.clone()
        };
        let (disp, name_cut) = ellipsize(
            &shown,
            14.0,
            (name_w - 24.0 - if show_av { 40.0 } else { 0.0 }).max(40.0),
        );
        let mut nm = row![if o.no_select {
            Element::from(Space::new())
        } else {
            container(
                ui::check(s.tbl.selected.contains(&r.id))
                    .on_toggle(move |on| Msg::Toggle(id.clone(), on)),
            )
            .width(56)
            .padding(chk_pad)
            .into()
        }]
        .align_y(iced::Alignment::Center)
        .spacing(0);
        let name_btn: El = button(if o.bold_name {
            ui::link_text_w(
                shown.clone(),
                14.0,
                if o.plain_name {
                    p.fg
                } else {
                    ui::link_color(p)
                },
                iced::font::Weight::Semibold,
            )
        } else if o.plain_name {
            ui::t(disp.clone(), 14.0)
                .color(p.fg)
                .wrapping(iced::widget::text::Wrapping::None)
                .into()
        } else {
            ui::link_text(disp.clone(), 14.0, ui::link_color(p))
        })
        .style(ui::plain_style)
        .padding(0)
        .on_press(Msg::Open(r.id.clone()))
        .into();
        // the full name is a tooltip when it was cut
        let name_btn: El = if name_cut {
            iced::widget::tooltip(
                name_btn,
                container(ui::t(shown.clone(), 12.0).color(p.fg))
                    .padding([4, 8])
                    .style(ui::card_s),
                iced::widget::tooltip::Position::Top,
            )
            .into()
        } else {
            name_btn
        };
        let text_col: El = if let Some(k) = o.sub_key {
            let sub = r.data.get(k).map(sv).unwrap_or_default();
            column![
                name_btn,
                ui::muted(p, sub, 12.0).wrapping(iced::widget::text::Wrapping::None)
            ]
            .spacing(1)
            .into()
        } else {
            name_btn
        };
        let mut nm_in = row![].spacing(8).align_y(iced::Alignment::Center);
        if show_av {
            nm_in = nm_in.push(if o.square {
                ui::tile(&shown, 32.0)
            } else {
                ui::avatar(&shown, 32.0)
            });
        }
        let nm_in = nm_in.push(text_col);
        nm = nm.push(container(nm_in).width(name_w).padding(name_pad));
        left = left.push(column![
            container(nm)
                .height(row_h - 1.0)
                .center_y(row_h - 1.0)
                .width(Length::Fill),
            ui::hline(|p| p.bd)
        ]);
        let mut rr = row![];
        for (i, c) in cols.iter().enumerate().skip(1) {
            let mut v = r.data.get(c.key).map(sv).unwrap_or_default();
            if s.tbl.res == "tasks" {
                v = task_display(c.key, &v, r);
            }
            let link = o.link_cols.contains(&c.key);
            rr = rr.push(
                container(cell(p, c, v, link, o, widths[i] - 20.0))
                    .width(widths[i])
                    .padding([0, 12])
                    .height(row_h - 1.0)
                    .center_y(row_h - 1.0),
            );
        }
        let act_cell = container(if seq_act {
            let st = r.data.get("status").map(sv).unwrap_or_default();
            let mut b =
                row![ui::btn(p, ui::K::Out, "Open", None, true).on_press(Msg::Open(r.id.clone()))]
                    .spacing(4)
                    .align_y(iced::Alignment::Center);
            if st != "Completed" {
                b = b.push(
                    ui::btn(
                        p,
                        ui::K::Pri,
                        if st == "Active" { "Pause" } else { "Activate" },
                        None,
                        true,
                    )
                    .on_press(Msg::Open(r.id.clone())),
                );
            }
            b = b.push(ui::icon_btn(p, "trash", 32.0).on_press(Msg::Open(r.id.clone())));
            El::from(b)
        } else {
            match o.action {
                Some((l, ic)) => ui::btn(p, ui::K::Out, l, Some(ic), true),
                None => ui::btn_r(p, ui::K::Out, "Actions", "chevD"),
            }
            .on_press(Msg::Open(r.id.clone()))
            .into()
        })
        .width(act_w)
        .align_x(if seq_act {
            iced::alignment::Horizontal::Left
        } else {
            iced::alignment::Horizontal::Right
        })
        .padding(iced::Padding {
            top: 0.0,
            right: 20.0,
            bottom: 0.0,
            left: 12.0,
        })
        .height(row_h - 1.0)
        .center_y(row_h - 1.0);
        if phone() {
            rr = rr.push(act_cell);
        } else {
            acts = acts.push(column![act_cell, ui::hline(|p| p.bd)]);
        }
        right = right.push(column![rr, ui::hline_w(|p| p.bd, mid_w)]);
    }
    let lw = chk_w + name_w;
    // Header row (always visible) + body. The body is four scrollers that are kept in step (see Msg::TblScroll):
    // the middle one scrolls both ways and keeps its own bars at the bottom and side of the table, the header
    // follows it sideways, the frozen name column and the frozen Actions column follow it up and down.
    // (A horizontal scroller inside a vertical one draws nothing with the software renderer, so none are nested.)
    let no_bar_h = || {
        scrollable::Direction::Horizontal(scrollable::Scrollbar::new().width(0).scroller_width(0))
    };
    let no_bar_v =
        || scrollable::Direction::Vertical(scrollable::Scrollbar::new().width(0).scroller_width(0));
    let side_w = if phone() { 0.0 } else { act_w };
    let table_head = row![
        container(left_head).width(lw),
        ui::vline(|p| p.bd, Length::Fill),
        scrollable(right_head_col)
            .id(iced::widget::Id::new("tbl-head"))
            .direction(no_bar_h())
            .on_scroll(|v| Msg::TblScroll(Some(v.absolute_offset().x), None, 0))
            .width(Length::Fill),
        container(acts_head).width(side_w)
    ];
    let body_h = (HEIGHT.with(|h| h.get()) - 427.0)
        .max(240.0)
        .min((rows.len() as f32 * row_h + 14.0).max(1.0));
    let left = left.push(Space::new().height(14));
    let right = right.push(Space::new().height(14));
    let acts = acts.push(Space::new().height(14));
    let body_row = row![
        scrollable(left)
            .id(iced::widget::Id::new("tbl-left"))
            .direction(no_bar_v())
            .on_scroll(|v| Msg::TblScroll(None, Some(v.absolute_offset().y), 2))
            .width(lw)
            .height(Length::Fixed(body_h)),
        ui::vline(|p| p.bd, Length::Fill),
        scrollable(right)
            .id(iced::widget::Id::new("tbl-mid"))
            .direction(scrollable::Direction::Both {
                vertical: scrollable::Scrollbar::default(),
                horizontal: scrollable::Scrollbar::default(),
            })
            .style(ui::scroll_style)
            .on_scroll(|v| {
                let o = v.absolute_offset();
                Msg::TblScroll(Some(o.x), Some(o.y), 1)
            })
            .width(Length::Fill)
            .height(Length::Fixed(body_h)),
        scrollable(acts)
            .id(iced::widget::Id::new("tbl-acts"))
            .direction(no_bar_v())
            .on_scroll(|v| Msg::TblScroll(None, Some(v.absolute_offset().y), 3))
            .width(side_w)
            .height(Length::Fixed(body_h))
    ];
    let table = column![table_head, body_row, Space::new().height(22)];

    let mut foot_l = format!(
        "Showing {} {} · page {} of {}",
        rows.len(),
        res.label.to_lowercase(),
        pg,
        pages
    );
    if !s.tbl.selected.is_empty() {
        foot_l.push_str(&format!(" · {} selected", s.tbl.selected.len()));
    }
    let mut foot = row![ui::muted(p, foot_l, 12.0), Space::new().width(Length::Fill)];
    if !o.no_select
        && !s.tbl.selected.is_empty()
        && matches!(res.key, "people" | "companies")
        && can(s, "lists", "edit")
    {
        foot = foot.push(
            ui::btn(p, ui::K::Out, "Add to list", Some("plus"), true).on_press(Msg::OpenAddToList),
        );
    }
    let foot = foot
        .push(
            ui::btn(p, ui::K::Out, "Previous", None, true)
                .on_press_maybe((pg > 1).then(|| Msg::PageTo(pg - 1))),
        )
        .push(
            ui::btn(p, ui::K::Out, "Next", None, true)
                .on_press_maybe((pg < pages).then(|| Msg::PageTo(pg + 1))),
        )
        .spacing(8)
        .align_y(iced::Alignment::Center);

    let mut c = column![
        container(top).padding(iced::Padding {
            top: 23.0,
            right: 20.0,
            bottom: if o.tight { 8.0 } else { 16.0 },
            left: 20.0
        }),
        container(tools).padding([0, 20]),
        Space::new().height(if o.tight { 0.0 } else { 20.0 })
    ]
    .spacing(0);
    if !active.is_empty() && !o.quiet_filters {
        c = c.push(
            container(ui::muted(
                p,
                format!("Filters: {}", active.join(" · ")),
                12.0,
            ))
            .padding([0, 20]),
        );
    }
    c = c.push(ui::hline(|p| p.bd)).push(table);
    if rows.is_empty() && s.tbl.data.is_some() {
        c = c.push(
            container(ui::muted(
                p,
                o.empty_text
                    .clone()
                    .unwrap_or(format!("No {} yet.", res.label.to_lowercase())),
                14.0,
            ))
            .width(Length::Fill)
            .center_x(Length::Fill)
            .padding([24, 20]),
        );
    }
    if pages > 1 || !s.tbl.selected.is_empty() {
        c = c.push(container(foot).padding([12, 20]));
    }
    container(c).width(Length::Fill).style(ui::card_s).into()
}

fn view_record<'a>(s: &'a State, r: &'a RecordView) -> El<'a> {
    let p = ui::pal_of(s.dark);
    let res = registry::resource(&r.res).unwrap();
    let editable = if r.id.is_some() {
        can(s, res.perm, "edit")
    } else {
        can(s, res.perm, "create")
    };
    let title = if r.id.is_some() {
        format!("{} record", res.one)
    } else {
        format!("Add {}", res.one.to_lowercase())
    };
    let head = container(
        row![
            ui::tb(title, 18.0).color(p.fg).width(Length::Fill),
            ui::icon_btn(p, "x", 32.0).on_press(Msg::Close)
        ]
        .align_y(iced::Alignment::Center),
    )
    .padding([0, 20])
    .height(64)
    .center_y(64);
    let mut c = column![].spacing(16);
    let mut built: Vec<(&'static str, El)> = vec![];
    for col in res.cols {
        let val = r.fields.get(col.key).cloned().unwrap_or_default();
        let label = format!("{}{}", col.label, if col.required { " *" } else { "" });
        let k = col.key.to_string();
        let input: El = if is_multi_contact_field(&r.res, col.key) {
            let values = contact_values(&val);
            let mut rows = column![].spacing(6);
            for (index, value) in values.iter().enumerate() {
                let key = k.clone();
                let input: El = if editable {
                    ui::input(col.label, value)
                        .on_input(move |value| Msg::ContactValue(key.clone(), index, value))
                        .on_submit(Msg::Save)
                        .into()
                } else {
                    ui::input(col.label, value).into()
                };
                let row: El = if editable && index > 0 {
                    row![
                        container(input).width(Length::Fill),
                        ui::icon_btn(p, "x", 32.0).on_press(Msg::ContactRemove(k.clone(), index))
                    ]
                    .spacing(6)
                    .align_y(iced::Alignment::Center)
                    .into()
                } else {
                    input
                };
                rows = rows.push(row);
            }
            if editable {
                rows = rows.push(
                    ui::btn(p, ui::K::Out, "Add another", Some("plus"), true)
                        .on_press(Msg::ContactAdd(k.clone())),
                );
            }
            rows.into()
        } else if col.kind == ColKind::Select {
            let opts: Vec<String> = col.options.iter().map(|o| o.to_string()).collect();
            ui::pick(
                opts,
                if val.is_empty() { None } else { Some(val) },
                move |v| Msg::Edit(k.clone(), v),
            )
            .placeholder("Select")
            .width(Length::Fill)
            .into()
        } else {
            let t = ui::input(col.label, &val);
            if editable {
                t.on_input(move |v| Msg::Edit(k.clone(), v))
                    .on_submit(Msg::Save)
                    .into()
            } else {
                t.into()
            }
        };
        built.push((
            col.key,
            column![ui::label(label).color(p.fg), input]
                .spacing(8)
                .width(Length::Fill)
                .into(),
        ));
    }
    if r.res == "meetings" && !phone() {
        // artifact layout: Meeting / With + Date / Time + Length / Status
        let mut by: BTreeMap<&'static str, El> = built.into_iter().collect();
        let mut take = |k: &'static str| by.remove(k).unwrap_or_else(|| Space::new().into());
        for (a, b) in [
            ("", "meeting"),
            ("with", "date"),
            ("time", "length"),
            ("status", ""),
            ("host", "calendar"),
        ] {
            c = c.push(if a.is_empty() {
                take(b)
            } else if b.is_empty() {
                row![
                    container(take(a)).width(Length::FillPortion(1)),
                    Space::new().width(Length::FillPortion(1))
                ]
                .spacing(16)
                .into()
            } else {
                row![take(a), take(b)].spacing(16).into()
            });
        }
    } else {
        for (_, e) in built {
            c = c.push(e);
        }
    }
    if r.res == "lists" {
        c = c.push(ui::tb("Members", 15.0).color(p.fg));
        if s.list_members.is_empty() {
            c = c.push(ui::muted(
                p,
                "No records have been added to this list yet.",
                13.0,
            ));
        } else {
            for member in &s.list_members {
                let data = &member["data"];
                let primary = if member["resource"] == "people" {
                    sv(&data["name"])
                } else {
                    sv(&data["company"])
                };
                let secondary = if member["resource"] == "people" {
                    sv(&data["company"])
                } else {
                    sv(&data["website"])
                };
                c = c.push(
                    row![
                        ui::t(primary, 14.0)
                            .color(p.fg)
                            .width(Length::FillPortion(1)),
                        ui::muted(p, secondary, 13.0).width(Length::FillPortion(1)),
                    ]
                    .spacing(12)
                    .align_y(iced::Alignment::Center),
                );
            }
        }
    }
    if let Some(id) = &r.id {
        c = c.push(view_actions(s, r, id));
    }
    let mut foot = row![Space::new().width(Length::Fill)]
        .spacing(8)
        .align_y(iced::Alignment::Center);
    if r.id.is_some() && can(s, res.perm, "delete") {
        foot = if r.confirm_delete {
            foot.push(ui::muted(
                p,
                "Delete this record? This cannot be undone.",
                12.0,
            ))
            .push(ui::btn(p, ui::K::Des, "Yes, delete", None, false).on_press(Msg::Delete))
        } else {
            foot.push(
                ui::btn(p, ui::K::Out, "Delete", Some("trash"), false).on_press(Msg::AskDelete),
            )
        };
    }
    foot = foot.push(ui::btn(p, ui::K::Out, "Cancel", None, false).on_press(Msg::Close));
    if editable {
        foot = foot.push(
            ui::btn(
                p,
                ui::K::Pri,
                if r.id.is_some() {
                    "Save"
                } else if r.res == "meetings" {
                    "Create meeting"
                } else {
                    "Create"
                },
                None,
                false,
            )
            .on_press(Msg::Save),
        );
    }
    column![
        head,
        ui::hline(|p| p.bd),
        scrollable(container(c).padding(20))
            .style(ui::scroll_style)
            .height(Length::Fill),
        ui::hline(|p| p.bd),
        container(foot).padding(16)
    ]
    .into()
}

/// Task dialog: the same fields as the record form, laid out in two columns like the artifact.
fn view_task_dialog<'a>(s: &'a State, r: &'a RecordView) -> El<'a> {
    let p = ui::pal_of(s.dark);
    let res = registry::resource("tasks").unwrap();
    let editable = can(s, res.perm, if r.id.is_some() { "edit" } else { "create" });
    let field = |key: &'static str| -> El<'a> {
        let col = res.col(key).unwrap();
        let val = r.fields.get(key).cloned().unwrap_or_default();
        let label = format!("{}{}", col.label, if col.required { " *" } else { "" });
        let input: El = if col.kind == ColKind::Select {
            let opts: Vec<String> = col.options.iter().map(|o| o.to_string()).collect();
            ui::pick(
                opts,
                if val.is_empty() { None } else { Some(val) },
                move |v| Msg::Edit(key.to_string(), v),
            )
            .placeholder("Select")
            .width(Length::Fill)
            .into()
        } else {
            let t = ui::input(col.label, &val);
            if editable {
                t.on_input(move |v| Msg::Edit(key.to_string(), v))
                    .on_submit(Msg::Save)
                    .into()
            } else {
                t.into()
            }
        };
        column![ui::label(label).color(p.fg), input]
            .spacing(8)
            .width(Length::Fill)
            .into()
    };
    let pair = |a: &'static str, b: &'static str| -> El<'a> {
        if phone() {
            column![field(a), field(b)].spacing(16).into()
        } else {
            row![field(a), field(b)].spacing(16).into()
        }
    };
    let head = container(
        row![
            ui::tb(
                if r.id.is_some() {
                    "Edit task"
                } else {
                    "New task"
                },
                16.0
            )
            .color(p.fg)
            .width(Length::Fill),
            ui::icon_btn(p, "x", 32.0).on_press(Msg::Close)
        ]
        .align_y(iced::Alignment::Center),
    )
    .padding([0, 20])
    .height(56)
    .center_y(56);
    let body = column![
        field("task"),
        pair("type", "contact"),
        pair("owner", "priority"),
        pair("due", "status"),
        pair("company", "created_by"),
    ]
    .spacing(16);
    let mut foot = row![Space::new().width(Length::Fill)]
        .spacing(8)
        .align_y(iced::Alignment::Center);
    if r.id.is_some() && can(s, res.perm, "delete") {
        foot = if r.confirm_delete {
            foot.push(ui::btn(p, ui::K::Des, "Yes, delete", None, false).on_press(Msg::Delete))
        } else {
            foot.push(
                ui::btn(p, ui::K::Out, "Delete", Some("trash"), false).on_press(Msg::AskDelete),
            )
        };
    }
    foot = foot.push(ui::btn(p, ui::K::Out, "Cancel", None, false).on_press(Msg::Close));
    if editable {
        foot = foot.push(
            ui::btn(
                p,
                ui::K::Pri,
                if r.id.is_some() { "Save" } else { "Save task" },
                None,
                false,
            )
            .on_press(Msg::Save),
        );
    }
    column![
        head,
        ui::hline(|p| p.bd),
        scrollable(container(body).padding(20)).style(ui::scroll_style),
        ui::hline(|p| p.bd),
        container(foot).padding(16)
    ]
    .into()
}

fn view_actions<'a>(s: &'a State, r: &'a RecordView, id: &str) -> El<'a> {
    let x = &s.extra;
    let mut c = column![].spacing(8);
    let act = |label: &'a str, path: String, body: Option<Value>| -> El<'a> {
        let b = button(text(label)).style(ui::kind_style(ui::K::Out));
        if x.busy {
            b.into()
        } else {
            b.on_press(Msg::Act(path, body)).into()
        }
    };
    match r.res.as_str() {
        "emails" if can(s, "emails", "edit") => {
            c = c.push(act(
                "Send this email",
                format!("/api/emails/{id}/send"),
                None,
            ))
        }
        "people" => {
            let mut b = row![].spacing(8);
            if can(s, "calls", "create") {
                b = b.push(act("Start AI call", format!("/api/people/{id}/call"), None));
            }
            if can(s, "people", "edit") {
                b = b.push(act(
                    "Mark as replied (stop follow-ups)",
                    format!("/api/people/{id}/replied"),
                    None,
                ));
            }
            c = c.push(b);
        }
        "domains" if can(s, "domains", "edit") => {
            c = c.push(act(
                "Check SPF, DKIM and DMARC now",
                format!("/api/domains/{id}/check"),
                None,
            ))
        }
        "meetings" if can(s, "meetings", "create") => {
            let f = |k: &str| r.fields.get(k).cloned().unwrap_or_default();
            let mins = f("length")
                .split_whitespace()
                .next()
                .and_then(|n| n.parse::<i64>().ok())
                .unwrap_or(30);
            c = c.push(act("Create video meeting with the connected provider", "/api/meetings/create".into(), Some(json!({"topic": f("meeting"), "with": f("with"), "date": f("date"), "time": f("time"), "minutes": mins}))));
        }
        "sequences" => c = c.push(view_sequence(s, id)),
        "contracts" => c = c.push(view_milestones(s)),
        _ => {}
    }
    c.into()
}

fn view_sequence<'a>(s: &'a State, _id: &str) -> El<'a> {
    let x = &s.extra;
    let can_edit = can(s, "sequences", "edit");
    let mut c = column![text("Steps").size(18)].spacing(8);
    if x.steps.is_empty() {
        c = c.push(text("No steps yet.").size(13));
    }
    for (i, st) in x.steps.iter().enumerate() {
        let ti = |ph: &'static str, v: &'a str, f: u8| -> El<'a> {
            let t = text_input(ph, v).padding(6);
            if can_edit {
                t.on_input(move |t| Msg::StepSet(i, f, t)).into()
            } else {
                t.into()
            }
        };
        let mut card = column![
            text(format!("Step {}", i + 1)).size(14),
            ti("Name", &st.name, 0),
            row![
                ti("Wait", &st.wait_value, 1),
                pick_list(
                    vec!["hours".to_string(), "days".to_string(), "weeks".to_string()],
                    if st.wait_unit.is_empty() {
                        None
                    } else {
                        Some(st.wait_unit.clone())
                    },
                    move |v| Msg::StepSet(i, 2, v)
                )
            ]
            .spacing(8),
            ti(
                "Subject (empty on a follow-up keeps the thread)",
                &st.subject,
                3
            ),
            ti(
                "Message. You can use {{first_name}} and {{company}}",
                &st.body,
                4
            ),
        ]
        .spacing(6);
        if can_edit {
            card = card.push(
                row![
                    checkbox(st.business)
                        .label("Count business days only")
                        .on_toggle(move |v| Msg::StepFlag(i, 0, v)),
                    checkbox(st.reply)
                        .label("Reply in the same thread")
                        .on_toggle(move |v| Msg::StepFlag(i, 1, v)),
                    button(text("Remove step"))
                        .style(ui::kind_style(ui::K::Des))
                        .on_press(Msg::StepDel(i)),
                ]
                .spacing(12),
            );
        }
        c = c.push(container(card).padding(10).style(container::bordered_box));
    }
    if can_edit {
        c = c.push(
            row![
                button(text("Add step"))
                    .style(ui::kind_style(ui::K::Out))
                    .on_press(Msg::StepAdd),
                button(text("Save steps")).on_press(Msg::StepsSave)
            ]
            .spacing(8),
        );
        c = c.push(text("Enroll people").size(18));
        c = c.push(
            row![
                text_input("Email addresses, separated by commas", &x.enroll_emails)
                    .padding(6)
                    .on_input(Msg::EnrollEmails),
                button(text("Enroll")).on_press(Msg::Enroll)
            ]
            .spacing(8),
        );
    }
    c = c.push(text(format!("Enrolled people ({})", x.enrolls.len())).size(18));
    for e in &x.enrolls {
        let line = format!(
            "{} - {} - next step {} - {}{}",
            sv(&e["name"]),
            sv(&e["state"]),
            sv(&e["next_step"]),
            sv(&e["next_at"]),
            if sv(&e["error"]).is_empty() {
                String::new()
            } else {
                format!(" - {}", sv(&e["error"]))
            }
        );
        c = c.push(text(line).size(13));
    }
    c.into()
}

fn view_milestones<'a>(s: &'a State) -> El<'a> {
    let x = &s.extra;
    let can_edit = can(s, "contracts", "edit");
    let mut c = column![text("Milestones and payments").size(18)].spacing(8);
    if x.miles.is_empty() {
        c = c.push(text("No milestones yet.").size(13));
    }
    for m in &x.miles {
        let id = sv(&m["id"]);
        let state = sv(&m["state"]);
        let amount = m["amount_cents"].as_i64().unwrap_or(0) as f64 / 100.0;
        let mut r = row![text(format!(
            "{} - {:.2} - {}{}",
            sv(&m["title"]),
            amount,
            state.replace('_', " "),
            if sv(&m["due"]).is_empty() {
                String::new()
            } else {
                format!(" - due {}", sv(&m["due"]))
            }
        ))
        .size(14)
        .width(Length::Fill)]
        .spacing(8);
        if can_edit && state != "paid" {
            r = r.push(
                button(text("Payment page"))
                    .style(ui::kind_style(ui::K::Out))
                    .on_press(Msg::MAct("link".into(), id.clone())),
            );
            r = r.push(
                button(text("Check payment"))
                    .style(ui::kind_style(ui::K::Out))
                    .on_press(Msg::MAct("refresh".into(), id.clone())),
            );
            r = r.push(
                button(text("Delete"))
                    .style(ui::kind_style(ui::K::Des))
                    .on_press(Msg::MAct("delete".into(), id.clone())),
            );
        }
        c = c.push(r);
    }
    if can_edit {
        c = c.push(
            row![
                text_input("Title", &x.m_title)
                    .padding(6)
                    .on_input(Msg::MTitle),
                text_input("Amount", &x.m_amount)
                    .padding(6)
                    .on_input(Msg::MAmount),
                text_input("Due (YYYY-MM-DD)", &x.m_due)
                    .padding(6)
                    .on_input(Msg::MDue),
                button(text("Add milestone")).on_press(Msg::MAdd),
            ]
            .spacing(8),
        );
    }
    c.into()
}

fn view_chat<'a>(s: &'a State) -> El<'a> {
    let x = &s.extra;
    let mut c = column![text("Chat with the assistant").size(16)].spacing(6);
    for m in &x.chat {
        let who = if sv(&m["role"]) == "user" {
            "You"
        } else {
            "Assistant"
        };
        c = c.push(text(format!("{who}: {}", sv(&m["content"]))).size(14));
    }
    let send = button(text(if x.busy { "Waiting..." } else { "Send" }));
    c = c.push(
        row![
            text_input("Write a message", &x.chat_in)
                .padding(6)
                .on_input(Msg::ChatIn)
                .on_submit(Msg::ChatSend),
            if x.busy {
                send
            } else {
                send.on_press(Msg::ChatSend)
            },
            button(text("Clear"))
                .style(ui::kind_style(ui::K::Out))
                .on_press(Msg::ChatClear),
        ]
        .spacing(8),
    );
    c.into()
}

fn view_dialog<'a>(s: &'a State, d: &'a Dialog) -> El<'a> {
    match d {
        Dialog::Export(e) => {
            let p = ui::pal_of(s.dark);
            let res = registry::resource(&e.res).unwrap();
            let mut c = column![
                ui::tb(format!("Export {}", res.label), 18.0).color(p.fg),
                row![
                    ui::t("Format", 14.0).color(p.fg).width(160),
                    ui::pick(
                        vec!["csv".to_string(), "xlsx".to_string()],
                        Some(e.format.clone()),
                        Msg::ExFormat
                    )
                ]
                .spacing(10)
                .align_y(iced::Alignment::Center),
                ui::check(e.all_fields)
                    .label("All fields (not only the visible columns)")
                    .text_size(14)
                    .on_toggle(Msg::ExAll),
                ui::check(e.selected_only)
                    .text_size(14)
                    .label(format!(
                        "Selected rows only ({} selected)",
                        s.tbl.selected.len()
                    ))
                    .on_toggle(Msg::ExSel),
                ui::muted(p, "The current search, filters and sort are used.", 12.0)
            ]
            .spacing(10);
            if let Some(j) = &e.job {
                c = c.push(text(format!(
                    "{} — {} of {}{}",
                    sv(&j["state"]),
                    sv(&j["done"]),
                    sv(&j["total"]),
                    if sv(&j["message"]).is_empty() {
                        String::new()
                    } else {
                        format!(" — {}", sv(&j["message"]))
                    }
                )));
            }
            c.push(
                row![
                    ui::btn(p, ui::K::Out, "Close", None, false).on_press(Msg::DlgClose),
                    ui::btn(p, ui::K::Pri, "Export", None, false).on_press_maybe(
                        (!(e.selected_only && s.tbl.selected.is_empty())).then_some(Msg::ExStart)
                    )
                ]
                .spacing(8),
            )
            .max_width(560)
            .into()
        }
        Dialog::Import(i) => {
            let p = ui::pal_of(s.dark);
            let res = registry::resource(&i.res).unwrap();
            // the five steps of the reference, with the current one marked
            let step = if i.summary.is_some() && i.ran {
                4
            } else if i.running {
                3
            } else if i.summary.is_some() {
                2
            } else if i.upload.is_some() {
                1
            } else {
                0
            };
            let mut steps_row = row![].spacing(6);
            for (n, l) in [
                "1. Choose file",
                "2. Match columns",
                "3. Check",
                "4. Import",
                "5. Summary",
            ]
            .iter()
            .enumerate()
            {
                steps_row = steps_row.push(
                    container(ui::tm(l.to_string(), 12.0).color(if n == step {
                        p.fg
                    } else {
                        p.mfg
                    }))
                    .padding([4, 10])
                    .style(ui::fill(
                        move |p| {
                            if n == step {
                                p.mutc
                            } else {
                                iced::Color::TRANSPARENT
                            }
                        },
                        99.0,
                    )),
                );
            }
            if i.upload.is_none() {
                let info = container(
                    row![
                        container(Space::new())
                            .width(3)
                            .height(Length::Fill)
                            .style(ui::fill(|p| p.pri_ink, 2.0)),
                        ui::muted(
                            p,
                            "Choose a CSV or Excel (.xlsx) file with one row per record and a header row. The first sheet of an Excel file is used. The file can have up to 20,000 rows and 10 MB.",
                            12.0
                        )
                        .width(Length::Fill)
                    ]
                    .spacing(10)
                    .align_y(iced::Alignment::Center),
                )
                .padding([10, 12])
                .width(Length::Fill)
                .style(ui::outline(|p| p.card, |p| p.bd, 7.0));
                return column![
                    row![
                        ui::tb(format!("Import {}", res.label), 16.0).color(p.fg),
                        Space::new().width(Length::Fill),
                        ui::icon_btn(p, "x", 28.0).on_press(Msg::DlgClose)
                    ]
                    .align_y(iced::Alignment::Center),
                    ui::hline(|p| p.bd),
                    container(steps_row).padding([0, 0]),
                    info,
                    column![
                        ui::label("File").color(p.fg),
                        iced::widget::button(
                            container(
                                row![
                                    container(ui::tm("Choose file", 12.0).color(p.fg))
                                        .padding([4, 8])
                                        .style(ui::outline(|p| p.mutc, |p| p.bd, 5.0)),
                                    ui::muted(p, "No file chosen", 12.0)
                                ]
                                .spacing(8)
                                .align_y(iced::Alignment::Center),
                            )
                            .width(Length::Fill)
                        )
                        .padding(0)
                        .width(Length::Fill)
                        .style(ui::kind_style(ui::K::Ghost))
                        .on_press(Msg::Pick),
                        ui::btn(p, ui::K::Out, "Download CSV template", None, true)
                            .on_press(Msg::Template)
                    ]
                    .spacing(8),
                    ui::hline(|p| p.bd),
                    row![
                        Space::new().width(Length::Fill),
                        ui::btn(p, ui::K::Out, "Cancel", None, false).on_press(Msg::DlgClose)
                    ]
                ]
                .spacing(10)
                .width(Length::Fill)
                .into();
            }
            let mut c = column![
                row![
                    ui::tb(format!("Import {}", res.label), 18.0).color(p.fg),
                    Space::new().width(Length::Fill),
                    ui::icon_btn(p, "x", 28.0).on_press(Msg::DlgClose)
                ]
                .align_y(iced::Alignment::Center),
                ui::hline(|p| p.bd),
                steps_row,
                ui::muted(p, "Choose a CSV or Excel (.xlsx) file with one row per record and a header row. The first sheet of an Excel file is used. The file can have up to 20,000 rows and 10 MB.", 13.0),
                row![
                    ui::btn(p, ui::K::Out, "Download template", None, false).on_press(Msg::Template),
                    ui::btn(p, ui::K::Pri, "Choose file", None, false).on_press(Msg::Pick)
                ].spacing(8)
            ].spacing(12);
            if let Some(u) = &i.upload {
                c = c.push(
                    ui::tm(
                        format!("{} — {} rows", sv(&u["filename"]), sv(&u["total_rows"])),
                        14.0,
                    )
                    .color(p.fg),
                );
                let labels: Vec<String> = std::iter::once("(ignore)".to_string())
                    .chain(res.cols.iter().map(|c| c.label.to_string()))
                    .collect();
                for (n, h) in u["headers"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default()
                    .iter()
                    .enumerate()
                {
                    let cur = i
                        .mapping
                        .get(n)
                        .cloned()
                        .flatten()
                        .and_then(|k| res.col(&k).map(|c| c.label.to_string()))
                        .unwrap_or_else(|| "(ignore)".into());
                    let sample = u["sample"]
                        .as_array()
                        .and_then(|a| a.first())
                        .and_then(|r| r.get(n))
                        .map(sv)
                        .unwrap_or_default();
                    c = c.push(
                        row![
                            ui::t(sv(h), 14.0).color(p.fg).width(200),
                            ui::pick(labels.clone(), Some(cur), move |l| Msg::Map(n, l)),
                            ui::muted(p, sample, 12.0)
                        ]
                        .spacing(10),
                    );
                }
                c = c.push(
                    row![
                        ui::t("If the record already exists", 14.0)
                            .color(p.fg)
                            .width(200),
                        ui::pick(
                            vec!["skip".to_string(), "update".to_string()],
                            Some(i.on_dup.clone()),
                            Msg::OnDup
                        )
                    ]
                    .spacing(10),
                );
                if !i.preview.is_empty() {
                    let pp = ui::pal_of(s.dark);
                    c = c.push(ui::tb("Preview with corrected values", 16.0).color(pp.fg));
                    c = c.push(ui::muted(
                        pp,
                        "Capital letters, spaces and web addresses are fixed automatically. Each value is in its own box. Change any box before you import.",
                        12.0,
                    ));
                    for (ri, r) in i.preview.iter().enumerate().take(6) {
                        let mut block =
                            column![ui::muted(pp, format!("File row {}", r.row), 12.0)].spacing(6);
                        for (ci, cell) in r.cells.iter().enumerate() {
                            let mut boxes = row![].spacing(6).align_y(iced::Alignment::Center);
                            for (pi, part) in cell.parts.iter().enumerate() {
                                let w = (ui::text_w(part, 12.0) + 30.0).clamp(64.0, 240.0);
                                boxes = boxes.push(
                                    container(
                                        ui::input("", part)
                                            .size(12)
                                            .padding([4.0, 8.0])
                                            .on_input(move |v| Msg::PvEdit(ri, ci, pi, v)),
                                    )
                                    .width(w),
                                );
                            }
                            if cell.parts.is_empty() {
                                boxes = boxes.push(ui::muted(pp, "(empty)", 12.0));
                            }
                            let changed = cell.original.trim() != cell.parts.join("; ");
                            let mut line = column![boxes].spacing(2);
                            if changed && cell.parts == cell.formatted {
                                line = line.push(ui::muted(
                                    pp,
                                    format!("Was: {}", cell.original.trim()),
                                    11.0,
                                ));
                            }
                            block = block.push(
                                row![
                                    container(ui::muted(pp, cell.label.clone(), 12.0)).width(110),
                                    line
                                ]
                                .spacing(8),
                            );
                        }
                        c = c.push(
                            container(block)
                                .padding(10)
                                .width(Length::Fill)
                                .style(ui::outline(|p| p.card, |p| p.bd, 8.0)),
                        );
                    }
                    c = c.push(ui::muted(pp, format!("Showing the first {} of {} rows. Every other row gets the same automatic formatting.", i.preview.len().min(6), sv(&u["total_rows"])), 12.0));
                }
                let label = if i.summary.is_none() {
                    "Check file"
                } else {
                    "Import now"
                };
                if !i.ran {
                    c = c.push(
                        ui::btn(p, ui::K::Pri, label, None, false)
                            .on_press_maybe((!i.running).then_some(Msg::ImCheck)),
                    );
                }
            }
            if i.running {
                c = c.push(ui::muted(p, "Working… please wait.", 14.0));
            }
            if let Some(sm) = &i.summary {
                c = c.push(
                    ui::tm(
                        format!(
                            "Total {} · New {} · Updated {} · Skipped {} · Failed {}",
                            sv(&sm["total"]),
                            sv(&sm["created"]),
                            sv(&sm["updated"]),
                            sv(&sm["skipped"]),
                            sv(&sm["failed"])
                        ),
                        14.0,
                    )
                    .color(p.fg),
                );
                if let Some(m) = sm["message"].as_str().filter(|m| !m.is_empty()) {
                    c = c.push(ui::muted(p, m.to_string(), 13.0));
                }
                for it in sm["issues"]
                    .as_array()
                    .map(|a| a.iter().take(10).collect::<Vec<_>>())
                    .unwrap_or_default()
                {
                    c = c.push(ui::muted(
                        p,
                        format!(
                            "Row {}: {} — {}",
                            sv(&it["row"]),
                            sv(&it["result"]),
                            sv(&it["reason"])
                        ),
                        12.0,
                    ));
                }
                if i.failed_job.is_some()
                    && sm["failed"].as_u64().unwrap_or(0) + sm["skipped"].as_u64().unwrap_or(0) > 0
                    && sm.get("state").is_some()
                {
                    c = c.push(
                        ui::btn(p, ui::K::Out, "Download failed rows", None, false)
                            .on_press(Msg::ImFailed),
                    );
                }
            }
            c.push(ui::btn(p, ui::K::Out, "Close", None, false).on_press(Msg::DlgClose))
                .max_width(760)
                .into()
        }
        Dialog::Prompt(edit) => {
            let p = ui::pal_of(s.dark);
            let body: El = if *edit {
                match s.set.editors.get("prompt") {
                    Some(c) => iced::widget::text_editor(c)
                        .on_action(|a| Msg::Editor("prompt".into(), a))
                        .height(Length::Fixed(360.0))
                        .padding([9, 12])
                        .style(ui::editor_style)
                        .into(),
                    None => Space::new().into(),
                }
            } else {
                scrollable(
                    container(ui::t(s.set.prompt_text.clone(), 13.0).color(p.fg))
                        .padding(12)
                        .width(Length::Fill),
                )
                .height(Length::Fixed(360.0))
                .into()
            };
            let mut btns = row![].spacing(8);
            if *edit {
                if can(s, "assistant", "manage") {
                    btns = btns
                        .push(
                            ui::btn(p, ui::K::Pri, "Save prompt", None, false)
                                .on_press(Msg::PromptSave),
                        )
                        .push(
                            ui::btn(p, ui::K::Out, "Reset to default", None, false)
                                .on_press(Msg::PromptReset),
                        );
                }
                btns = btns.push(
                    ui::btn(p, ui::K::Out, "Cancel", None, false).on_press(Msg::OpenPrompt(None)),
                );
            } else {
                if can(s, "assistant", "manage") {
                    btns = btns.push(
                        ui::btn(p, ui::K::Pri, "Edit prompt", None, false)
                            .on_press(Msg::OpenPrompt(Some(true))),
                    );
                }
                btns = btns.push(
                    ui::btn(p, ui::K::Out, "Close", None, false).on_press(Msg::OpenPrompt(None)),
                );
            }
            column![
                ui::tb(if *edit { "Edit system prompt" } else { "System prompt in use" }, 18.0).color(p.fg),
                ui::muted(p, "The instructions the AI Assistant follows. They are stored apart from your messages.", 12.0),
                body,
                btns
            ]
            .spacing(12)
            .width(Length::Fixed(680.0))
            .into()
        }
        Dialog::Integ(d) => {
            let pl = ui::pal_of(s.dark);
            let row_v = s
                .set
                .integ
                .iter()
                .find(|r| sv(&r["key"]) == d.key)
                .cloned()
                .unwrap_or(Value::Null);
            let mut c =
                column![ui::tb(format!("{} — {}", sv(&row_v["label"]), d.mode), 18.0).color(pl.fg)]
                    .spacing(12);
            if d.mode == "Configure" {
                for k in row_v["configKeys"].as_array().cloned().unwrap_or_default() {
                    let k = sv(&k);
                    let kk = k.clone();
                    c = c.push(
                        row![
                            ui::t(k.clone(), 14.0).color(pl.fg).width(220),
                            ui::input("", d.config.get(&k).map(|x| x.as_str()).unwrap_or(""))
                                .on_input(move |v| Msg::IntCfg(kk.clone(), v))
                        ]
                        .spacing(10),
                    );
                }
                c = c.push(ui::btn(pl, ui::K::Pri, "Save", None, false).on_press(Msg::IntSaveCfg));
            } else {
                let provs = row_v["providers"].as_array().cloned().unwrap_or_default();
                c = c.push(ui::pick(
                    provs.iter().map(|p| sv(&p["id"])).collect::<Vec<_>>(),
                    Some(d.provider.clone()),
                    Msg::IntProvider,
                ));
                if let Some(p) = provs.iter().find(|p| sv(&p["id"]) == d.provider) {
                    c = c.push(ui::muted(pl, sv(&p["needs"]), 12.0));
                    if p["auth"] == "oauth" {
                        c = c.push(ui::muted(pl, if p["ready"] == true { "You will be sent to the provider to allow access.".to_string() } else { "OAuth is not set up on this server yet. The server owner must add the client ID and secret.".to_string() }, 12.0));
                    }
                    for f in p["fields"].as_array().cloned().unwrap_or_default() {
                        let k = sv(&f["key"]);
                        let kk = k.clone();
                        let ti = ui::input("", d.creds.get(&k).map(|x| x.as_str()).unwrap_or(""))
                            .on_input(move |v| Msg::IntCred(kk.clone(), v));
                        let field: El = if f["secret"] == true {
                            ui::secret_row(
                                ui::pal_of(s.dark),
                                ti,
                                s.revealed.contains(&format!("int:{k}")),
                                Msg::Reveal(format!("int:{k}")),
                            )
                        } else {
                            ti.into()
                        };
                        c = c.push(
                            row![ui::t(sv(&f["label"]), 14.0).color(pl.fg).width(200), field]
                                .spacing(10)
                                .align_y(iced::Alignment::Center),
                        );
                    }
                }
                c = c.push(ui::btn(pl, ui::K::Pri, &d.mode, None, false).on_press(Msg::IntConnect));
            }
            c.push(ui::btn(pl, ui::K::Out, "Close", None, false).on_press(Msg::DlgClose))
                .max_width(640)
                .into()
        }
        Dialog::AddContacts(d) => {
            let p = ui::pal_of(s.dark);
            let names: Vec<String> = d.seqs.iter().map(|(_, n)| n.clone()).collect();
            let cur = d
                .seq
                .as_ref()
                .and_then(|id| d.seqs.iter().find(|(i, _)| i == id).map(|(_, n)| n.clone()));
            let q = d.q.to_lowercase();
            let mut list = column![].spacing(0);
            for (id, name, company, email) in d.people.iter().filter(|(_, n, c, e)| {
                q.is_empty() || format!("{n} {c} {e}").to_lowercase().contains(&q)
            }) {
                let id2 = id.clone();
                let sub = format!(
                    "{} - {}",
                    company,
                    if email.is_empty() { "no email" } else { email }
                );
                list = list.push(
                    row![
                        container(
                            ui::check(d.sel.contains(id))
                                .on_toggle(move |on| Msg::AcToggle(id2.clone(), on))
                        )
                        .width(48),
                        ui::t(name.clone(), 14.0)
                            .color(p.fg)
                            .width(Length::FillPortion(1)),
                        ui::muted(p, sub, 14.0).width(Length::FillPortion(2)),
                    ]
                    .spacing(8)
                    .align_y(iced::Alignment::Center),
                );
                list = list.push(Space::new().height(14));
            }
            column![
                row![
                    ui::tb("Add contacts to a sequence", 16.0).color(p.fg).width(Length::Fill),
                    ui::icon_btn(p, "x", 32.0).on_press(Msg::DlgClose)
                ]
                .align_y(iced::Alignment::Center),
                ui::label("Sequence").color(p.fg),
                ui::pick(names, cur, Msg::AcSeq)
                    .placeholder("Choose a sequence")
                    .width(Length::Fill),
                ui::label("Find a contact").color(p.fg),
                ui::input("Name, company or email", &d.q).on_input(Msg::AcQuery),
                ui::muted(
                    p,
                    format!(
                        "{} selected. Contacts already active in the sequence, contacts without an email, and unsubscribed contacts are skipped.",
                        d.sel.len()
                    ),
                    12.0
                ),
                scrollable(list).height(260).style(ui::scroll_style),
                row![
                    Space::new().width(Length::Fill),
                    ui::btn(p, ui::K::Out, "Close", None, false).on_press(Msg::DlgClose),
                    ui::btn(p, ui::K::Pri, "Add to sequence", None, false).on_press(Msg::AcSubmit),
                ]
                .spacing(8),
            ]
            .spacing(10)
            .max_width(640)
            .into()
        }
        Dialog::AddToList(d) => {
            let p = ui::pal_of(s.dark);
            let mut choices = column![].spacing(10);
            for (id, name) in &d.lists {
                let id_for_toggle = id.clone();
                choices = choices.push(
                    ui::check(d.selected.contains(id))
                        .label(name.clone())
                        .on_toggle(move |on| Msg::ListToggle(id_for_toggle.clone(), on)),
                );
            }
            if d.lists.is_empty() {
                choices = choices.push(ui::muted(
                    p,
                    "No compatible lists found. Create a list first.",
                    13.0,
                ));
            }
            column![
                row![
                    ui::tb("Add selected records to lists", 16.0)
                        .color(p.fg)
                        .width(Length::Fill),
                    ui::icon_btn(p, "x", 32.0).on_press(Msg::DlgClose)
                ]
                .align_y(iced::Alignment::Center),
                ui::muted(
                    p,
                    format!(
                        "{} {} selected. Choose one or more compatible lists.",
                        d.record_ids.len(),
                        if d.resource == "people" {
                            "people"
                        } else {
                            "companies"
                        }
                    ),
                    12.0
                ),
                scrollable(choices).height(240).style(ui::scroll_style),
                row![
                    Space::new().width(Length::Fill),
                    ui::btn(p, ui::K::Out, "Cancel", None, false).on_press(Msg::DlgClose),
                    ui::btn(p, ui::K::Pri, "Add to lists", None, false)
                        .on_press_maybe((!d.selected.is_empty()).then_some(Msg::ListSubmit)),
                ]
                .spacing(8),
            ]
            .spacing(12)
            .max_width(560)
            .into()
        }
        Dialog::None => Space::new().into(),
    }
}

fn view_settings(s: &State) -> El<'_> {
    let p = ui::pal_of(s.dark);
    let mut tabs = column![].spacing(2);
    // on a phone the tab list is one row above the form instead of a column beside it
    let mut tabs_h = row![].spacing(4);
    for (k, l) in SETTINGS_TABS {
        let allowed = match *k {
            "ai" | "usage" => can(s, "assistant", "view"),
            "profile" | "notif" | "grid" => true,
            _ => can(s, "settings", "view"),
        };
        if allowed {
            tabs = tabs.push(
                button(container(ui::tm(l.to_string(), 12.0)).center_y(Length::Fill))
                    .width(Length::Fill)
                    .height(32)
                    .padding([0, 10])
                    .style(ui::tab_style(s.set.tab == *k))
                    .on_press(Msg::Tab(k.to_string())),
            );
            tabs_h = tabs_h.push(
                button(container(ui::tm(l.to_string(), 12.0)).center_y(Length::Fill))
                    .height(32)
                    .padding([0, 10])
                    .style(ui::tab_style(s.set.tab == *k))
                    .on_press(Msg::Tab(k.to_string())),
            );
        }
    }
    let body: El = if let Some(b) = pages::settings_tab(s) {
        b
    } else {
        match s.set.tab.as_str() {
            "company" | "profile" | "grid" | "support" => form_fields(
                s,
                SETTING_FIELDS
                    .iter()
                    .find(|(k, _)| *k == s.set.tab)
                    .map(|(_, f)| *f)
                    .unwrap_or(&[]),
                s.set.tab == "profile",
            ),
            "notif" => {
                let mut c = column![].spacing(8);
                for (k, l) in NOTIF_FIELDS {
                    let kk = k.to_string();
                    c = c.push(
                        checkbox(s.set.values.get(*k).map(|v| v == "true").unwrap_or(false))
                            .label(*l)
                            .on_toggle(move |v| Msg::SetBool(kk.clone(), v)),
                    );
                }
                c.push(button(text("Save")).on_press(Msg::SetSave)).into()
            }
            "ai" => {
                let mut c = column![
                    text("System prompt").size(16),
                    text(if s.set.prompt["isDefault"] == true {
                        "This is the default prompt."
                    } else {
                        "This is a custom prompt."
                    })
                    .size(12),
                    text_input("System prompt", &s.set.prompt_text)
                        .on_input(Msg::PromptEdit)
                        .padding(8)
                ]
                .spacing(8);
                c = c.push(view_chat(s));
                if can(s, "assistant", "manage") {
                    c = c.push(
                        row![
                            button(text("Save prompt")).on_press(Msg::PromptSave),
                            button(text("Reset to default"))
                                .style(ui::kind_style(ui::K::Out))
                                .on_press(Msg::PromptReset)
                        ]
                        .spacing(8),
                    );
                }
                c.push(form_fields(
                    s,
                    SETTING_FIELDS
                        .iter()
                        .find(|(k, _)| *k == "ai")
                        .map(|(_, f)| *f)
                        .unwrap_or(&[]),
                    false,
                ))
                .into()
            }
            "usage" => {
                let mut c = column![text(format!(
                    "Last 30 days: {} input tokens, {} output tokens",
                    sv(&s.set.usage["last30"]["input"]),
                    sv(&s.set.usage["last30"]["output"])
                ))]
                .spacing(4);
                for r in s.set.usage["rows"].as_array().cloned().unwrap_or_default() {
                    c = c.push(
                        text(format!(
                            "{} · {} · {} in · {} out",
                            sv(&r["at"]),
                            sv(&r["model"]),
                            sv(&r["input"]),
                            sv(&r["output"])
                        ))
                        .size(12),
                    );
                }
                c.into()
            }
            "users" => {
                let mut c = column![].spacing(6);
                for u in &s.set.users {
                    let id = sv(&u["id"]);
                    let active = u["active"] == true;
                    let mut r = row![
                        text(sv(&u["name"])).width(180),
                        text(sv(&u["email"])).width(240),
                        text(sv(&u["role"])).width(100)
                    ]
                    .spacing(8);
                    if can(s, "settings", "manage") {
                        r = r.push(
                            button(text(if active { "Switch off" } else { "Switch on" }))
                                .style(ui::kind_style(ui::K::Out))
                                .on_press(Msg::UserActive(id, !active)),
                        );
                    }
                    c = c.push(r);
                }
                if can(s, "settings", "manage") {
                    let roles: Vec<String> = s.set.roles["roles"]
                        .as_array()
                        .map(|a| a.iter().map(|r| sv(&r["name"])).collect())
                        .unwrap_or_default();
                    c = c.push(text("Invite a user").size(16)).push(
                        row![
                            text_input("Name", &s.set.inv_name)
                                .on_input(Msg::InvName)
                                .padding(6),
                            text_input("Email", &s.set.inv_email)
                                .on_input(Msg::InvEmail)
                                .padding(6),
                            pick_list(roles, s.set.inv_role.clone(), Msg::InvRole)
                                .placeholder("Role"),
                            button(text("Invite")).on_press(Msg::Invite)
                        ]
                        .spacing(8),
                    );
                    if !s.set.inv_code.is_empty() {
                        c = c.push(text(format!(
                            "Invite code (shown once, works 7 days): {}",
                            s.set.inv_code
                        )));
                    }
                }
                c.into()
            }
            "roles" | "perms" => {
                let mut c = column![].spacing(10);
                for r in s.set.roles["roles"].as_array().cloned().unwrap_or_default() {
                    let rid = sv(&r["id"]);
                    let builtin = r["builtin"] == true;
                    c = c.push(
                        text(format!(
                            "{}{} — {} users",
                            sv(&r["name"]),
                            if builtin { " (built in)" } else { "" },
                            sv(&r["users"])
                        ))
                        .size(16),
                    );
                    if s.set.tab == "perms" {
                        c = c.push(row![
                            text("").width(160),
                            row(shared::perms::PERM_ACT
                                .iter()
                                .map(|(_, l)| text(*l).width(70).size(12).into()))
                            .spacing(4)
                        ]);
                        for (res, label) in shared::perms::PERM_RES {
                            let mut rr = row![text(*label).width(160).size(13)].spacing(4);
                            for (act, _) in shared::perms::PERM_ACT {
                                let on = r["perms"][*res]
                                    .as_array()
                                    .map(|a| a.iter().any(|x| x.as_str() == Some(act)))
                                    .unwrap_or(false);
                                let (rid2, res2, act2) =
                                    (rid.clone(), res.to_string(), act.to_string());
                                let cb = checkbox(on);
                                rr = rr.push(
                                    container(if builtin || !can(s, "settings", "manage") {
                                        cb
                                    } else {
                                        cb.on_toggle(move |v| {
                                            Msg::PermToggle(
                                                rid2.clone(),
                                                res2.clone(),
                                                act2.clone(),
                                                v,
                                            )
                                        })
                                    })
                                    .width(70),
                                );
                            }
                            c = c.push(rr);
                        }
                        if !builtin && can(s, "settings", "manage") {
                            c = c.push(
                                row![
                                    button(text("Save permissions"))
                                        .on_press(Msg::RoleSave(rid.clone())),
                                    button(text("Delete role"))
                                        .style(ui::kind_style(ui::K::Des))
                                        .on_press(Msg::RoleDel(rid))
                                ]
                                .spacing(8),
                            );
                        }
                    }
                }
                if s.set.tab == "roles" && can(s, "settings", "manage") {
                    c = c.push(
                        row![
                            text_input("New role name", &s.set.new_role)
                                .on_input(Msg::NewRole)
                                .padding(6),
                            button(text("Add role")).on_press(Msg::RoleAdd)
                        ]
                        .spacing(8),
                    );
                }
                c.into()
            }
            "integrations" => view_integrations(s),
            _ => Space::new().into(),
        }
    };
    let mut c = column![body].spacing(14);
    if false {
        c = c.push(ui::tb("Change password", 16.0).color(p.fg)).push(
            column![
                ui::secret_row(
                    p,
                    ui::input("Current password", &s.set.pw_cur).on_input(Msg::PwCur),
                    s.revealed.contains("pw_cur"),
                    Msg::Reveal("pw_cur".into())
                ),
                ui::secret_row(
                    p,
                    ui::input("New password", &s.set.pw_new)
                        .on_input(Msg::PwNew)
                        .on_submit(Msg::PwSave),
                    s.revealed.contains("pw_new"),
                    Msg::Reveal("pw_new".into())
                ),
                ui::btn(p, ui::K::Out, "Change", None, false).on_press(Msg::PwSave)
            ]
            .spacing(8),
        );
    }
    let title = SETTINGS_TABS
        .iter()
        .find(|(k, _)| *k == s.set.tab)
        .map(|(_, l)| *l)
        .unwrap_or("");
    let inner: El = if pages::own_cards(&s.set.tab) {
        container(c).width(Length::Fill).into()
    } else {
        container(column![ui::tb(title, 16.0).color(p.fg), ui::hline(|p| p.bd), c].spacing(14))
            .padding(if phone() { 14 } else { 20 })
            .width(Length::Fill)
            .style(ui::card_s)
            .into()
    };
    if phone() {
        column![
            scrollable(tabs_h).direction(scrollable::Direction::Horizontal(
                scrollable::Scrollbar::new().width(0).scroller_width(0)
            )),
            inner
        ]
        .spacing(12)
        .into()
    } else {
        row![container(tabs).width(200), inner].spacing(12).into()
    }
}

fn form_fields<'a>(
    s: &'a State,
    fields: &'static [(&'static str, &'static str)],
    _own: bool,
) -> El<'a> {
    let p = ui::pal_of(s.dark);
    let editable = can(s, "settings", "manage") || matches!(s.set.tab.as_str(), "profile" | "grid");
    let mut c = column![].spacing(16).width(Length::Fill);
    for pair in fields.chunks(if phone() { 1 } else { 2 }) {
        let mut r = row![].spacing(16).width(Length::Fill);
        for (k, l) in pair {
            let kk = k.to_string();
            let t = ui::input(l, s.set.values.get(*k).map(|x| x.as_str()).unwrap_or(""));
            r = r.push(
                column![
                    ui::label(*l).color(p.fg),
                    if editable {
                        t.on_input(move |v| Msg::SetField(kk.clone(), v))
                    } else {
                        t
                    }
                ]
                .spacing(8)
                .width(Length::Fill),
            );
        }
        if pair.len() == 1 {
            r = r.push(Space::new().width(Length::Fill));
        }
        c = c.push(r);
    }
    c.push(
        row![
            ui::btn(p, ui::K::Pri, "Save", None, false).on_press(Msg::SetSave),
            ui::btn(p, ui::K::Out, "Discard", None, false).on_press(Msg::Tab(s.set.tab.clone())),
        ]
        .spacing(8),
    )
    .into()
}

fn view_integrations(s: &State) -> El<'_> {
    let p = ui::pal_of(s.dark);
    let me = s.me.as_ref();
    let server = container(column![
        column![ui::tb("Server connection", 16.0).color(p.fg), ui::muted(p, "Providers are connected through the ReachAI server. It stores keys and sign-in tokens encrypted and refreshes them. The browser never sees them.", 12.0)].spacing(2),
        if phone() { Element::from(column![
            column![ui::label("Server address").color(p.fg), container(ui::t(platform::origin(), 14.0).color(p.mfg)).padding([9, 12]).width(Length::Fill).style(ui::fill(|p| ui::mix(p.bg, p.card, 0.4), 8.0))].spacing(8),
            column![ui::label("Signed in as").color(p.fg), container(ui::t(format!("{} ({})", me.map(|m| m.email.clone()).unwrap_or_default(), me.map(|m| m.role.clone()).unwrap_or_default()), 14.0).color(p.mfg)).padding([9, 12]).width(Length::Fill).style(ui::fill(|p| ui::mix(p.bg, p.card, 0.4), 8.0))].spacing(8),
            row![ui::label("Status").color(p.fg), ui::badge("Connected".into(), ui::BK::Ok)].spacing(8).align_y(iced::Alignment::Center),
        ].spacing(12)) } else { Element::from(row![
            column![ui::label("Server address").color(p.fg), container(ui::t(platform::origin(), 14.0).color(p.mfg)).padding([9, 12]).width(Length::Fill).style(ui::fill(|p| ui::mix(p.bg, p.card, 0.4), 8.0))].spacing(8).width(Length::FillPortion(2)),
            column![ui::label("Signed in as").color(p.fg), container(ui::t(format!("{} ({})", me.map(|m| m.email.clone()).unwrap_or_default(), me.map(|m| m.role.clone()).unwrap_or_default()), 14.0).color(p.mfg)).padding([9, 12]).width(Length::Fill).style(ui::fill(|p| ui::mix(p.bg, p.card, 0.4), 8.0))].spacing(8).width(Length::FillPortion(2)),
            column![ui::label("Status").color(p.fg), ui::badge("Connected".into(), ui::BK::Ok)].spacing(8),
        ].spacing(16)) },
    ].spacing(14)).padding(20).width(Length::Fill).style(ui::card_s);
    column![server, integrations_table(s)].spacing(16).into()
}

fn integrations_table(s: &State) -> El<'_> {
    let p = ui::pal_of(s.dark);
    let hd = |l: &'static str, w: Length| -> El<'static> {
        container(ui::tm(l, 14.0).color(p.mfg))
            .width(w)
            .padding([0, 12])
            .into()
    };
    let head = container(
        row![
            hd("Integration", 160.into()),
            hd("Status", 130.into()),
            hd("Provider", 120.into()),
            hd("Details", Length::Fill),
            hd(
                "Action",
                if s.set.integ.iter().any(|r| sv(&r["status"]) == "Connected") {
                    330.0
                } else {
                    130.0
                }
                .into()
            )
        ]
        .align_y(iced::Alignment::Center),
    )
    .height(36)
    .center_y(36)
    .style(ui::fill(|p| ui::mix(p.card, p.mutc, 0.5), 0.0));
    let mut c = column![head, ui::hline(|p| p.bd)];
    let any_on = s.set.integ.iter().any(|r| sv(&r["status"]) == "Connected");
    let aw: f32 = if any_on { 330.0 } else { 130.0 };
    let manage = can(s, "settings", "manage");
    for r in &s.set.integ {
        let key = sv(&r["key"]);
        let status = sv(&r["status"]);
        let connected = status == "Connected";
        let details = if connected {
            sv(&r["details"])
        } else {
            sv(&r["message"])
        };
        let mut act = row![].spacing(6).align_y(iced::Alignment::Center);
        if manage {
            if connected {
                act = act
                    .push(
                        ui::btn(p, ui::K::Out, "Test", None, true)
                            .on_press(Msg::IntTest(key.clone())),
                    )
                    .push(
                        ui::btn(p, ui::K::Out, "Reconnect", None, true)
                            .on_press(Msg::IntOpen(key.clone(), "Reconnect".into())),
                    )
                    .push(
                        ui::btn(p, ui::K::Out, "Configure", None, true)
                            .on_press(Msg::IntOpen(key.clone(), "Configure".into())),
                    )
                    .push(
                        ui::btn(p, ui::K::Des, "Disconnect", None, true)
                            .on_press(Msg::IntDisc(key.clone())),
                    );
            } else {
                act = act.push(
                    ui::btn(p, ui::K::Out, "Connect", None, true)
                        .on_press(Msg::IntOpen(key.clone(), "Connect".into())),
                );
            }
        }
        let kind = if connected { ui::BK::Ok } else { ui::BK::Mut };
        c = c.push(column![
            container(
                row![
                    container(ui::tm(sv(&r["label"]), 14.0).color(p.fg))
                        .width(160)
                        .padding([0, 12]),
                    container(ui::badge(status, kind))
                        .width(130)
                        .padding([0, 12]),
                    container(
                        ui::t(
                            if r["providerLabel"].is_null() {
                                "Not connected".to_string()
                            } else {
                                sv(&r["providerLabel"])
                            },
                            14.0,
                        )
                        .color(p.fg),
                    )
                    .width(120)
                    .padding([0, 12]),
                    container(ui::t(details, 13.0).color(p.mfg))
                        .width(Length::Fill)
                        .padding([0, 12]),
                    container(act).width(aw).padding([0, 12]),
                ]
                .align_y(iced::Alignment::Center)
            )
            .height(65)
            .center_y(65),
            ui::hline(|p| p.bd)
        ]);
    }
    container(column![
        container(column![ui::tb("Integrations", 16.0).color(p.fg), ui::muted(p, "Status is read from the providers that are connected. Nothing here is simulated.", 12.0)].spacing(2)).padding(20),
        if WIDTH.with(|w| w.get()) < 1360.0 { pages::scroll_x(c.into(), if any_on { 1060.0 } else { 820.0 }) } else { c.into() }
    ])
    .width(Length::Fill)
    .style(ui::card_s)
    .into()
}

/// The People table's columns (key, heading), in the default order.
pub const PEOPLE_COLS: &[(&str, &str)] = &[
    ("name", "Name"),
    ("company", "Company"),
    ("industry", "Industry"),
    ("job_title", "Job Title"),
    ("phone_number", "Phone Number"),
    ("email", "Email"),
    ("links", "Links"),
    ("website", "Website"),
    ("location", "Location"),
    ("status", "Status"),
];
/// Columns the Data Grid settings can show, hide and reorder: (key, heading).
pub fn grid_cols(res: &str) -> Vec<(String, String)> {
    if res == "people" {
        return PEOPLE_COLS
            .iter()
            .map(|(k, l)| (k.to_string(), l.to_string()))
            .collect();
    }
    registry::resource(res)
        .map(|r| {
            r.table_cols()
                .map(|c| (c.key.to_string(), c.label.to_string()))
                .collect()
        })
        .unwrap_or_default()
}
/// Columns of a table in the saved order: (key, shown). The first column always stays first and shown.
pub fn grid_order(vals: &BTreeMap<String, String>, res: &str) -> Vec<(String, bool)> {
    let all = grid_cols(res);
    let keys: Vec<&str> = all.iter().map(|(k, _)| k.as_str()).collect();
    let spec = vals
        .get(&format!("cols_{res}"))
        .cloned()
        .unwrap_or_default();
    let mut out: Vec<(String, bool)> = vec![];
    if let Some(f) = keys.first() {
        out.push((f.to_string(), true));
    }
    for part in spec.split(',').filter(|p| !p.is_empty()) {
        let (shown, k) = match part.strip_prefix('-') {
            Some(k) => (false, k),
            None => (true, part),
        };
        if keys.iter().skip(1).any(|x| *x == k) && !out.iter().any(|(o, _)| o == k) {
            out.push((k.to_string(), shown));
        }
    }
    for k in keys.iter().skip(1) {
        if !out.iter().any(|(o, _)| o == k) {
            out.push((k.to_string(), true));
        }
    }
    out
}
pub fn grid_spec(v: &[(String, bool)]) -> String {
    v.iter()
        .skip(1)
        .map(|(k, on)| if *on { k.clone() } else { format!("-{k}") })
        .collect::<Vec<_>>()
        .join(",")
}
/// Row height of the data tables from Settings, Data Grid (density, or an own number of pixels).
fn grid_row_h(s: &State) -> f32 {
    let own = sv(&s.set.grid["rowHeight"])
        .trim()
        .trim_end_matches("px")
        .trim()
        .parse::<f32>()
        .ok()
        .filter(|h| (40.0..=96.0).contains(h));
    own.unwrap_or(match sv(&s.set.grid["density"]).as_str() {
        "Compact" => 48.0,
        "Spacious" => 80.0,
        _ => ROW_H,
    })
}
fn apply_cols_spec(cols: Vec<shared::Column>, spec: &str) -> Vec<shared::Column> {
    if cols.is_empty() || spec.is_empty() {
        return cols;
    }
    let mut out = vec![cols[0]];
    for part in spec.split(',') {
        if part.starts_with('-') {
            continue;
        }
        if let Some(c) = cols.iter().skip(1).find(|c| c.key == part) {
            out.push(*c);
        }
    }
    for c in cols.iter().skip(1) {
        if !spec.split(',').any(|p| p.trim_start_matches('-') == c.key) {
            out.push(*c);
        }
    }
    out
}

fn app_theme(s: &State) -> Theme {
    theme::theme(s.dark)
}

impl From<ui::MenuEv> for Msg {
    fn from(e: ui::MenuEv) -> Msg {
        Msg::Menu(0, e.0, false)
    }
}

impl From<ui::PickEv> for Msg {
    fn from(e: ui::PickEv) -> Msg {
        match e {
            ui::PickEv::Toggle(id, open, multi) => Msg::Menu(id, open, multi),
            ui::PickEv::Search(id, value) => Msg::DropdownSearch(id, value),
        }
    }
}
