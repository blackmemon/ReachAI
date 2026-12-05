//! One layout per page. Every page here is built from its own note in docs/design-map.md.
//! Shared parts (cards, buttons, badges, tables) come from ui.rs and app.rs.

use super::*;
use iced::widget::{column, container, row, scrollable, Space};
use iced::Alignment::Center;

pub fn has_detail(page: &str) -> bool {
    matches!(
        page,
        "emails" | "sequences" | "contracts" | "conversations" | "lists" | "templates"
    )
}

fn hdr_bg2() -> impl Fn(&Theme) -> container::Style {
    ui::fill(|p| ui::mix(p.card, p.mutc, 0.5), 0.0)
}

fn fv(r: &Row, k: &str) -> String {
    r.data.get(k).map(sv).unwrap_or_default()
}

fn rows_of_tbl(s: &State) -> &[Row] {
    s.tbl
        .data
        .as_ref()
        .map(|d| d.rows.as_slice())
        .unwrap_or(&[])
}

fn kc(s: &State, res: &str, col: &str, val: &str) -> i64 {
    s.kpi
        .get(&format!("{res}:{col}:{val}"))
        .copied()
        .unwrap_or(0)
}

fn total(s: &State) -> i64 {
    s.tbl.data.as_ref().map(|d| d.total).unwrap_or(0)
}

fn card<'a>(c: impl Into<El<'a>>) -> El<'a> {
    container(c).width(Length::Fill).style(ui::card_s).into()
}

fn head<'a>(p: ui::P, title: &str, sub: &str, right: Vec<El<'a>>) -> El<'a> {
    let mut r = row![column![
        ui::tb(title.to_string(), 16.0).color(p.fg),
        ui::muted(p, sub.to_string(), 12.0)
    ]
    .spacing(2)
    .width(Length::Fill)]
    .spacing(8)
    .align_y(Center);
    for e in right {
        r = r.push(e);
    }
    container(r).padding([16, 20]).into()
}

fn count_of(s: &State, key: &str) -> String {
    s.dash["counts"][key]
        .as_i64()
        .map(|n| n.to_string())
        .unwrap_or_else(|| "-".into())
}

fn kpis<'a>(p: ui::P, items: Vec<(&str, String, &str)>) -> El<'a> {
    let per = if phone() {
        1
    } else if narrow() {
        2
    } else {
        4
    };
    let mut col = column![].spacing(16);
    let mut it = items.into_iter().enumerate().peekable();
    while it.peek().is_some() {
        let mut r = row![].spacing(16);
        let mut n = 0;
        while n < per {
            match it.next() {
                Some((i, (l, v, ic))) => r = r.push(stat_card(p, l, v, ic, i)),
                None => r = r.push(Space::new().width(Length::Fill)),
            }
            n += 1;
        }
        col = col.push(r);
    }
    col.into()
}

/// "Disconnected" banner: accent bar, badge, one sentence, outline Connect button.
/// Small KPI card of the Contracts and Follow-ups pages: label and number, no icon.
fn kpi_small<'a>(p: ui::P, label: &str, value: String, h: f32) -> El<'a> {
    container(
        column![
            ui::muted(p, label.to_string(), 12.0),
            ui::tb(value, 22.0).color(p.fg)
        ]
        .spacing(4),
    )
    .padding(20)
    .width(Length::Fill)
    .height(h)
    .style(ui::card_s)
    .into()
}

fn kpi_row<'a>(p: ui::P, items: Vec<(&str, String)>, per: usize, h: f32) -> El<'a> {
    let per = if phone() {
        2
    } else if narrow() {
        4
    } else {
        per
    };
    let mut col = column![].spacing(12);
    let mut it = items.into_iter().peekable();
    while it.peek().is_some() {
        let mut r = row![].spacing(12);
        for _ in 0..per {
            match it.next() {
                Some((l, v)) => r = r.push(kpi_small(p, l, v, h)),
                None => r = r.push(Space::new().width(Length::Fill)),
            }
        }
        col = col.push(r);
    }
    col.into()
}

fn disconnected(s: &State, key: &str) -> bool {
    s.set
        .integ
        .iter()
        .find(|r| sv(&r["key"]) == key)
        .map(|r| sv(&r["status"]) != "Connected")
        .unwrap_or(false)
}

fn banner<'a>(s: &'a State, p: ui::P, keys: &[&str]) -> Option<El<'a>> {
    if s.set.integ.is_empty() {
        return None;
    }
    let mut out = column![].spacing(8);
    let mut any = false;
    for k in keys {
        if let Some(r) = s.set.integ.iter().find(|r| sv(&r["key"]) == *k) {
            if sv(&r["status"]) != "Connected" {
                any = true;
                let msg = sv(&r["message"]);
                out = out.push(
                    container(
                        row![
                            container(Space::new())
                                .width(3)
                                .height(Length::Fill)
                                .style(ui::fill(|p| p.c3, 0.0)),
                            container(
                                row![
                                    ui::badge("Disconnected".into(), ui::BK::Mut),
                                    ui::t(msg, 14.0).color(p.fg).width(Length::Fill),
                                    ui::btn(p, ui::K::Out, "Connect", None, true)
                                        .on_press(Msg::Go("settings:integrations".into())),
                                ]
                                .spacing(12)
                                .align_y(Center)
                            )
                            .padding([13, 16])
                            .width(Length::Fill),
                        ]
                        .height(Length::Shrink),
                    )
                    .width(Length::Fill)
                    .style(ui::card_s),
                );
            }
        }
    }
    any.then(|| out.into())
}

fn with_banner<'a>(s: &'a State, keys: &[&str], body: El<'a>) -> El<'a> {
    let p = ui::pal_of(s.dark);
    match banner(s, p, keys) {
        Some(b) => column![b, body].spacing(12).into(),
        None => body,
    }
}

fn tabs<'a>(s: &State, names: &[&str]) -> El<'a> {
    let mut r = row![].spacing(2);
    for (i, n) in names.iter().enumerate() {
        r = r.push(tab_btn(n, s.ptab == i, Msg::PTab(i)));
    }
    if phone() {
        // a phone shows all tabs, in as many lines as they need (like the reference)
        return container(r.wrap().vertical_spacing(2))
            .padding(3)
            .style(ui::fill(|p| p.mutc, 10.0))
            .into();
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

fn status_chips(res: &str, col: &str, all: &str) -> Vec<(String, String, String)> {
    let mut v = vec![(all.to_string(), col.to_string(), String::new())];
    if let Some(c) = registry::resource(res).and_then(|r| r.col(col)) {
        for o in c.options {
            v.push((o.to_string(), col.to_string(), o.to_string()));
        }
    }
    v
}

fn empty_note<'a>(p: ui::P, t: &str) -> El<'a> {
    container(ui::muted(p, t.to_string(), 14.0))
        .padding(20)
        .into()
}

fn back_btn<'a>(p: ui::P, label: &str) -> El<'a> {
    ui::btn(p, ui::K::Out, label, Some("chevL"), true)
        .on_press(Msg::Close)
        .into()
}

// ---------------------------------------------------------------- dispatch

pub fn page(s: &State) -> Option<El<'_>> {
    let p = ui::pal_of(s.dark);
    Some(match s.page.as_str() {
        "dashboard" => dash(s, p),
        "tasks" => table_card(
            s,
            &TblOpts {
                title: Some("Task manager".into()),
                chips: vec![
                    ("Pending", "status", "Open", "tasks:status:Open"),
                    (
                        "In Progress",
                        "status",
                        "In progress",
                        "tasks:status:In progress",
                    ),
                    ("Completed", "status", "Done", "tasks:status:Done"),
                    ("Overdue", "due", "overdue", "tasks:due:overdue"),
                ]
                .into_iter()
                .map(|(l, c, v, k)| {
                    (
                        format!("{l}:{}", s.kpi.get(k).copied().unwrap_or(0)),
                        c.to_string(),
                        v.to_string(),
                    )
                })
                .collect(),
                add_label: Some("New task".into()),
                avatars: Some(false),
                plain_name: true,
                no_select: true,
                tight: true,
                ..Default::default()
            },
        ),
        "people" => table_card(
            s,
            &TblOpts {
                link_cols: vec!["company"],
                cols: Some(crate::app::PEOPLE_COLS.to_vec()),
                ..Default::default()
            },
        ),
        "companies" => table_card(
            s,
            &TblOpts {
                square: true,
                ..Default::default()
            },
        ),
        "lists" => lists(s, p),
        "enrichment" => enrichment(s, p),
        "emails" => emails(s, p),
        "templates" => with_banner(
            s,
            &["email"],
            table_card(
                s,
                &TblOpts {
                    title: Some("Custom templates".into()),
                    sub: Some(format!(
                        "{} templates. Sequences use these same templates.",
                        total(s)
                    )),
                    add_label: Some("New template".into()),
                    avatars: Some(false),
                    plain_name: true,
                    bold_name: true,
                    no_select: true,
                    short_dates: true,
                    suffix: vec![("used_in", "steps")],
                    ..Default::default()
                },
            ),
        ),
        "sequences" => sequences(s, p),
        "domains" => domains(s, p),
        "calls" => calls(s, p),
        "conversations" => conversations(s, p),
        "meetings" => meetings(s, p),
        "followups" => followups(s, p),
        "contracts" => contracts(s, p),
        "research" => research(s, p),
        "campaigns" | "schedule" | "reports" => table_card(
            s,
            &TblOpts {
                avatars: Some(true),
                square: true,
                sub_key: Some("note"),
                // dates as "Nov 10", times as "9:00 AM", and the artifact's words for the status
                short_dates: s.page != "campaigns",
                ampm: s.page == "schedule",
                status_map: match s.page.as_str() {
                    "schedule" => vec![("Active", "Running"), ("Draft", "Scheduled")],
                    "reports" => vec![("Completed", "Ready")],
                    _ => vec![],
                },
                ..Default::default()
            },
        ),
        "help" => help(s, p),
        _ => return None,
    })
}

// ---------------------------------------------------------------- dashboard

fn mini_list<'a>(
    p: ui::P,
    title: &str,
    page: &str,
    rows: &'a [Row],
    name: &str,
    sub: impl Fn(&Row) -> String,
) -> El<'a> {
    let mut c = column![row![
        ui::tb(title.to_string(), 16.0)
            .color(p.fg)
            .width(Length::Fill),
        button(
            row![
                ui::tm("View all", 12.0).color(p.pri_ink),
                ui::icon("upRight", 10.0, p.pri_ink)
            ]
            .spacing(4)
            .align_y(Center)
        )
        .style(ui::plain_style)
        .padding(0)
        .on_press(Msg::Go(page.to_string()))
    ]
    .align_y(Center)]
    .spacing(0);
    c = c.push(Space::new().height(8));
    if rows.is_empty() {
        c = c.push(ui::muted(p, "Nothing here yet.", 14.0));
    }
    for (i, r) in rows.iter().enumerate() {
        let st = fv(r, "status");
        let left = container(
            column![
                ui::tm(fv(r, name), 14.0).color(p.fg),
                ui::muted(p, sub(r), 12.0)
            ]
            .spacing(0),
        )
        .padding([4, 20])
        .width(if phone() {
            Length::Fill
        } else {
            Length::FillPortion(2)
        });
        let right: El = if st.is_empty() {
            Space::new().into()
        } else {
            ui::badge(st.clone(), ui::status_kind(&st))
        };
        let line = row![
            left,
            ui::vline(|p| p.bd, Length::Fill),
            container(right)
                .padding([0, 20])
                .width(if phone() {
                    Length::Shrink
                } else {
                    Length::FillPortion(1)
                })
                .align_x(iced::alignment::Horizontal::Right)
                .center_y(Length::Fill)
        ]
        .height(40);
        if i > 0 {
            c = c.push(ui::hline(|p| p.bd));
        }
        c = c.push(line);
    }
    container(c)
        .padding(20)
        .width(Length::Fill)
        .style(ui::card_s)
        .into()
}

fn dash(s: &State, p: ui::P) -> El<'_> {
    let stats = kpis(
        p,
        vec![
            ("People", count_of(s, "people"), "user"),
            ("Emails", count_of(s, "emails"), "mail"),
            ("Conversations", count_of(s, "conversations"), "chat"),
            ("Contracts", count_of(s, "contracts"), "brief"),
        ],
    );
    let t = mini_list(p, "Tasks", "tasks", &s.dash_tasks, "task", |r| {
        let ty = fv(r, "type");
        if !ty.is_empty() {
            return ty;
        }
        let d = fv(r, "due");
        let o = fv(r, "owner");
        match (d.is_empty(), o.is_empty()) {
            (true, true) => "No due date".into(),
            (false, true) => format!("Due {d}"),
            (true, false) => o,
            _ => format!("Due {d} · {o}"),
        }
    });
    let f = mini_list(p, "Follow-ups", "followups", &s.dash_fu, "contact", |r| {
        let a = fv(r, "next_action");
        if a.is_empty() {
            fv(r, "company")
        } else {
            a
        }
    });
    let lists: El = if narrow() {
        column![t, f].spacing(16).into()
    } else {
        row![t, f].spacing(16).into()
    };
    column![stats, lists].spacing(16).into()
}

// ---------------------------------------------------------------- lists

fn lists(s: &State, p: ui::P) -> El<'_> {
    // tabs: People lists / Company lists. The list "type" column holds Contacts or Companies.
    let _ = p;
    let comp = s
        .tbl
        .q
        .filters
        .iter()
        .any(|f| f.col == "type" && f.value == "Companies");
    let tabs = tab_pill(vec![
        tab_btn(
            &format!("People lists ({})", kc(s, "lists", "type", "Contacts")),
            !comp,
            Msg::QuickFilter("type".into(), "Contacts".into()),
        ),
        tab_btn(
            &format!("Company lists ({})", kc(s, "lists", "type", "Companies")),
            comp,
            Msg::QuickFilter("type".into(), "Companies".into()),
        ),
    ]);
    column![
        row![tabs],
        table_card(
            s,
            &TblOpts {
                title: Some("Lists".into()),
                sub: Some(
                    if comp {
                        "Group your companies into lists for campaigns, sharing and bulk actions."
                    } else {
                        "Group your people into lists for campaigns, sharing and bulk actions."
                    }
                    .into()
                ),
                add_label: Some("New list".into()),
                avatars: Some(false),
                no_select: true,
                bold_name: true,
                dash: true,
                sub_key: Some("description"),
                quiet_filters: true,
                tight: true,
                ..Default::default()
            },
        )
    ]
    .spacing(10)
    .into()
}

// ---------------------------------------------------------------- enrichment

fn enrichment(s: &State, p: ui::P) -> El<'_> {
    let _ = p;
    let comp = s
        .tbl
        .q
        .filters
        .iter()
        .any(|f| f.col == "kind" && f.value == "Companies");
    let tabs = tab_pill(vec![
        tab_btn(
            &format!("People ({})", kc(s, "enrichment", "kind", "People")),
            !comp,
            Msg::QuickFilter("kind".into(), "People".into()),
        ),
        tab_btn(
            &format!("Companies ({})", kc(s, "enrichment", "kind", "Companies")),
            comp,
            Msg::QuickFilter("kind".into(), "Companies".into()),
        ),
    ]);
    column![
        row![tabs],
        table_card(
            s,
            &TblOpts {
                title: Some("Records with missing information".into()),
                sub: Some(format!(
                    "{} records need updates. A record leaves this list when all fields are filled in.",
                    total(s)
                )),
                cols: Some(if comp {
                    vec![
                        ("record", "Company"),
                        ("industry", "Industry"),
                        ("location", "Location"),
                        ("missing", "Missing field"),
                        ("fields_found", "Fields found"),
                    ]
                } else {
                    vec![
                        ("record", "Name"),
                        ("company", "Company"),
                        ("job_title", "Job Title"),
                        ("missing", "Missing field"),
                        ("fields_found", "Fields found"),
                    ]
                }),
                fields_of: if comp { 6 } else { 7 },
                action: Some(("Edit", "edit")),
                avatars: Some(false),
                plain_name: true,
                no_select: true,
                dash: true,
                quiet_filters: true,
                no_add: true,
                ..Default::default()
            },
        )
    ]
    .spacing(10)
    .into()
}

fn pager<'a>(s: &State, p: ui::P) -> El<'a> {
    let (pg, size) = s
        .tbl
        .data
        .as_ref()
        .map(|d| (d.page, d.page_size.max(1)))
        .unwrap_or((1, 25));
    let pages = ((total(s) + size - 1) / size).max(1);
    row![
        ui::muted(p, format!("Page {pg} of {pages}"), 12.0),
        Space::new().width(Length::Fill),
        ui::btn(p, ui::K::Out, "Previous", None, true)
            .on_press_maybe((pg > 1).then(|| Msg::PageTo(pg - 1))),
        ui::btn(p, ui::K::Out, "Next", None, true)
            .on_press_maybe((pg < pages).then(|| Msg::PageTo(pg + 1))),
    ]
    .spacing(8)
    .align_y(Center)
    .into()
}

// ---------------------------------------------------------------- emails

fn emails(s: &State, p: ui::P) -> El<'_> {
    let cur = s
        .tbl
        .q
        .filters
        .iter()
        .find(|f| f.col == "status")
        .map(|f| f.value.clone())
        .unwrap_or_default();
    let mut folders = column![].spacing(2);
    if can(s, "emails", "create") {
        folders = folders.push(
            ui::btn(p, ui::K::Pri, "Compose", Some("plus"), false)
                .width(Length::Fill)
                .on_press(Msg::New),
        );
        folders = folders.push(Space::new().height(10));
    }
    // Folders follow the artifact. Only Sent, Scheduled, Drafts and Bounced have data (status of a saved email);
    // the others stay empty because received mail is not read from a mailbox.
    let names: Vec<(String, String, &str)> = vec![
        ("Inbox".into(), "-inbox".into(), "inbox"),
        ("Starred / Flagged".into(), "-starred".into(), "star"),
        ("Sent".into(), "Sent,Replied".into(), "send"),
        ("Scheduled".into(), "Scheduled".into(), "clock"),
        ("Drafts".into(), "Draft".into(), "file"),
        ("Archive".into(), "-archive".into(), "folder"),
        ("Spam / Junk".into(), "-spam".into(), "alert"),
        ("Trash / Bin".into(), "-trash".into(), "trash"),
        ("Bounced".into(), "Failed".into(), "x"),
    ];
    let folder_name = names
        .iter()
        .find(|(_, v, _)| *v == cur)
        .map(|(l, _, _)| l.clone())
        .unwrap_or_else(|| "Inbox".into());
    let cur = if cur.is_empty() {
        "-inbox".to_string()
    } else {
        cur
    };
    // Phone width: the folders become a row of chips above the list.
    let phone_left: Option<El> = phone().then(|| {
        let mut chips = row![].spacing(6);
        for (label, val, _) in &names {
            chips = chips.push(
                button(ui::tm(label.clone(), 12.0))
                    .padding([4, 10])
                    .style(ui::chip_style(cur == *val))
                    .on_press(Msg::QuickFilter("status".into(), val.clone())),
            );
        }
        let mut top = row![].spacing(8).align_y(Center);
        if can(s, "emails", "create") {
            top =
                top.push(ui::btn(p, ui::K::Pri, "Compose", Some("plus"), true).on_press(Msg::New));
        }
        top = top.push(
            scrollable(chips).direction(scrollable::Direction::Horizontal(
                scrollable::Scrollbar::new().width(0).scroller_width(0),
            )),
        );
        container(top).padding(12).into()
    });
    for (label, val, ic) in names {
        let on = cur == val;
        folders = folders.push(
            button(
                row![
                    ui::icon(ic, 16.0, if on { p.pri_ink } else { p.mfg }),
                    ui::tm(label, 14.0)
                ]
                .spacing(10)
                .align_y(Center),
            )
            .width(Length::Fill)
            .padding([8, 12])
            .style(ui::nav_style(on))
            .on_press(Msg::QuickFilter("status".into(), val)),
        );
    }
    folders = folders.push(Space::new().height(10));
    folders = folders.push(
        button(
            row![ui::icon("user", 16.0, p.mfg), ui::tm("People", 14.0)]
                .spacing(10)
                .align_y(Center),
        )
        .width(Length::Fill)
        .padding([8, 12])
        .style(ui::nav_style(false))
        .on_press(Msg::Go("people".into())),
    );
    let left = container(folders)
        .padding(12)
        .width(if phone() { 150 } else { 200 });

    // list pane
    let search = container(
        row![
            ui::icon("search", 16.0, p.mfg),
            ui::input(
                "Search by name, email, subject or words in the message",
                &s.tbl.search
            )
            .on_input(Msg::Search)
            .on_submit(Msg::RunSearch)
            .style(|th, st| {
                let mut x = ui::input_style(th, st);
                x.border.width = 0.0;
                x.background = iced::Background::Color(iced::Color::TRANSPARENT);
                x
            })
        ]
        .align_y(Center),
    )
    .padding([0, 10])
    .width(Length::Fill)
    .style(ui::outline(|p| ui::mix(p.bg, p.card, 0.4), |p| p.bd, 8.0));
    let mut bar = row![search].spacing(8).align_y(Center);
    if can(s, "emails", "export") {
        bar = bar.push(
            ui::btn(p, ui::K::Out, "Export", Some("download"), true).on_press(Msg::OpenExport),
        );
    }
    bar = bar.push(
        ui::btn(p, ui::K::Out, "Email setup", Some("cog"), true)
            .on_press(Msg::Go("settings".into())),
    );
    let mut list = column![
        container(bar).padding(12),
        ui::hline(|p| p.bd),
        container(ui::tb(folder_name.clone(), 14.0).color(p.fg)).padding([12, 16]),
        ui::hline(|p| p.bd)
    ];
    let rs = rows_of_tbl(s);
    if rs.is_empty() && s.tbl.data.is_some() {
        let tail = if folder_name == "Inbox" {
            " Received email appears here once an email provider is connected."
        } else {
            ""
        };
        list = list.push(empty_note(
            p,
            &format!("Your {folder_name} is empty.{tail}"),
        ));
    }
    for r in rs {
        let st = fv(r, "status");
        let line = row![
            container(ui::tm(fv(r, "to"), 14.0).color(p.fg)).width(Length::FillPortion(3)),
            column![
                ui::tm(fv(r, "subject"), 14.0).color(p.fg),
                ui::muted(
                    p,
                    fv(r, "message").lines().next().unwrap_or("").to_string(),
                    12.0
                )
                .wrapping(iced::widget::text::Wrapping::None),
            ]
            .spacing(2)
            .width(Length::FillPortion(6)),
            ui::badge(st.clone(), ui::status_kind(&st)),
            container(ui::muted(p, fv(r, "date"), 12.0)).width(90),
        ]
        .spacing(12)
        .align_y(Center);
        list = list.push(
            button(container(line).padding([12, 16]).width(Length::Fill))
                .style(ui::plain_style)
                .padding(0)
                .width(Length::Fill)
                .on_press(Msg::Open(r.id.clone())),
        );
        list = list.push(ui::hline(|p| p.bd));
    }
    list = list.push(container(pager(s, p)).padding([12, 16]));
    let reading = s
        .record
        .as_ref()
        .filter(|r| r.res == "emails" && r.id.is_some() && !s.edit_drawer);
    let right: El = match reading {
        Some(r) => email_detail(s, r, r.id.as_deref().unwrap_or(""), p),
        None => scrollable(list)
            .style(ui::scroll_style)
            .width(Length::Fill)
            .into(),
    };
    let body = match phone_left {
        Some(pl) => card(column![pl, ui::hline(|p| p.bd), right].height(Length::Fixed(620.0))),
        None => {
            card(row![left, ui::vline(|p| p.bd, Length::Fill), right].height(Length::Fixed(620.0)))
        }
    };
    with_banner(s, &["email"], body)
}

fn email_detail<'a>(s: &'a State, r: &'a RecordView, id: &str, p: ui::P) -> El<'a> {
    let f = |k: &str| r.fields.get(k).cloned().unwrap_or_default();
    let st = f("status");
    let mut bar = row![back_btn(p, "Back")].spacing(8).align_y(Center);
    if can(s, "emails", "edit") {
        bar = bar.push(
            ui::btn(p, ui::K::Out, "Edit", Some("edit"), true).on_press(Msg::EditDrawer(true)),
        );
    }
    if can(s, "emails", "delete") {
        bar = bar.push(Space::new().width(Length::Fill));
        bar = bar.push(if r.confirm_delete {
            ui::btn(p, ui::K::Des, "Yes, delete", Some("trash"), true).on_press(Msg::Delete)
        } else {
            ui::btn(p, ui::K::Out, "Delete", Some("trash"), true).on_press(Msg::AskDelete)
        });
    }
    let who = f("to");
    let meta = row![
        ui::avatar(&who, 40.0),
        column![
            ui::tm(format!("To: {who}"), 14.0).color(p.fg),
            ui::muted(p, format!("{} · {}", f("date"), f("campaign")), 12.0)
        ]
        .spacing(2)
        .width(Length::Fill),
        ui::badge(st.clone(), ui::status_kind(&st)),
    ]
    .spacing(12)
    .align_y(Center);
    scrollable(column![
        container(bar).padding(12),
        ui::hline(|p| p.bd),
        container(
            column![
                ui::tb(f("subject"), 20.0).color(p.fg),
                meta,
                ui::hline(|p| p.bd),
                ui::t(f("message"), 14.0).color(p.fg),
                view_actions(s, r, id),
            ]
            .spacing(16)
        )
        .padding(24),
    ])
    .style(ui::scroll_style)
    .width(Length::Fill)
    .into()
}

// ---------------------------------------------------------------- person profile panel

/// Right-side profile panel of a person (artifact: header, tabs, Overview grid).
/// Only Overview has data here; the other tabs point to their page.
pub fn person_panel<'a>(s: &'a State, r: &'a RecordView) -> El<'a> {
    let p = ui::pal_of(s.dark);
    let f = |k: &str| r.fields.get(k).cloned().unwrap_or_default();
    let (name, company, st) = (f("name"), f("company"), f("status"));
    let mut hd = row![
        ui::avatar(&name, 32.0),
        column![
            ui::tb(name.clone(), 14.0).color(p.fg),
            ui::muted(p, company.clone(), 12.0)
        ]
        .spacing(0),
    ]
    .spacing(10)
    .align_y(Center);
    if !st.is_empty() {
        hd = hd.push(ui::badge(st.clone(), ui::status_kind(&st)));
    }
    hd = hd.push(Space::new().width(Length::Fill));
    if can(s, "people", "edit") {
        hd = hd.push(
            ui::btn(p, ui::K::Out, "Edit", Some("edit"), true).on_press(Msg::EditDrawer(true)),
        );
    }
    hd = hd.push(ui::btn(p, ui::K::Out, "Close", None, true).on_press(Msg::Close));
    let names = [
        "Overview",
        "Emails",
        "Calls",
        "Conversations",
        "Meetings",
        "Follow-ups",
        "Contracts",
        "Activity",
    ];
    let tab_row = |range: std::ops::Range<usize>| -> El<'a> {
        let mut t = row![].spacing(2);
        for i in range {
            t = t.push(tab_btn(names[i], s.ptab == i, Msg::PTab(i)));
        }
        t.into()
    };
    let tabs_el = container(column![tab_row(0..7), tab_row(7..8)].spacing(2))
        .padding(3)
        .style(ui::fill(|p| p.mutc, 10.0));
    let body: El = if s.ptab == 0 {
        let cell = |label: &str, key: &str, fmt: fn(String) -> String| -> El<'a> {
            let v = f(key);
            let val: El = if v.is_empty() {
                ui::muted(p, "Not added", 14.0).into()
            } else {
                ui::tm(fmt(v), 14.0).color(p.fg).into()
            };
            column![
                column![ui::muted(p, label.to_string(), 12.0), val].spacing(2),
                Space::new().height(8),
                ui::hline(|p| p.bd)
            ]
            .width(Length::FillPortion(1))
            .into()
        };
        let id = |v: String| v;
        let pair = |a: El<'a>, b: El<'a>| -> El<'a> { row![a, b].spacing(24).into() };
        let missing: Vec<&str> = [
            ("company", "Company"),
            ("industry", "Industry"),
            ("job_title", "Job Title"),
            ("phone_number", "Phone Number"),
            ("email", "Email"),
            ("links", "Links"),
            ("website", "Website"),
            ("location", "Location"),
        ]
        .iter()
        .filter(|(k, _)| f(k).is_empty())
        .map(|(_, l)| *l)
        .collect();
        let mut c = column![].spacing(16);
        if !missing.is_empty() {
            c = c.push(
                container(ui::tm(
                    format!(
                        "{} field(s) are missing. Select Edit to add them.",
                        missing.len()
                    ),
                    14.0,
                ))
                .padding([12, 16])
                .width(Length::Fill)
                .style(ui::outline(|p| p.card, |p| p.bd, 8.0)),
            );
        }
        c = c
            .push(pair(
                cell("Full name", "name", id),
                cell("Company", "company", id),
            ))
            .push(pair(
                cell("Industry", "industry", id),
                cell("Job title", "job_title", id),
            ))
            .push(pair(
                cell("Phone numbers", "phone_number", id),
                cell("Email addresses", "email", id),
            ))
            .push(pair(
                cell("Website", "website", |v| {
                    v.trim_start_matches("https://")
                        .trim_start_matches("http://")
                        .trim_end_matches('/')
                        .to_string()
                }),
                cell("Location", "location", id),
            ))
            .push(pair(
                cell("Social and professional links", "links", id),
                cell("Status", "status", id),
            ));
        if !company.is_empty() {
            c = c.push(
                ui::btn(p, ui::K::Out, "Open company profile", None, true)
                    .on_press(Msg::Go("companies".into())),
            );
        }
        if !missing.is_empty() {
            c = c.push(ui::tb("Enrichment", 14.0).color(p.fg));
            c = c.push(ui::muted(
                p,
                format!("Missing: {}", missing.join(", ")),
                12.0,
            ));
        }
        c.into()
    } else {
        let (label, page) = match s.ptab {
            1 => ("Emails", "emails"),
            2 => ("Calls", "calls"),
            3 => ("Conversations", "conversations"),
            4 => ("Meetings", "meetings"),
            5 => ("Follow-ups", "followups"),
            6 => ("Contracts", "contracts"),
            _ => ("Activity", ""),
        };
        let mut c = column![ui::muted(
            p,
            if page.is_empty() {
                "No activity history is stored for this person.".to_string()
            } else {
                format!("{label} are not linked to this person in this view yet. Open the {label} page and search for {}.", f("name"))
            },
            14.0
        )]
        .spacing(12);
        if !page.is_empty() {
            c = c.push(
                ui::btn(p, ui::K::Out, &format!("Open {label}"), None, true)
                    .on_press(Msg::Go(page.into())),
            );
        }
        c.into()
    };
    column![
        container(hd).padding([10, 16]),
        ui::hline(|p| p.bd),
        scrollable(
            container(column![tabs_el, body].spacing(16))
                .padding(16)
                .width(Length::Fill)
        )
        .style(ui::scroll_style)
        .height(Length::Fill)
    ]
    .into()
}

// ---------------------------------------------------------------- sequences

fn sequences(s: &State, p: ui::P) -> El<'_> {
    let _ = p;
    let body = table_card(
        s,
        &TblOpts {
            title: Some("Sequences".into()),
            sub: Some(String::new()),
            add_label: Some("New sequence".into()),
            top_extra: Some(("Bump templates", "templates")),
            avatars: Some(false),
            plain_name: true,
            bold_name: true,
            no_select: true,
            dash: true,
            sub_key: Some("note"),
            seq_actions: true,
            ..Default::default()
        },
    );
    // "Create a sequence with AI": layout only. The app has no rules reader, so there is no input or button.
    let p = ui::pal_of(s.dark);
    let ai = card(
        container(
            column![
                ui::tb("Create a sequence with AI", 14.0).color(p.fg),
                ui::muted(
                    p,
                    "Describe the sequence in plain words and get editable steps. Not available yet: build steps by hand with New sequence.",
                    12.0
                ),
            ]
            .spacing(8),
        )
        .padding(20),
    );
    with_banner(s, &["email", "ai"], column![ai, body].spacing(16).into())
}

fn sequence_detail<'a>(s: &'a State, r: &'a RecordView, _id: &str, p: ui::P) -> El<'a> {
    let f = |k: &str| r.fields.get(k).cloned().unwrap_or_default();
    let st = f("status");
    let mut top = row![
        back_btn(p, "All sequences"),
        ui::tb(f("sequence"), 20.0).color(p.fg),
        ui::badge(st.clone(), ui::status_kind(&st)),
        Space::new().width(Length::Fill),
    ]
    .spacing(12)
    .align_y(Center);
    if can(s, "sequences", "edit") {
        top = top.push(
            ui::btn(p, ui::K::Out, "Edit details", Some("edit"), true)
                .on_press(Msg::EditDrawer(true)),
        );
    }
    let names = [
        "Builder",
        "Enrollment",
        "Activity",
        "Analytics",
        "A/B tests",
        "Rules and schedule",
    ];
    let body: El = match s.ptab {
        1 => enrolled_tab(s, p),
        2 => empty_note(
            p,
            "No activity is recorded for this sequence yet (Not built: activity log).",
        ),
        3 => row![
            kv(p, "Enrolled", f("enrolled")),
            kv(p, "Active", f("active")),
            kv(p, "Replied", f("replied")),
            kv(p, "Reply rate", f("reply_rate")),
        ]
        .spacing(16)
        .into(),
        4 => empty_note(p, "A/B tests are not built: there is no data for them yet."),
        _ if s.ptab == 5 => {
            let c = column![
                ui::tb("Stop rules", 16.0).color(p.fg),
                ui::t(
                    "A person is taken out of the sequence when you mark them as replied on their People record. Follow-up steps in the same thread keep the subject of the first email.",
                    14.0
                )
                .color(p.fg),
                ui::tb("Sending schedule", 16.0).color(p.fg),
                ui::t(
                    "Each step waits for the time you set on it. Tick \"Count business days only\" to skip weekends.",
                    14.0
                )
                .color(p.fg),
            ]
            .spacing(10);
            c.into()
        }
        _ => steps_builder(s, p),
    };
    with_banner(
        s,
        &["email", "ai"],
        column![
            card(container(top).padding([14, 20])),
            container(tabs(s, &names)),
            card(container(body).padding(20)),
        ]
        .spacing(16)
        .into(),
    )
}

// ---------------------------------------------------------------- domains

fn domains(s: &State, p: ui::P) -> El<'_> {
    let names = ["Checker", "History", "Domains"];
    let body: El = match s.ptab {
        0 => {
            let go_btn = ui::btn(p, ui::K::Pri, "Check Domain Health", Some("shield"), true)
                .on_press_maybe(
                    (can(s, "sequences", "create") && !s.extra.busy).then_some(Msg::CheckDomain),
                );
            let check = card(
                container(
                    column![
                        ui::tb("Check domain health", 16.0).color(p.fg),
                        ui::muted(
                            p,
                            "Check the SPF, DKIM and DMARC records of a domain.",
                            12.0
                        ),
                        if phone() {
                            // phone: the box on its own line, the button full width under it
                            Element::from(
                                column![
                                    ui::input("example.com", &s.extra.domain_in)
                                        .on_input(Msg::DomainInput)
                                        .on_submit(Msg::CheckDomain)
                                        .width(Length::Fill),
                                    go_btn.width(Length::Fill)
                                ]
                                .spacing(8),
                            )
                        } else {
                            Element::from(
                                row![
                                    ui::input("example.com", &s.extra.domain_in)
                                        .on_input(Msg::DomainInput)
                                        .on_submit(Msg::CheckDomain)
                                        .width(Length::Fill),
                                    go_btn
                                ]
                                .spacing(8)
                                .align_y(Center),
                            )
                        },
                    ]
                    .spacing(8),
                )
                .padding(20),
            );
            let note = |b: &str, t: &str| -> El<'_> {
                row![
                    ui::tb(b.to_string(), 14.0).color(p.fg),
                    ui::t(t.to_string(), 14.0).color(p.fg)
                ]
                .spacing(6)
                .into()
            };
            let req = card(
                container(
                    column![
                        ui::tb("Setup requirements", 16.0).color(p.fg),
                        ui::muted(p, "What this checker does, and what it does not do.", 12.0),
                        note("DNS lookups.", "The server looks up real DNS TXT records for SPF, DKIM (common selectors) and DMARC."),
                        note("Saved result.", "Checking adds the domain to the Domains tab with the result."),
                        note("Not built.", "SMTP tests, blacklist lookups, nameserver and mail server checks, live scan log."),
                    ]
                    .spacing(10),
                )
                .padding(20),
            );
            column![check, req].spacing(16).into()
        }
        1 => card(column![
            head(
                p,
                "Scan history",
                "Saved domain scans. Scan history is not stored yet.",
                vec![]
            ),
            th_row(
                p,
                vec![
                    ("Domain", Length::FillPortion(3)),
                    ("Scanned", Length::FillPortion(2)),
                    ("Duration", Length::FillPortion(2)),
                    ("Results", Length::FillPortion(2)),
                    ("Overall", Length::FillPortion(2)),
                    ("Scan", Length::FillPortion(2)),
                ]
            ),
            container(ui::muted(
                p,
                "No scans yet. Run a scan on the Checker tab.",
                14.0
            ))
            .width(Length::Fill)
            .center_x(Length::Fill)
            .padding([16, 20]),
        ]),
        _ => table_card(
            s,
            &TblOpts {
                title: Some("Domain Health".into()),
                add_label: Some("Add domain".into()),
                avatars: Some(true),
                square: true,
                ..Default::default()
            },
        ),
    };
    column![tabs(s, &names), body].spacing(16).into()
}

// ---------------------------------------------------------------- calls

fn calls(s: &State, p: ui::P) -> El<'_> {
    let names = ["Calls list", "AI agents", "AI campaigns", "Call log"];
    let body: El = if s.ptab == 1 {
        // No AI agent records exist in the app yet, so there is no "New agent" button.
        card(column![
            head(p, "AI voice agents", "", vec![]),
            container(ui::muted(
                p,
                "No agents yet. An agent holds the voice, language, purpose, script and rules for AI calls.",
                14.0
            ))
            .padding([0, 20])
            .width(Length::Fill),
            Space::new().height(16),
            th_row(
                p,
                vec![
                    ("Name", Length::FillPortion(2)),
                    ("Voice", Length::FillPortion(2)),
                    ("Language", Length::FillPortion(2)),
                    ("Purpose", Length::FillPortion(3)),
                    ("AI disclosure", Length::FillPortion(3)),
                ]
            ),
        ])
    } else if s.ptab == 2 {
        card(container(ui::muted(p, "No AI calling campaigns yet.", 14.0)).padding(20))
    } else if s.ptab == 3 {
        let mut c = column![head(p, "Call log", &format!("{} calls", total(s)), vec![])];
        c = c.push(ui::hline(|p| p.bd));
        let mut hd = row![
            container(ui::tm("Contact", 14.0).color(p.mfg)).width(Length::FillPortion(3)),
            container(ui::tm("When", 14.0).color(p.mfg)).width(Length::FillPortion(2)),
            container(ui::tm("Direction", 14.0).color(p.mfg)).width(Length::FillPortion(2)),
            container(ui::tm("Duration", 14.0).color(p.mfg)).width(Length::FillPortion(2)),
            container(ui::tm("Outcome", 14.0).color(p.mfg)).width(Length::FillPortion(3)),
            Space::new().width(80),
        ]
        .spacing(12);
        hd = hd.align_y(Center);
        c = c.push(container(hd).padding([10, 20]).style(hdr_bg2()));
        for r in rows_of_tbl(s) {
            let o = fv(r, "outcome");
            let line = row![
                container(ui::tm(fv(r, "contact"), 14.0).color(p.fg)).width(Length::FillPortion(3)),
                container(ui::t(fv(r, "date"), 14.0).color(p.fg)).width(Length::FillPortion(2)),
                container(ui::t(fv(r, "direction"), 14.0).color(p.fg))
                    .width(Length::FillPortion(2)),
                container(ui::t(fv(r, "duration"), 14.0).color(p.fg)).width(Length::FillPortion(2)),
                container(if o.is_empty() {
                    El::from(ui::muted(p, "—", 14.0))
                } else {
                    ui::badge(o.clone(), ui::status_kind(&o))
                })
                .width(Length::FillPortion(3)),
                ui::btn(p, ui::K::Out, "Open", None, true).on_press(Msg::Open(r.id.clone())),
            ]
            .spacing(12)
            .align_y(Center);
            c = c
                .push(container(line).padding([14, 20]))
                .push(ui::hline(|p| p.bd));
        }
        c = c.push(container(pager(s, p)).padding([12, 20]));
        card(wide(c.into(), 720.0))
    } else {
        table_card(
            s,
            &TblOpts {
                title: Some("Calls".into()),
                chips: status_chips("calls", "outcome", "All"),
                add_label: Some("Log call".into()),
                avatars: Some(true),
                ..Default::default()
            },
        )
    };
    with_banner(
        s,
        &["ai", "phone"],
        column![tabs(s, &names), body].spacing(16).into(),
    )
}

// ---------------------------------------------------------------- conversations

fn conversations(s: &State, p: ui::P) -> El<'_> {
    let toggle = row![
        Space::new().width(Length::Fill),
        ui::btn(
            p,
            ui::K::Out,
            if s.conv_table {
                "Chat view"
            } else {
                "Table view"
            },
            Some(if s.conv_table { "chat" } else { "list" }),
            true
        )
        .on_press(Msg::ConvTable(!s.conv_table)),
    ];
    let open = s
        .record
        .as_ref()
        .filter(|r| r.res == "conversations" && r.id.is_some() && !s.edit_drawer);
    if s.conv_table {
        let mut c = column![
            toggle,
            table_card(
                s,
                &TblOpts {
                    chips: status_chips("conversations", "channel", "All"),
                    avatars: Some(true),
                    ..Default::default()
                }
            )
        ]
        .spacing(12);
        if let Some(r) = open {
            c = c.push(conversation_detail(s, r, p));
        }
        return with_banner(s, &["email"], c.into());
    }
    // chat view: left list, right pane
    let search = container(
        row![
            ui::icon("search", 16.0, p.mfg),
            ui::input("Search conversations...", &s.tbl.search)
                .on_input(Msg::Search)
                .on_submit(Msg::RunSearch)
                .style(|th, st| {
                    let mut x = ui::input_style(th, st);
                    x.border.width = 0.0;
                    x.background = iced::Background::Color(iced::Color::TRANSPARENT);
                    x
                })
        ]
        .align_y(Center),
    )
    .padding([0, 10])
    .width(Length::Fill)
    .style(ui::outline(|p| ui::mix(p.bg, p.card, 0.4), |p| p.bd, 8.0));
    let mut chips = row![].spacing(6);
    let cur = s
        .tbl
        .q
        .filters
        .iter()
        .find(|f| f.col == "channel")
        .map(|f| f.value.clone())
        .unwrap_or_default();
    for (l, v) in [
        ("All", ""),
        ("Email", "Email"),
        ("Phone", "Phone"),
        ("Text", "Text"),
        ("Chat", "Chat"),
    ] {
        chips = chips.push(
            button(ui::tm(l, 12.0))
                .padding([3, 10])
                .style(ui::chip_style(cur == v))
                .on_press(Msg::QuickFilter("channel".into(), v.into())),
        );
    }
    let mut list = column![
        container(search).padding(12),
        container(chips).padding([0, 12]),
        Space::new().height(8),
        ui::hline(|p| p.bd)
    ];
    let rs = rows_of_tbl(s);
    if rs.is_empty() && s.tbl.data.is_some() {
        list = list.push(empty_note(p, "No conversations yet."));
    }
    for r in rs {
        let name = fv(r, "contact");
        let line = row![
            ui::avatar(&name, 40.0),
            column![
                ui::tm(name, 14.0).color(p.fg),
                ui::muted(
                    p,
                    format!("{} · {}", fv(r, "company"), fv(r, "channel")),
                    12.0
                )
            ]
            .spacing(2)
            .width(Length::Fill),
            ui::badge(fv(r, "status"), ui::status_kind(&fv(r, "status"))),
        ]
        .spacing(10)
        .align_y(Center);
        list = list.push(
            button(container(line).padding([12, 16]).width(Length::Fill))
                .style(ui::plain_style)
                .padding(0)
                .on_press(Msg::Open(r.id.clone())),
        );
        list = list.push(ui::hline(|p| p.bd));
    }
    let left = container(scrollable(list).style(ui::scroll_style)).width(if narrow() {
        Length::Fill
    } else {
        Length::Fixed(360.0)
    });
    let pane: El = if let Some(r) = open {
        conversation_detail(s, r, p)
    } else {
        container(
            column![
                ui::icon("chat", 40.0, p.mfg),
                ui::tb("Select a conversation", 16.0).color(p.fg),
                ui::muted(p, "Choose a contact on the left to see the details.", 14.0),
            ]
            .spacing(8)
            .align_x(Center),
        )
        .center(Length::Fill)
        .into()
    };
    let inner: El = if narrow() && open.is_none() {
        left.into()
    } else if narrow() {
        pane
    } else {
        row![left, ui::vline(|p| p.bd, Length::Fill), pane].into()
    };
    with_banner(
        s,
        &["email"],
        column![toggle, card(container(inner).height(Length::Fixed(620.0)))]
            .spacing(12)
            .into(),
    )
}

fn conversation_detail<'a>(s: &'a State, r: &'a RecordView, p: ui::P) -> El<'a> {
    let f = |k: &str| r.fields.get(k).cloned().unwrap_or_default();
    let st = f("status");
    let name = f("contact");
    let mut tools = row![].spacing(8);
    if can(s, "conversations", "edit") {
        tools = tools.push(
            ui::btn(p, ui::K::Out, "Edit", Some("edit"), true).on_press(Msg::EditDrawer(true)),
        );
    }
    let head = row![
        back_btn(p, "Close"),
        ui::avatar(&name, 40.0),
        column![
            ui::tb(name, 16.0).color(p.fg),
            ui::muted(p, f("company"), 12.0)
        ]
        .spacing(2)
        .width(Length::Fill),
        ui::badge(st.clone(), ui::status_kind(&st)),
        tools,
    ]
    .spacing(12)
    .align_y(Center);
    column![
        container(head).padding(16),
        ui::hline(|p| p.bd),
        container(
            column![
                kv(p, "Channel", f("channel")),
                kv(p, "Company", f("company")),
                kv(p, "Status", st),
                ui::muted(
                    p,
                    "Message history is not stored in this version.".to_string(),
                    12.0
                ),
            ]
            .spacing(12)
        )
        .padding(24)
    ]
    .width(Length::Fill)
    .into()
}

fn kv<'a>(p: ui::P, k: &str, v: String) -> El<'a> {
    column![
        ui::muted(p, k.to_string(), 12.0),
        ui::t(if v.is_empty() { "—".to_string() } else { v }, 14.0).color(p.fg)
    ]
    .spacing(2)
    .width(Length::Fill)
    .into()
}

// ---------------------------------------------------------------- meetings

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

fn meetings(s: &State, p: ui::P) -> El<'_> {
    let names = [
        "Calendar",
        "Meetings",
        "Booking links",
        "Inbound routing",
        "Analytics",
        "Integrations",
    ];
    let body: El = match s.ptab {
        1 => table_card(
            s,
            &TblOpts {
                title: Some("Meetings".into()),
                add_label: Some("Add Meeting".into()),
                avatars: Some(false),
                plain_name: true,
                no_select: true,
                dash: true,
                short_dates: true,
                ..Default::default()
            },
        ),
        0 => calendar(s, p),
        2 => column![
            note_box(p, "", "Booking links hold your meeting rules and decide which times are free. A public page that prospects open themselves needs to be published on your own domain, and this is not set up yet."),
            card(column![
                head(p, "Booking links", "Single host, multiple hosts or round-robin.", vec![]),
                grid(p, &[("Name", 3), ("Type", 2), ("Hosts", 2), ("Length", 2), ("Rules", 4), ("Video", 1), ("Meetings", 1), ("Status", 1)], vec![]),
                empty_note(p, "No booking links yet (Not built: booking links are not stored)."),
            ]),
            card(column![
                head(p, "Team", "Hosts come from this list. It is also used for list sharing.", vec![]),
                grid(p, &[("Name", 4), ("Role", 2), ("Meetings", 2)], vec![]),
                container(
                    row![
                        ui::muted(p, "People who can host are managed in Settings, Users.", 14.0).width(Length::Fill),
                        ui::btn(p, ui::K::Out, "Open Users", None, true).on_press(Msg::Go("settings".into())),
                    ]
                    .align_y(Center)
                )
                .padding(20),
            ]),
        ]
        .spacing(16)
        .into(),
        3 => column![
            note_box(p, "Website form not connected. ", "Real form submissions need a form endpoint on your website. Routing rules are not stored in this app yet."),
            card(column![
                head(p, "Routing rules", "Rules run from the top. The first match wins.", vec![]),
                grid(p, &[("#", 1), ("Rule", 3), ("Condition", 3), ("Assign to", 3), ("Booking link", 3)], vec![]),
                empty_note(p, "No rules yet (Not built: routing rules are not stored)."),
            ]),
            card(column![
                head(p, "Inbound requests", "Requests that reached ReachAI and the rep they were assigned to.", vec![]),
                grid(p, &[("Received", 2), ("Name", 2), ("Company", 2), ("Email", 2), ("Source", 2), ("Status", 2)], vec![]),
                empty_note(p, "No inbound requests yet."),
            ]),
        ]
        .spacing(16)
        .into(),
        4 => {
            // Counts come from the meetings loaded on this page (up to 25 rows).
            let rows = rows_of_tbl(s);
            let today = {
                let (y, m, d) = platform::today();
                format!("{y:04}-{m:02}-{d:02}")
            };
            let total = rows.len();
            let held = rows.iter().filter(|r| fv(r, "status") == "Held").count();
            let cancelled = rows.iter().filter(|r| fv(r, "status") == "Cancelled").count();
            let noshow = rows.iter().filter(|r| fv(r, "status") == "No-show").count();
            let upcoming = rows
                .iter()
                .filter(|r| fv(r, "status") == "Scheduled" && fv(r, "date") >= today)
                .count();
            let done = held + cancelled + noshow;
            let rate = (held * 100).checked_div(done).map(|r| format!("{r}%")).unwrap_or_else(|| "-".to_string());
            let mut hosts: Vec<(String, [usize; 4])> = vec![];
            for r in rows {
                let h = fv(r, "host");
                let h = if h.is_empty() { "Unassigned".to_string() } else { h };
                let i = match hosts.iter().position(|(n, _)| *n == h) {
                    Some(i) => i,
                    None => {
                        hosts.push((h, [0; 4]));
                        hosts.len() - 1
                    }
                };
                let st = fv(r, "status");
                hosts[i].1[0] += 1;
                if st == "Held" { hosts[i].1[1] += 1 }
                if st == "Cancelled" { hosts[i].1[2] += 1 }
                if st == "Scheduled" && fv(r, "date") >= today { hosts[i].1[3] += 1 }
            }
            let hrows: Vec<Vec<El>> = hosts
                .into_iter()
                .map(|(n, c)| {
                    vec![
                        ui::t(n, 14.0).color(p.fg).into(),
                        ui::t(c[0].to_string(), 14.0).color(p.fg).into(),
                        ui::t(c[1].to_string(), 14.0).color(p.fg).into(),
                        ui::t(c[2].to_string(), 14.0).color(p.fg).into(),
                        ui::t(c[3].to_string(), 14.0).color(p.fg).into(),
                    ]
                })
                .collect();
            column![
                card(column![
                    head(p, "Meeting analytics", "Showing all meetings.", vec![]),
                    container(kpi_row(
                        p,
                        vec![
                            ("Total meetings", total.to_string()),
                            ("Completed", held.to_string()),
                            ("Cancelled", cancelled.to_string()),
                            ("Upcoming", upcoming.to_string()),
                            ("Completion rate", rate),
                        ],
                        5,
                        86.0
                    ))
                    .padding([0, 20]),
                    Space::new().height(20),
                ]),
                card(column![
                    head(p, "By team member", "", vec![]),
                    grid(p, &[("Team member", 4), ("Total", 2), ("Completed", 2), ("Cancelled", 2), ("Upcoming", 2)], hrows),
                ]),
                ui::muted(p, "Not built: rescheduled count, date presets and the weekly trend (no data stored).", 12.0),
            ]
            .spacing(16)
            .into()
        }
        _ => {
            let st = |k: &str| -> (String, String) {
                match s.set.integ.iter().find(|r| sv(&r["key"]) == k) {
                    Some(r) if sv(&r["status"]) == "Connected" => ("Connected".into(), sv(&r["provider"])),
                    _ => ("Not connected".into(), "Not connected".into()),
                }
            };
            let feats: [(&str, &str, &str); 6] = [
                ("Calendar sync", "calendar", "Google Calendar or Microsoft 365 (Outlook) connected with OAuth. This allows two-way sync, avoids double-booking and shows outside events."),
                ("Video meetings", "video", "Zoom or Google Meet connected with OAuth. This creates a unique link for each meeting."),
                ("Recording and transcript", "", "Recording access from your video provider and a transcription service. Until then you can paste a transcript by hand."),
                ("AI preparation, summary and follow-up", "llm", "An AI text provider with an API key. Until then you can write summaries by hand."),
                ("CRM sync (Salesforce or HubSpot)", "", "Salesforce or HubSpot connected with OAuth, with permission to create and update meetings and contacts."),
                ("Website form routing", "", "A form endpoint on your website that sends submissions to ReachAI. Until then you can enter a form request by hand to test your routing rules."),
            ];
            let rows: Vec<Vec<El>> = feats
                .iter()
                .map(|(f, k, need)| {
                    let (status, provider) = if k.is_empty() { ("Not connected".to_string(), "Not connected".to_string()) } else { st(k) };
                    let kind = if status == "Connected" { ui::BK::Ok } else { ui::BK::Warn };
                    vec![
                        ui::t(f.to_string(), 14.0).color(p.fg).into(),
                        ui::badge(status, kind),
                        ui::t(provider, 14.0).color(p.fg).into(),
                        ui::t(need.to_string(), 14.0).color(p.fg).into(),
                    ]
                })
                .collect();
            card(column![
                head(p, "Integrations", "These features need a connection. Nothing here is simulated.", vec![]),
                grid(p, &[("Feature", 3), ("Status", 3), ("Provider", 2), ("What is needed", 8)], rows),
            ])
        }
    };
    let mut col = column![tabs(s, &names)].spacing(12);
    if s.ptab == 0 {
        col = col.push(
            container(
                row![
                    container(Space::new())
                        .width(3)
                        .height(Length::Fill)
                        .style(ui::fill(|p| p.c3, 0.0)),
                    container({
                        let lead = ui::tb("No outside calendar is connected. ", 14.0).color(p.fg);
                        let rest = ui::t(
                            "Only meetings saved in ReachAI are shown. Connect Google Calendar or Outlook to see outside events and avoid double-booking.",
                            14.0
                        )
                        .color(p.fg)
                        .width(Length::Fill);
                        if narrow() {
                            El::from(column![lead, rest].spacing(2))
                        } else {
                            row![lead, rest].align_y(Center).into()
                        }
                    })
                    .padding([13, 16])
                    .width(Length::Fill),
                ]
                .height(Length::Shrink),
            )
            .width(Length::Fill)
            .style(ui::card_s),
        );
    }
    with_banner(s, &["calendar"], col.push(body).into())
}

fn calendar(s: &State, p: ui::P) -> El<'_> {
    let (ty, tm_, td) = platform::today();
    let base = ty * 12 + (tm_ as i32 - 1) + s.cal_off;
    let (y, m) = (base.div_euclid(12), (base.rem_euclid(12) + 1) as u32);
    let first = platform::days_from_civil(y, m, 1);
    let next = if m == 12 {
        platform::days_from_civil(y + 1, 1, 1)
    } else {
        platform::days_from_civil(y, m + 1, 1)
    };
    let dim = (next - first) as u32;
    // 1970-01-01 was a Thursday; Sunday = 0
    let offset = ((first + 4).rem_euclid(7)) as u32;
    let (py, pm) = if m == 1 { (y - 1, 12) } else { (y, m - 1) };
    let prev_dim = (first - platform::days_from_civil(py, pm, 1)) as u32;
    let rs = rows_of_tbl(s);
    let key = |d: u32| format!("{y:04}-{m:02}-{d:02}");
    let nav = row![
        ui::icon_btn(p, "chevL", 32.0)
            .style(ui::kind_style(ui::K::Out))
            .on_press(Msg::CalMove(-1)),
        ui::icon_btn(p, "chevR", 32.0)
            .style(ui::kind_style(ui::K::Out))
            .on_press(Msg::CalMove(1)),
        ui::tb(format!("{} {}", MONTHS[(m - 1) as usize], y), 16.0)
            .color(p.fg)
            .width(Length::Fill),
        ui::btn(p, ui::K::Out, "Today", None, true).on_press(Msg::CalMove(0)),
    ]
    .spacing(8)
    .align_y(Center);
    let mut grid = column![].spacing(0);
    let mut wk = row![];
    for d in ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"] {
        wk = wk.push(
            container(ui::t(d, 12.0).color(p.mfg))
                .width(Length::Fill)
                .center_x(Length::Fill)
                .padding([10, 8]),
        );
    }
    grid = grid.push(wk).push(ui::hline(|p| p.bd));
    let weeks = (offset + dim).div_ceil(7);
    for w in 0..weeks {
        let mut line = row![];
        for dow in 0..7u32 {
            let idx = w * 7 + dow;
            let cell: El = if idx < offset || idx >= offset + dim {
                let n = if idx < offset {
                    prev_dim - (offset - idx) + 1
                } else {
                    idx - offset - dim + 1
                };
                container(ui::t(n.to_string(), 12.0).color(ui::alpha(p.mfg, 0.7)))
                    .padding([12, 16])
                    .width(Length::Fill)
                    .height(96)
                    .into()
            } else {
                let d = idx - offset + 1;
                let k = key(d);
                let today = s.cal_off == 0 && d == td;
                let sel = s.cal_sel.as_deref() == Some(k.as_str());
                let mut c = column![container(ui::tm(d.to_string(), 12.0).color(if today {
                    p.prf
                } else {
                    p.fg
                }))
                .center_x(22)
                .center_y(22)
                .style(move |_: &Theme| container::Style {
                    background: today.then_some(iced::Background::Color(p.pri)),
                    border: iced::border::rounded(11),
                    ..Default::default()
                })]
                .spacing(4);
                for r in rs.iter().filter(|r| fv(r, "date") == k).take(2) {
                    let t = fv(r, "time");
                    let label = if t.is_empty() {
                        fv(r, "meeting")
                    } else {
                        format!("{} {}", t, fv(r, "meeting"))
                    };
                    let label = if phone() {
                        "•".to_string()
                    } else if label.chars().count() > 17 {
                        format!("{}…", label.chars().take(16).collect::<String>())
                    } else {
                        label
                    };
                    c = c.push(
                        container(
                            ui::t(label, 11.0)
                                .color(p.pri_ink)
                                .wrapping(iced::widget::text::Wrapping::None),
                        )
                        .padding([1, 6])
                        .width(Length::Fill)
                        .style(ui::fill(|p| ui::alpha(p.pri, 0.14), 4.0)),
                    );
                }
                button(
                    container(c)
                        .padding(iced::Padding {
                            top: 10.0,
                            right: 6.0,
                            bottom: 6.0,
                            left: 10.0,
                        })
                        .width(Length::Fill)
                        .height(96),
                )
                .padding(0)
                .width(Length::Fill)
                .style(move |th: &Theme, st| {
                    let mut x = ui::plain_style(th, st);
                    if sel {
                        x.background = Some(iced::Background::Color(ui::alpha(p.pri, 0.08)));
                    }
                    x
                })
                .on_press(Msg::CalSel(Some(k)))
                .into()
            };
            line = line
                .push(container(cell).width(Length::Fill))
                .push(ui::vline(|p| p.bd, Length::Fixed(96.0)));
        }
        grid = grid.push(line).push(ui::hline(|p| p.bd));
    }
    let cal = card(column![
        container(nav).padding([16, 20]),
        ui::hline(|p| p.bd),
        grid
    ]);

    // right column
    let day_list = |title: String, items: Vec<&Row>| -> El<'_> {
        let mut c = column![ui::tb(title, 14.0).color(p.fg), Space::new().height(8)].spacing(0);
        if items.is_empty() {
            c = c.push(ui::muted(p, "Nothing planned.", 14.0));
        }
        let n = items.len();
        for (i, r) in items.into_iter().enumerate() {
            c = c.push(
                button(
                    column![
                        ui::tm(format!("{} with {}", fv(r, "meeting"), fv(r, "with")), 14.0)
                            .color(p.fg),
                        ui::muted(
                            p,
                            format!("{} · {}", fmt_date(&fv(r, "date"), true), fv(r, "time")),
                            11.0
                        )
                    ]
                    .spacing(4)
                    .width(Length::Fill),
                )
                .padding([12, 0])
                .width(Length::Fill)
                .style(ui::plain_style)
                .on_press(Msg::Open(r.id.clone())),
            );
            if i + 1 < n {
                c = c.push(ui::hline(|p| p.bd));
            }
        }
        container(c)
            .padding(20)
            .width(Length::Fill)
            .style(ui::card_s)
            .into()
    };
    let sel_card: El = match &s.cal_sel {
        None => container(
            column![
                ui::icon("clock", 24.0, p.mfg),
                ui::tb("No date selected", 14.0).color(p.fg),
                ui::muted(p, "Click a day on the calendar to view its meetings.", 11.0)
                    .align_x(iced::alignment::Horizontal::Center)
            ]
            .spacing(6)
            .align_x(iced::Alignment::Center),
        )
        .padding(24)
        .width(Length::Fill)
        .center_x(Length::Fill)
        .style(ui::card_s)
        .into(),
        Some(k) => day_list(
            fmt_date(k, false),
            rs.iter().filter(|r| &fv(r, "date") == k).collect(),
        ),
    };
    let today_key = format!("{ty:04}-{tm_:02}-{td:02}");
    let mut up: Vec<&Row> = rs
        .iter()
        .filter(|r| fv(r, "date") >= today_key && fv(r, "status") != "Cancelled")
        .collect();
    up.sort_by_key(|r| (fv(r, "date"), fv(r, "time")));
    up.truncate(4);
    let right = column![sel_card, day_list("Upcoming Meetings".into(), up)].spacing(16);
    if narrow() {
        column![cal, right].spacing(16).into()
    } else {
        row![
            container(cal).width(Length::Fill),
            container(right).width(275)
        ]
        .spacing(16)
        .into()
    }
}

// ---------------------------------------------------------------- follow-ups

fn followups(s: &State, p: ui::P) -> El<'_> {
    let kp = kpi_row(
        p,
        vec![
            (
                "Active sequences",
                kc(s, "sequences", "status", "Active").to_string(),
            ),
            (
                "Paused sequences",
                kc(s, "sequences", "status", "Paused").to_string(),
            ),
            (
                "Completed sequences",
                kc(s, "sequences", "status", "Completed").to_string(),
            ),
            ("Follow-up emails sent", "0".to_string()),
            (
                "Pending tasks",
                kc(s, "tasks", "status", "Open").to_string(),
            ),
            ("Overdue tasks", "0".to_string()),
            (
                "Prospect replies",
                kc(s, "followups", "replied", "Yes").to_string(),
            ),
            ("Meetings from follow-ups", "0".to_string()),
        ],
        7,
        104.0,
    );
    let names = [
        "All Follow-ups",
        "Sequences",
        "Tasks",
        "Automation Rules",
        "Analytics",
    ];
    let body: El = if s.ptab == 0 {
        table_card(
            s,
            &TblOpts {
                title: Some("All follow-ups".into()),
                sub: Some(
                    "Every contact in a follow-up sequence. A reply stops automatic emails for that contact."
                        .into(),
                ),
                add_label: Some("Add contacts".into()),
                avatars: Some(false),
                no_select: true,
                plain_name: true,
                tight: true,
                empty_text: Some(
                    "No contacts are in a follow-up sequence yet. Select Add contacts.".into(),
                ),
                ..Default::default()
            },
        )
    } else if s.ptab == 1 {
        table_card(
            s,
            &TblOpts {
                title: Some("Sequences".into()),
                sub: Some(
                    "The sequences contacts can follow. Open one to change its steps.".into(),
                ),
                add_label: Some("New sequence".into()),
                avatars: Some(false),
                plain_name: true,
                no_select: true,
                tight: true,
                ..Default::default()
            },
        )
    } else if s.ptab == 2 {
        table_card(
            s,
            &TblOpts {
                title: Some("Tasks".into()),
                add_label: Some("New task".into()),
                avatars: Some(false),
                plain_name: true,
                no_select: true,
                tight: true,
                ..Default::default()
            },
        )
    } else if s.ptab == 3 {
        column![
            note_box(p, "", "Rules react to what a contact does. Automation rules are not stored in this app yet."),
            card(column![
                head(p, "Automation rules", "", vec![]),
                grid(p, &[("Rule", 3), ("Trigger", 3), ("Applies to", 2), ("Action", 4), ("Status", 1), ("Delay", 1), ("Times run", 1)], vec![]),
                empty_note(p, "No automation rules (Not built: no data)."),
            ]),
        ]
        .spacing(12)
        .into()
    } else {
        card(column![
            head(p, "Step-by-step performance", "Sent counts come from the sequence log. Opens, clicks and bounces are not tracked.", vec![]),
            grid(p, &[("Step", 3), ("Type", 2), ("Reached", 1), ("Emails sent", 1), ("Delivery", 1), ("Open", 1), ("Click", 1), ("Reply", 1), ("Bounce", 1), ("Meetings", 1), ("Tasks done", 1)], vec![]),
            empty_note(p, "No per-step results are stored yet (Not built)."),
        ])
    };
    with_banner(
        s,
        &["email", "ai"],
        column![kp, tabs(s, &names), body].spacing(12).into(),
    )
}

// ---------------------------------------------------------------- contracts

fn contracts(s: &State, p: ui::P) -> El<'_> {
    let kp = kpi_row(
        p,
        vec![
            ("Total contracts", count_of(s, "contracts")),
            ("Active", kc(s, "contracts", "status", "Active").to_string()),
            (
                "Pending offers",
                kc(s, "contracts", "status", "Offer sent").to_string(),
            ),
            (
                "Completed",
                kc(s, "contracts", "status", "Completed").to_string(),
            ),
            ("Closed", kc(s, "contracts", "status", "Closed").to_string()),
            (
                "Fixed-price",
                kc(s, "contracts", "type", "Fixed price").to_string(),
            ),
            ("Hourly", kc(s, "contracts", "type", "Hourly").to_string()),
        ],
        7,
        86.0,
    );
    let t = table_card(
        s,
        &TblOpts {
            title: Some("Contracts".into()),
            sub: Some("From proposal to closure. Fixed-price and hourly.".into()),
            add_label: Some("New contract".into()),
            avatars: Some(false),
            plain_name: false,
            no_select: true,
            tight: true,
            raw_dates: true,
            prefix: vec![("value", "$")],
            link_cols: vec!["client", "person"],
            ..Default::default()
        },
    );
    // Total contract value: the sum of the values on this page when the whole list fits on it.
    let rows = rows_of_tbl(s);
    let fits = total(s) as usize <= rows.len();
    let sum: f64 = rows
        .iter()
        .filter_map(|r| fv(r, "value").replace(',', "").parse::<f64>().ok())
        .sum();
    let kp2 = if fits {
        Some(kpi_row(
            p,
            vec![(
                "Total contract value",
                format!("${}", commas(&format!("{sum:.0}"))),
            )],
            7,
            86.0,
        ))
    } else {
        None
    };
    let mut c = column![kp].spacing(12);
    if let Some(k) = kp2 {
        c = c.push(k);
    }
    c.push(t).into()
}

fn contract_detail<'a>(s: &'a State, r: &'a RecordView, p: ui::P) -> El<'a> {
    let f = |k: &str| r.fields.get(k).cloned().unwrap_or_default();
    let st = f("status");
    // The eight steps of the artifact; the stored status says which one is current.
    let steps = [
        "Proposal and interview",
        "Contract offer",
        "Offer review",
        "Accept or reject",
        "Contract activation",
        "Work in progress",
        "Contract completion",
        "Contract closure",
    ];
    let at = match st.as_str() {
        "Proposal" => 0,
        "Offer sent" => 1,
        "Offer review" => 2,
        "Accepted" | "Rejected" => 3,
        "Active" => 5,
        "Completed" => 6,
        "Closed" => 7,
        _ => 0,
    };
    let pill = |i: usize| -> El<'a> {
        let cur = i == at;
        let past = i < at;
        container(
            row![
                container(ui::tm((i + 1).to_string(), 10.0).color(p.fg))
                    .center(18)
                    .style(ui::fill(|p| p.mutc, 9.0)),
                if cur {
                    ui::tb(steps[i].to_string(), 12.0).color(p.fg)
                } else {
                    ui::tm(steps[i].to_string(), 12.0).color(if past { p.fg } else { p.mfg })
                }
            ]
            .spacing(8)
            .align_y(Center),
        )
        .padding([5, 10])
        .style(ui::outline(
            |p| p.card,
            move |p| {
                if cur {
                    p.pri_ink
                } else if past {
                    ui::alpha(p.suc, 0.55)
                } else {
                    p.bd
                }
            },
            8.0,
        ))
        .into()
    };
    let mut line1 = row![].spacing(8);
    let mut line2 = row![].spacing(8);
    for i in 0..steps.len() {
        if i < 6 {
            line1 = line1.push(pill(i));
        } else {
            line2 = line2.push(pill(i));
        }
    }
    let bar: El = if narrow() {
        // pills flow into as many lines as the width allows (like the reference)
        let mut w = row![].spacing(8);
        for i in 0..steps.len() {
            w = w.push(pill(i));
        }
        w.wrap().vertical_spacing(8).into()
    } else {
        column![line1, line2].spacing(8).into()
    };
    let mut top = row![
        back_btn(p, "All contracts"),
        ui::tb(f("contract"), 16.0).color(p.fg),
        ui::badge(st.clone(), ui::status_kind(&st)),
        Space::new().width(Length::Fill),
    ]
    .spacing(12)
    .align_y(Center);
    if can(s, "contracts", "edit") {
        if st == "Active" {
            top = top.push(
                ui::btn(p, ui::K::Pri, "Complete contract", None, true)
                    .on_press(Msg::CompleteContract),
            );
        }
        top = top.push(ui::btn(p, ui::K::Out, "Edit", None, true).on_press(Msg::EditDrawer(true)));
    }
    let names = [
        "Overview",
        "Milestones",
        "Work diary",
        "Payments",
        "Feedback",
        "Activity",
    ];
    let money = |v: &str| -> String {
        if v.is_empty() {
            String::new()
        } else {
            format!("${}", commas(v))
        }
    };
    let body: El = match s.ptab {
        1 => milestones_view(s, p),
        3 => {
            // Payments: the contract value against the milestones (paid and not yet paid).
            let (mut paid, mut open) = (0i64, 0i64);
            for m in &s.extra.miles {
                let c = m["amount_cents"].as_i64().unwrap_or(0);
                if sv(&m["state"]) == "paid" {
                    paid += c;
                } else {
                    open += c;
                }
            }
            let mut c = column![].spacing(12);
            if disconnected(s, "pay") {
                c = c.push(note_box(
                    p,
                    "",
                    "No payment provider is connected. Payment statuses are tracked here by hand. They are not confirmed payments.",
                ));
            }
            c = c.push(card(column![
                head(p, "Fees and balance", "", vec![]),
                container(
                    row![
                        kv(p, "Gross contract amount", money(&f("value"))),
                        kv(p, "Released payments", money_cents(paid)),
                        kv(p, "Pending payments", money_cents(open)),
                    ]
                    .spacing(16)
                )
                .padding([0, 20]),
                Space::new().height(16),
            ]));
            c = c.push(card(column![
                head(
                    p,
                    "Withdrawals",
                    "Fees, earnings and withdrawals are not stored (Not built).",
                    vec![]
                ),
                grid(
                    p,
                    &[
                        ("Method", 2),
                        ("Amount", 2),
                        ("Date", 2),
                        ("Reference", 3),
                        ("Status", 2)
                    ],
                    vec![]
                ),
                empty_note(p, "No withdrawals recorded."),
            ]));
            return column![
                container(top),
                card(container(bar).padding(16)),
                tabs(s, &names),
                c
            ]
            .spacing(12)
            .into();
        }
        2 | 4 | 5 => {
            let what = [
                "",
                "",
                "The work diary",
                "",
                "Feedback",
                "The activity history",
            ][s.ptab];
            empty_note(
                p,
                &format!("{what} is not stored for contracts yet (Not built)."),
            )
        }
        _ => {
            let cell = |label: &str, v: String, link: Option<&'static str>| -> El<'a> {
                let val: El = if v.is_empty() {
                    ui::muted(p, "Not added", 14.0).into()
                } else if let Some(pg) = link {
                    button(ui::link_text(v, 14.0, ui::link_color(p)))
                        .style(ui::plain_style)
                        .padding(0)
                        .on_press(Msg::Go(pg.into()))
                        .into()
                } else {
                    ui::tm(v, 14.0).color(p.fg).into()
                };
                column![
                    column![ui::muted(p, label.to_string(), 12.0), val].spacing(2),
                    Space::new().height(8),
                    ui::hline(|p| p.bd)
                ]
                .width(Length::FillPortion(1))
                .into()
            };
            // 4 values per line on a desktop, 3 on a tablet, 1 on a phone
            let per = if phone() {
                1
            } else if narrow() {
                3
            } else {
                4
            };
            let mut all: Vec<El> = vec![
                cell("Client", f("client"), Some("companies")),
                cell("Associated person", f("person"), Some("people")),
                cell("Contract type", f("type"), None),
            ];
            if per == 4 {
                // (the reference has "Payment terms" here: not stored, so the place stays empty)
                all.push(Space::new().width(Length::FillPortion(1)).into());
            }
            all.push(cell("Total amount", money(&f("value")), None));
            all.push(cell("Start date", f("start"), None));
            all.push(cell("End date", f("end"), None));
            let mut g = column![].spacing(16);
            let mut it = all.into_iter().peekable();
            while it.peek().is_some() {
                let mut rw = row![].spacing(24);
                for _ in 0..per {
                    rw = rw.push(
                        it.next()
                            .unwrap_or_else(|| Space::new().width(Length::FillPortion(1)).into()),
                    );
                }
                g = g.push(rw);
            }
            if can(s, "contracts", "delete") {
                g = g.push(if r.confirm_delete {
                    ui::btn(p, ui::K::Des, "Yes, delete contract", None, true).on_press(Msg::Delete)
                } else {
                    ui::btn(p, ui::K::Out, "Delete contract", None, true).on_press(Msg::AskDelete)
                });
            }
            g.into()
        }
    };
    // the Milestones tab brings its own cards
    let body: El = if s.ptab == 1 {
        body
    } else {
        card(container(body).padding(20))
    };
    column![
        container(top),
        card(container(bar).padding(16)),
        tabs(s, &names),
        body
    ]
    .spacing(12)
    .into()
}

// ---------------------------------------------------------------- list detail

fn list_detail<'a>(s: &'a State, r: &'a RecordView, p: ui::P) -> El<'a> {
    let f = |k: &str| r.fields.get(k).cloned().unwrap_or_default();
    let st = f("status");
    let mut top = row![
        back_btn(p, "Back to lists"),
        ui::tb(f("list"), 20.0).color(p.fg),
        ui::badge(f("type"), ui::BK::Mut),
        ui::badge(st.clone(), ui::status_kind(&st)),
        Space::new().width(Length::Fill),
    ]
    .spacing(12)
    .align_y(Center);
    if can(s, "lists", "edit") {
        top = top.push(
            ui::btn(p, ui::K::Out, "Edit details", Some("edit"), true)
                .on_press(Msg::EditDrawer(true)),
        );
    }
    let info = row![
        kv(p, "Type", f("type")),
        kv(p, "Members", f("contacts")),
        kv(p, "Updated", f("updated")),
    ]
    .spacing(16);
    // Members: the app stores only a member count per list, not the member records.
    let members = card(column![
        head(p, "Members", &format!("{} records", f("contacts")), vec![]),
        ui::hline(|p| p.bd),
        th_row(
            p,
            vec![
                ("Name", Length::FillPortion(3)),
                ("Company", Length::FillPortion(3)),
                ("Job Title", Length::FillPortion(3)),
                ("Email", Length::FillPortion(3)),
            ]
        ),
        empty_note(p, "No member records are stored for this list yet."),
    ]);
    column![
        card(container(top).padding([14, 20])),
        card(container(info).padding(20)),
        members,
    ]
    .spacing(16)
    .into()
}

/// Template editor screen: Back, title, Save template; form card on the left, preview tabs on the right.
/// Only name, category, status and subject are stored. The other artifact fields are not built.
fn template_editor<'a>(s: &'a State, r: &'a RecordView, p: ui::P) -> El<'a> {
    let res = registry::resource("templates").unwrap();
    let f = |k: &str| r.fields.get(k).cloned().unwrap_or_default();
    let editable = can(
        s,
        "templates",
        if r.id.is_some() { "edit" } else { "create" },
    );
    let title = if f("template").is_empty() {
        "New template".to_string()
    } else {
        f("template")
    };
    let mut bar = row![
        back_btn(p, "Back"),
        ui::tb(title, 14.0).color(p.fg),
        Space::new().width(Length::Fill)
    ]
    .spacing(12)
    .align_y(Center);
    if r.id.is_some() && can(s, "templates", "delete") {
        bar = bar.push(if r.confirm_delete {
            ui::btn(p, ui::K::Des, "Yes, delete", None, true).on_press(Msg::Delete)
        } else {
            ui::btn(p, ui::K::Out, "Delete", Some("trash"), true).on_press(Msg::AskDelete)
        });
    }
    if editable {
        bar = bar.push(ui::btn(p, ui::K::Pri, "Save template", None, true).on_press(Msg::Save));
    }
    let text = |key: &'static str, label: &'static str| -> El<'a> {
        let t = ui::input(label, &r.fields.get(key).cloned().unwrap_or_default());
        let t: El = if editable {
            t.on_input(move |v| Msg::Edit(key.to_string(), v))
                .on_submit(Msg::Save)
                .into()
        } else {
            t.into()
        };
        column![ui::label(label.to_string()).color(p.fg), t]
            .spacing(6)
            .into()
    };
    let select = |key: &'static str, label: &'static str, opts: Vec<String>| -> El<'a> {
        let cur = r.fields.get(key).cloned().filter(|v| !v.is_empty());
        column![
            ui::label(label.to_string()).color(p.fg),
            ui::pick(opts, cur, move |v| Msg::Edit(key.to_string(), v))
                .placeholder("Select")
                .width(Length::Fill)
        ]
        .spacing(6)
        .into()
    };
    let mut cats: Vec<String> = ["Intro", "Follow-up", "Meeting", "Reply", "Other"]
        .iter()
        .map(|x| x.to_string())
        .collect();
    let cur_cat = f("category");
    if !cur_cat.is_empty() && !cats.contains(&cur_cat) {
        cats.push(cur_cat);
    }
    let status_opts: Vec<String> = res
        .col("status")
        .unwrap()
        .options
        .iter()
        .map(|o| o.to_string())
        .collect();
    let form: El = card(
        container(
            column![
                ui::tb("Template", 14.0).color(p.fg),
                text("template", "Template name"),
                select("category", "Category", cats),
                select("status", "Status", status_opts),
                text("subject", "Subject"),
                ui::muted(p, "Preview text, heading, message, button, sign-off and brand fields are not stored for templates yet.", 12.0),
            ]
            .spacing(12),
        )
        .padding(20),
    );
    let names = ["Preview", "HTML", "Plain text", "Usage"];
    let mut tr = row![].spacing(2);
    for (i, n) in names.iter().enumerate() {
        tr = tr.push(tab_btn(n, s.ptab == i, Msg::PTab(i)));
    }
    let tabs_el = container(tr).padding(3).style(ui::fill(|p| p.mutc, 10.0));
    let pane: El = match s.ptab {
        0 => card(
            container(
                column![
                    ui::muted(p, f("category").to_uppercase(), 11.0),
                    ui::tb(f("subject"), 16.0).color(p.fg),
                    ui::muted(p, "The message body is not stored for templates, so there is nothing more to preview.", 14.0),
                ]
                .spacing(8),
            )
            .padding(24),
        ),
        3 => card(
            container(
                column![
                    kv(p, "Used in sequences", f("used_in")),
                    kv(p, "Updated", f("updated")),
                ]
                .spacing(12),
            )
            .padding(20),
        ),
        _ => card(container(ui::muted(p, "Not built: the message body is not stored for templates.", 14.0)).padding(20)),
    };
    let right = column![tabs_el, pane].spacing(16).width(Length::Fill);
    let body: El = if narrow() {
        column![form, right].spacing(16).into()
    } else {
        row![container(form).width(Length::Fixed(332.0)), right]
            .spacing(16)
            .into()
    };
    with_banner(s, &["email"], column![bar, body].spacing(16).into())
}

pub fn detail<'a>(s: &'a State, r: &'a RecordView) -> El<'a> {
    let p = ui::pal_of(s.dark);
    let id = r.id.clone().unwrap_or_default();
    match r.res.as_str() {
        "emails" => emails(s, p),
        "sequences" => sequence_detail(s, r, &id, p),
        "contracts" => contract_detail(s, r, p),
        "conversations" => conversations(s, p),
        "templates" => template_editor(s, r, p),
        _ => list_detail(s, r, p),
    }
}

// ---------------------------------------------------------------- research

/// One dropdown per column that filters the table by a value (All x, then the values on the page).
pub fn filter_row<'a>(s: &'a State, p: ui::P, cols: &[(&'static str, &'static str)]) -> El<'a> {
    let res = registry::resource(&s.tbl.res);
    let mut r = row![].spacing(8).align_y(Center);
    for (key, all) in cols {
        let col = res.and_then(|x| x.col(key));
        let mut opts: Vec<String> = match col {
            Some(c) if c.kind == ColKind::Select => {
                c.options.iter().map(|o| o.to_string()).collect()
            }
            _ => {
                let mut v: Vec<String> = rows_of_tbl(s)
                    .iter()
                    .map(|r| fv(r, key))
                    .filter(|x| !x.is_empty())
                    .collect();
                v.sort();
                v.dedup();
                v
            }
        };
        let sel = s
            .tbl
            .q
            .filters
            .iter()
            .find(|f| f.col == *key)
            .map(|f| f.value.clone())
            .unwrap_or_else(|| all.to_string());
        opts.insert(0, all.to_string());
        let k = key.to_string();
        let all2 = all.to_string();
        r = r.push(
            ui::pick(opts, Some(sel), move |v| {
                Msg::FilterPick(k.clone(), if v == all2 { "Any".into() } else { v })
            })
            .multi_select()
            .width(Length::Fixed(160.0)),
        );
    }
    let _ = p;
    r.into()
}

fn research(s: &State, p: ui::P) -> El<'_> {
    let mut r = row![].spacing(2);
    for (i, (l, key)) in registry::RESEARCH_TABS.iter().enumerate() {
        r = r.push(tab_btn(
            l,
            s.tbl.res == *key,
            Msg::Go(format!("research:{i}")),
        ));
    }
    let tabs_el: El = container(r)
        .padding(3)
        .style(ui::outline(|p| p.mutc, |p| p.bd, 8.0))
        .into();
    let body: El = match s.tbl.res.as_str() {
        "r_ai" | "r_ai_contacts" | "r_ai_lists" => {
            // Companies / Contacts / Lists switch (three stored lists of research results)
            let cur = s.tbl.res.as_str();
            let rows = rows_of_tbl(s);
            let avg = {
                let v: Vec<f64> = rows
                    .iter()
                    .filter_map(|r| fv(r, "progress").parse::<f64>().ok())
                    .collect();
                if cur != "r_ai" || v.is_empty() {
                    "-".to_string()
                } else {
                    format!("{:.0}%", v.iter().sum::<f64>() / v.len() as f64)
                }
            };
            let kp = kpis(
                p,
                vec![
                    ("Companies", count_of(s, "r_ai"), "box"),
                    ("Contacts", count_of(s, "r_ai_contacts"), "user"),
                    (
                        "Qualified",
                        kc(s, "r_ai", "status", "Active").to_string(),
                        "check",
                    ),
                    ("Average progress", avg, "chart"),
                ],
            );
            let assistant = card(
                container(
                    column![
                        ui::tb("Research assistant", 14.0).color(p.fg),
                        ui::muted(p, "Describe the companies or people you want to find. ReachAI collects the results into the tables below.", 12.0),
                        note_box(p, "", "Searching the web for new companies needs an AI provider with web search, which is not built. Add companies and contacts by hand with the buttons below."),
                    ]
                    .spacing(8),
                )
                .padding(20),
            );
            let filters: Vec<(&'static str, &'static str)> = match cur {
                "r_ai" => vec![
                    ("industry", "All industries"),
                    ("location", "All locations"),
                    ("company_size", "All sizes"),
                    ("status", "All statuses"),
                ],
                "r_ai_contacts" => vec![
                    ("job_title", "All job titles"),
                    ("company", "All companies"),
                    ("location", "All locations"),
                    ("status", "All statuses"),
                ],
                _ => vec![("type", "All types"), ("status", "All statuses")],
            };
            let (title, add) = match cur {
                "r_ai" => ("Companies", "Add company"),
                "r_ai_contacts" => ("Contacts", "Add contact"),
                _ => ("Lists", "Add list"),
            };
            column![
                assistant,
                kp,
                table_card(
                    s,
                    &TblOpts {
                        title: Some(title.into()),
                        seg: [
                            ("Companies", "r_ai"),
                            ("Contacts", "r_ai_contacts"),
                            ("Lists", "r_ai_lists")
                        ]
                        .iter()
                        .map(|(l, k)| (l.to_string(), format!("research-view:{k}"), cur == *k))
                        .collect(),
                        filters,
                        search_hint: Some("Search by name, keyword or website".into()),
                        add_label: Some(add.into()),
                        square: cur == "r_ai",
                        avatars: Some(cur != "r_ai_lists"),
                        ..Default::default()
                    }
                )
            ]
            .spacing(12)
            .into()
        }
        "r_comp" | "r_comp_lists" => {
            let cur = s.tbl.res.as_str();
            let kp = kpis(
                p,
                vec![
                    ("Competitors", count_of(s, "r_comp"), "target"),
                    (
                        "High threat",
                        kc(s, "r_comp", "threat_level", "High").to_string(),
                        "alert",
                    ),
                    ("Research lists", count_of(s, "r_comp_lists"), "list"),
                ],
            );
            let assistant = card(
                container(
                    column![
                        ui::tb("Competitor research assistant", 14.0).color(p.fg),
                        ui::muted(p, "Describe the competitors you want to research. ReachAI collects the results into the tables below.", 12.0),
                        note_box(p, "", "Searching the web for competitors needs an AI provider with web search, which is not built. Add competitors by hand with the button below."),
                    ]
                    .spacing(8),
                )
                .padding(20),
            );
            let (filters, title, add): (Vec<(&'static str, &'static str)>, &str, &str) =
                if cur == "r_comp" {
                    (
                        vec![
                            ("industry", "All industries"),
                            ("location", "All locations"),
                            ("company_size", "All sizes"),
                            ("threat_level", "All threat levels"),
                        ],
                        "Competitors",
                        "Add competitor",
                    )
                } else {
                    (vec![("status", "All statuses")], "Lists", "Add list")
                };
            column![
                assistant,
                kp,
                table_card(
                    s,
                    &TblOpts {
                        title: Some(title.into()),
                        seg: [("Competitors", "r_comp"), ("Lists", "r_comp_lists")]
                            .iter()
                            .map(|(l, k)| (l.to_string(), format!("research-view:{k}"), cur == *k))
                            .collect(),
                        filters,
                        search_hint: Some("Search by name, keyword or website".into()),
                        add_label: Some(add.into()),
                        square: cur == "r_comp",
                        avatars: Some(true),
                        ..Default::default()
                    }
                )
            ]
            .spacing(12)
            .into()
        }
        _ => {
            // records collected: the sum on this page when the whole list fits on it
            let rows = rows_of_tbl(s);
            let fits = total(s) as usize <= rows.len();
            let collected: i64 = rows
                .iter()
                .filter_map(|r| fv(r, "records").parse::<i64>().ok())
                .sum();
            let kp = kpis(
                p,
                vec![
                    ("Collections", count_of(s, "r_data"), "layers"),
                    (
                        "Running",
                        kc(s, "r_data", "status", "Active").to_string(),
                        "refresh",
                    ),
                    (
                        "Completed",
                        kc(s, "r_data", "status", "Completed").to_string(),
                        "check",
                    ),
                    (
                        "Records collected",
                        if fits {
                            commas(&collected.to_string())
                        } else {
                            "-".into()
                        },
                        "list",
                    ),
                ],
            );
            column![
                kp,
                table_card(
                    s,
                    &TblOpts {
                        title: Some("Collections".into()),
                        sub: Some(format!("{} collections", total(s))),
                        add_label: Some("Add collection".into()),
                        avatars: Some(true),
                        square: true,
                        plain_name: true,
                        bold_name: true,
                        no_select: true,
                        filters: vec![("status", "All statuses")],
                        search_hint: Some("Search collections".into()),
                        ..Default::default()
                    }
                )
            ]
            .spacing(12)
            .into()
        }
    };
    column![tabs_el, body].spacing(16).into()
}

// ---------------------------------------------------------------- help

const FAQ: &[(&str, &str)] = &[
    ("What is in Contacts?", "People, companies, lists and enrichment."),
    ("What is in Outreach?", "Emails, templates, sequences, domain health and calls."),
    ("What is in Sales?", "Conversations, meetings, contracts and follow-ups."),
    ("What is in Research?", "Notes, competitors and data collections."),
    ("What is in Campaigns?", "All campaigns and their schedule."),
    (
        "How do I open a full record?",
        "Click a name in any table. The record opens with all its fields.",
    ),
    (
        "How do I import people or companies?",
        "Open People or Companies and press Import. Choose a CSV or XLSX file, match the columns, check the preview, then save.",
    ),
    (
        "How do I export a table?",
        "Press Export above the table. Choose CSV or XLSX, all rows or selected rows, and the columns you want.",
    ),
    (
        "Why can I not see a page?",
        "Your role decides which pages you can open. Ask the Owner of your company to change your role.",
    ),
    (
        "Why does a page say Disconnected?",
        "That page needs a provider, such as an email service. Open Settings, then Integrations, to connect one.",
    ),
];

fn help(s: &State, p: ui::P) -> El<'_> {
    let mut c = column![
        container(ui::tb("Help", 16.0).color(p.fg)).padding(iced::Padding {
            top: 20.0,
            right: 20.0,
            bottom: 8.0,
            left: 20.0
        })
    ];
    for (i, (q, a)) in FAQ.iter().enumerate() {
        let open = s.faq == Some(i);
        c = c.push(
            button(
                row![
                    ui::tm(q.to_string(), 14.0).color(p.fg).width(Length::Fill),
                    ui::icon(if open { "chevD" } else { "chevR" }, 16.0, p.mfg),
                ]
                .align_y(Center),
            )
            .width(Length::Fill)
            .padding([16, 20])
            .style(ui::plain_style)
            .on_press(Msg::Faq(i)),
        );
        if open {
            c = c.push(container(ui::t(a.to_string(), 14.0).color(p.mfg)).padding([0, 20]));
            c = c.push(Space::new().height(16));
        }
        c = c.push(container(ui::hline(|p| p.bd)).padding([0, 20]));
    }
    c = c.push(Space::new().height(12));
    container(card(c))
        .max_width(if phone() { 10000.0 } else { 760.0 })
        .into()
}

// ---------------------------------------------------------------- filter drawer

pub fn filter_drawer(s: &State) -> El<'_> {
    let p = ui::pal_of(s.dark);
    let Some(res) = registry::resource(&s.tbl.res) else {
        return Space::new().into();
    };
    let title = row![
        ui::tb("Filters", 16.0).color(p.fg).width(Length::Fill),
        ui::btn(p, ui::K::Out, "Close", None, true).on_press(Msg::ToggleFilters)
    ]
    .align_y(Center);
    // One value list per column (the artifact's filter drawer). Select columns list their options,
    // other columns list the values on the loaded page.
    let mut blocks = column![].spacing(12);
    let fcols: Vec<shared::Column> = if res.key == "people" {
        crate::app::PEOPLE_COLS
            .iter()
            .filter_map(|(k, _)| res.col(k).copied())
            .collect()
    } else {
        res.table_cols().copied().collect()
    };
    for col in fcols.iter() {
        let mut opts: Vec<String> = if col.kind == ColKind::Select {
            col.options.iter().map(|o| o.to_string()).collect()
        } else {
            let mut v: Vec<String> = rows_of_tbl(s)
                .iter()
                .map(|r| fv(r, col.key))
                .filter(|x| !x.is_empty())
                .collect();
            v.sort();
            v.dedup();
            v
        };
        let key = col.key.to_string();
        let sel = s
            .tbl
            .q
            .filters
            .iter()
            .find(|f| f.col == col.key && (f.op == "eq" || f.op == "in"))
            .map(|f| f.value.clone());
        opts.insert(0, "Any".to_string());
        blocks = blocks.push(
            column![
                ui::label(col.label.to_string()).color(p.fg),
                ui::pick(opts, sel, move |v| Msg::FilterPick(key.clone(), v))
                    .multi_select()
                    .placeholder(format!("Select {}", col.label.to_lowercase()))
                    .width(Length::Fill)
            ]
            .spacing(6),
        );
    }
    let labels: Vec<String> = res.cols.iter().map(|c| c.label.to_string()).collect();
    let cur_label = s
        .tbl
        .f_col
        .as_ref()
        .and_then(|k| res.col(k))
        .map(|c| c.label.to_string());
    let form = column![
        ui::tb("Advanced condition", 14.0).color(p.fg),
        ui::label("Column").color(p.fg),
        ui::pick(labels, cur_label, |l| Msg::FCol(
            res.cols
                .iter()
                .find(|c| c.label == l)
                .map(|c| c.key.to_string())
                .unwrap_or_default()
        ))
        .placeholder("Choose a column")
        .width(Length::Fill),
        ui::label("Condition").color(p.fg),
        ui::pick(
            OPS.iter().map(|o| o.to_string()).collect::<Vec<_>>(),
            s.tbl.f_op.clone(),
            Msg::FOp
        )
        .placeholder("Choose a condition")
        .width(Length::Fill),
        ui::label("Value").color(p.fg),
        ui::input("Value", &s.tbl.f_val)
            .on_input(Msg::FVal)
            .on_submit(Msg::AddFilter),
        ui::btn(p, ui::K::Pri, "Add filter", Some("plus"), false)
            .width(Length::Fill)
            .on_press(Msg::AddFilter),
    ]
    .spacing(8);
    let mut active = column![ui::tb("Active filters", 14.0).color(p.fg)].spacing(6);
    if s.tbl.q.filters.is_empty() {
        active = active.push(ui::muted(p, "No filters yet.", 12.0));
    }
    for f in &s.tbl.q.filters {
        active = active.push(
            container(
                ui::t(
                    format!(
                        "{} {} {}",
                        res.col(&f.col).map(|c| c.label).unwrap_or(&f.col),
                        f.op,
                        f.value
                    ),
                    13.0,
                )
                .color(p.fg),
            )
            .padding([4, 10])
            .style(ui::fill(|p| p.mutc, 12.0)),
        );
    }
    let foot = row![
        ui::btn(p, ui::K::Pri, "Apply filters", None, false).on_press(Msg::ToggleFilters),
        ui::btn(p, ui::K::Out, "Clear all", None, false).on_press(Msg::ClearFilters),
    ]
    .spacing(8);
    column![
        container(title).padding([0, 20]).height(64).center_y(64),
        ui::hline(|p| p.bd),
        scrollable(
            container(
                column![
                    blocks,
                    Space::new().height(12),
                    form,
                    Space::new().height(12),
                    active
                ]
                .spacing(8)
            )
            .padding(20)
        )
        .style(ui::scroll_style)
        .height(Length::Fill),
        ui::hline(|p| p.bd),
        container(foot).padding(16),
    ]
    .into()
}

// ---------------------------------------------------------------- designed sub-views

fn field<'a>(p: ui::P, label: &str, w: Length, input: El<'a>) -> El<'a> {
    column![ui::label(label.to_string()).color(p.mfg), input]
        .spacing(4)
        .width(w)
        .into()
}

/// Vertical step timeline: a dot with a line, then the step card.
fn steps_builder<'a>(s: &'a State, p: ui::P) -> El<'a> {
    let x = &s.extra;
    let can_edit = can(s, "sequences", "edit");
    let mut c = column![].spacing(0);
    if x.steps.is_empty() {
        c = c.push(ui::muted(
            p,
            "No steps yet. Add the first step below.",
            14.0,
        ));
    }
    let n = x.steps.len();
    for (i, st) in x.steps.iter().enumerate() {
        let ti = |ph: &'static str, v: &'a str, f: u8| -> El<'a> {
            let t = ui::input(ph, v);
            if can_edit {
                t.on_input(move |t| Msg::StepSet(i, f, t)).into()
            } else {
                t.into()
            }
        };
        let dot = container(ui::tb((i + 1).to_string(), 12.0).color(iced::Color::WHITE))
            .center(28)
            .style(ui::fill(|p| p.pri, 14.0));
        let line: El = if i + 1 < n || can_edit {
            ui::vline(|p| p.bd, Length::Fill)
        } else {
            Space::new().into()
        };
        let rail = column![dot, container(line).center_x(28).height(Length::Fill)]
            .align_x(Center)
            .width(28);
        let mut body = column![
            row![
                field(
                    p,
                    "Step name",
                    Length::FillPortion(3),
                    ti("Name", &st.name, 0)
                ),
                field(
                    p,
                    "Wait",
                    Length::FillPortion(1),
                    ti("Wait", &st.wait_value, 1)
                ),
                field(
                    p,
                    "Unit",
                    Length::FillPortion(1),
                    ui::pick(
                        vec!["hours".to_string(), "days".to_string(), "weeks".to_string()],
                        (!st.wait_unit.is_empty()).then(|| st.wait_unit.clone()),
                        move |v| Msg::StepSet(i, 2, v),
                    )
                    .width(Length::Fill)
                    .into()
                ),
            ]
            .spacing(12),
            field(
                p,
                "Subject (leave empty on a follow-up to keep the thread)",
                Length::Fill,
                ti("Subject", &st.subject, 3)
            ),
            field(
                p,
                "Message. You can use {{first_name}} and {{company}}",
                Length::Fill,
                ti("Message", &st.body, 4)
            ),
        ]
        .spacing(12);
        if can_edit {
            body = body.push(
                row![
                    ui::check(st.business)
                        .label("Count business days only")
                        .on_toggle(move |v| Msg::StepFlag(i, 0, v)),
                    ui::check(st.reply)
                        .label("Reply in the same thread")
                        .on_toggle(move |v| Msg::StepFlag(i, 1, v)),
                    Space::new().width(Length::Fill),
                    ui::btn(p, ui::K::Out, "Delete step", Some("trash"), true)
                        .on_press(Msg::StepDel(i)),
                ]
                .spacing(16)
                .align_y(Center),
            );
        }
        // Summary card (artifact); the edit form opens under it when Edit is pressed.
        let day = 1 + x.steps[..=i]
            .iter()
            .skip(1)
            .map(|q| {
                let n = q.wait_value.trim().parse::<i64>().unwrap_or(0);
                match q.wait_unit.as_str() {
                    "weeks" => n * 7,
                    "hours" => n / 24,
                    _ => n,
                }
            })
            .sum::<i64>();
        let when = if i == 0 {
            "Starts when the contact is enrolled".to_string()
        } else {
            format!(
                "Wait {} {} ({})",
                st.wait_value,
                if st.wait_unit.is_empty() {
                    "days"
                } else {
                    &st.wait_unit
                },
                if st.business {
                    "business days"
                } else {
                    "calendar days"
                }
            )
        };
        let subj = if st.subject.is_empty() {
            "(Re: previous thread)".to_string()
        } else {
            st.subject.clone()
        };
        let thread = if st.reply {
            "Reply to previous email thread"
        } else {
            "New email thread"
        };
        let mut head_r = row![
            ui::tb(st.name.clone(), 14.0).color(p.fg),
            ui::badge("Automatic".into(), ui::BK::Pro),
            ui::muted(p, "Automatic email", 12.0),
            Space::new().width(Length::Fill),
            ui::muted(p, format!("Day {day}"), 12.0),
        ]
        .spacing(8)
        .align_y(Center);
        if can_edit {
            head_r = head_r
                .push(ui::icon_btn(p, "chevU", 28.0).on_press(Msg::StepMove(i, -1)))
                .push(ui::icon_btn(p, "chevD", 28.0).on_press(Msg::StepMove(i, 1)))
                .push(ui::btn(p, ui::K::Out, "Edit", None, true).on_press(Msg::StepOpen(i)))
                .push(ui::btn(p, ui::K::Out, "Duplicate", None, true).on_press(Msg::StepDup(i)))
                .push(ui::icon_btn(p, "trash", 28.0).on_press(Msg::StepDel(i)));
        }
        let mut sum = column![
            head_r,
            ui::muted(p, when, 12.0),
            ui::tm(format!("Subject: {subj} - {thread}"), 12.0).color(p.fg),
        ]
        .spacing(6);
        if disconnected(s, "email") {
            sum = sum.push(
                container(ui::tm("Needs an email provider to send", 12.0).color(p.fg))
                    .padding([8, 12])
                    .width(Length::Fill)
                    .style(ui::fill(|p| p.mutc, 6.0)),
            );
        }
        let open_form: El = if s.extra.step_open == Some(i) && can_edit {
            column![ui::hline(|p| p.bd), body].spacing(12).into()
        } else {
            Space::new().into()
        };
        c = c.push(
            row![
                rail,
                container(column![sum, open_form].spacing(12))
                    .padding(12)
                    .width(Length::Fill)
                    .style(ui::card_s)
            ]
            .spacing(16),
        );
        c = c.push(Space::new().height(12));
    }
    if can_edit {
        c = c.push(
            row![
                ui::btn(p, ui::K::Out, "Add a step", Some("plus"), false).on_press(Msg::StepAdd),
                ui::btn(p, ui::K::Pri, "Save steps", None, false).on_press(Msg::StepsSave),
            ]
            .spacing(8),
        );
    }
    c.into()
}

fn enrolled_tab<'a>(s: &'a State, p: ui::P) -> El<'a> {
    let x = &s.extra;
    let mut c = column![
        ui::tb("Enrolled people", 16.0).color(p.fg),
        ui::muted(p, format!("{} enrolled", x.enrolls.len()), 12.0),
    ]
    .spacing(4);
    if can(s, "sequences", "edit") {
        c = c.push(Space::new().height(8)).push(
            row![
                ui::input("Email addresses, separated by commas", &x.enroll_emails)
                    .on_input(Msg::EnrollEmails)
                    .width(Length::Fill),
                ui::btn(p, ui::K::Pri, "Enroll", Some("plus"), false)
                    .on_press_maybe((!x.busy).then_some(Msg::Enroll)),
            ]
            .spacing(8),
        );
    }
    c = c.push(Space::new().height(8));
    for e in &x.enrolls {
        let st = sv(&e["state"]);
        let err = sv(&e["error"]);
        c = c.push(ui::hline(|p| p.bd)).push(
            container(
                row![
                    ui::tm(sv(&e["name"]), 14.0)
                        .color(p.fg)
                        .width(Length::FillPortion(3)),
                    container(ui::badge(st.clone(), ui::status_kind(&st)))
                        .width(Length::FillPortion(2)),
                    ui::t(format!("Next step {}", sv(&e["next_step"])), 14.0)
                        .color(p.fg)
                        .width(Length::FillPortion(2)),
                    ui::muted(
                        p,
                        if err.is_empty() {
                            sv(&e["next_at"])
                        } else {
                            err
                        },
                        12.0
                    )
                    .width(Length::FillPortion(3)),
                ]
                .spacing(12)
                .align_y(Center),
            )
            .padding([12, 0]),
        );
    }
    c.into()
}

fn money_cents(c: i64) -> String {
    if c % 100 == 0 {
        format!("${}", commas(&(c / 100).to_string()))
    } else {
        format!("${}.{:02}", commas(&(c / 100).to_string()), c % 100)
    }
}

fn milestones_view<'a>(s: &'a State, p: ui::P) -> El<'a> {
    let x = &s.extra;
    let can_edit = can(s, "contracts", "edit");
    let state_of = |m: &Value| sv(&m["state"]);
    let total: i64 = x
        .miles
        .iter()
        .map(|m| m["amount_cents"].as_i64().unwrap_or(0))
        .sum();
    let released: i64 = x
        .miles
        .iter()
        .filter(|m| state_of(m) == "paid")
        .map(|m| m["amount_cents"].as_i64().unwrap_or(0))
        .sum();
    let sum_line: El = row![
        ui::tm(format!("Total: {}", money_cents(total)), 12.0).color(p.fg),
        ui::tm(format!("Paid: {}", money_cents(released)), 12.0).color(p.fg),
        ui::tm(
            format!("Not paid yet: {}", money_cents(total - released)),
            12.0
        )
        .color(p.fg),
    ]
    .spacing(24)
    .into();
    let rows: Vec<Vec<El>> = x
        .miles
        .iter()
        .map(|m| {
            let id = sv(&m["id"]);
            let state = state_of(m);
            let label = state.replace('_', " ");
            let due = sv(&m["due"]);
            let mut acts = row![].spacing(6).align_y(Center);
            if can_edit && state != "paid" {
                acts = acts
                    .push(
                        ui::btn(p, ui::K::Out, "Payment page", None, true)
                            .on_press(Msg::MAct("link".into(), id.clone())),
                    )
                    .push(
                        ui::btn(p, ui::K::Out, "Check payment", None, true)
                            .on_press(Msg::MAct("refresh".into(), id.clone())),
                    )
                    .push(
                        ui::icon_btn(p, "trash", 32.0)
                            .on_press(Msg::MAct("delete".into(), id.clone())),
                    );
            }
            vec![
                ui::t(sv(&m["title"]), 14.0).color(p.fg).into(),
                ui::t(money_cents(m["amount_cents"].as_i64().unwrap_or(0)), 14.0)
                    .color(p.fg)
                    .into(),
                ui::t(if due.is_empty() { "-".to_string() } else { due }, 14.0)
                    .color(p.fg)
                    .into(),
                ui::badge(label.clone(), ui::status_kind(&label)),
                acts.into(),
            ]
        })
        .collect();
    let mut card_body = column![
        head(
            p,
            "Milestones",
            "Add the steps of the work. A payment page is created by the connected payment provider.",
            vec![]
        ),
        container(sum_line).padding([0, 20]),
        Space::new().height(12),
        grid(p, &[("Milestone", 4), ("Price", 2), ("Due", 2), ("Status", 2), ("Actions", 5)], rows),
    ];
    if x.miles.is_empty() {
        card_body = card_body.push(empty_note(p, "No milestones yet."));
    }
    if can_edit {
        card_body = card_body.push(
            container(
                row![
                    field(
                        p,
                        "Title",
                        Length::FillPortion(3),
                        ui::input("Title", &x.m_title).on_input(Msg::MTitle).into()
                    ),
                    field(
                        p,
                        "Amount",
                        Length::FillPortion(1),
                        ui::input("Amount", &x.m_amount)
                            .on_input(Msg::MAmount)
                            .into()
                    ),
                    field(
                        p,
                        "Due (YYYY-MM-DD)",
                        Length::FillPortion(2),
                        ui::input("Due", &x.m_due).on_input(Msg::MDue).into()
                    ),
                    column![
                        Space::new().height(22),
                        ui::btn(p, ui::K::Pri, "Add milestone", Some("plus"), false)
                            .on_press(Msg::MAdd)
                    ],
                ]
                .spacing(8),
            )
            .padding(20),
        );
    }
    let mut c = column![].spacing(12);
    if disconnected(s, "pay") {
        c = c.push(note_box(
            p,
            "",
            "No payment provider is connected. Payment statuses are tracked here by hand. They are not confirmed payments.",
        ));
    }
    c.push(card(card_body)).into()
}

// ---------------------------------------------------------------- settings tabs

pub fn own_cards(tab: &str) -> bool {
    matches!(
        tab,
        "users"
            | "ai"
            | "usage"
            | "roles"
            | "perms"
            | "notif"
            | "integrations"
            | "company"
            | "support"
            | "profile"
            | "grid"
    )
}

/// Accent-bar note box (like the banners, without a button).
fn note_box<'a>(p: ui::P, lead: &str, rest: &str) -> El<'a> {
    container(
        row![
            container(Space::new())
                .width(3)
                .height(Length::Fill)
                .style(ui::fill(|p| p.c3, 0.0)),
            container(if phone() && !lead.is_empty() {
                // phone: the bold lead on its own line, the text under it
                Element::from(
                    column![
                        ui::tb(lead.to_string(), 14.0).color(p.fg),
                        ui::t(rest.to_string(), 14.0)
                            .color(p.fg)
                            .width(Length::Fill)
                    ]
                    .spacing(2),
                )
            } else {
                Element::from(
                    row![
                        ui::tb(lead.to_string(), 14.0).color(p.fg),
                        ui::t(rest.to_string(), 14.0)
                            .color(p.fg)
                            .width(Length::Fill)
                    ]
                    .align_y(Center),
                )
            })
            .padding([13, 16])
            .width(Length::Fill),
        ]
        .height(Length::Shrink),
    )
    .width(Length::Fill)
    .style(ui::card_s)
    .into()
}

/// On a phone a table-like block keeps a minimum width and scrolls sideways instead of overlapping its cells.
pub fn wide<'a>(e: El<'a>, min: f32) -> El<'a> {
    if phone() {
        scroll_x(e, min)
    } else {
        e
    }
}

/// Keeps the block at least `min` wide and scrolls it sideways when the screen is narrower.
pub fn scroll_x<'a>(e: El<'a>, min: f32) -> El<'a> {
    scrollable(
        container(e)
            .width(Length::Fixed(min))
            .padding(iced::Padding {
                bottom: 14.0,
                ..iced::Padding::ZERO
            }),
    )
    .direction(scrollable::Direction::Horizontal(
        scrollable::Scrollbar::default(),
    ))
    .style(ui::scroll_style)
    .into()
}

/// Simple table: header row and body rows share the column weights.
fn grid<'a>(p: ui::P, cols: &[(&str, u16)], rows: Vec<Vec<El<'a>>>) -> El<'a> {
    let mut c = column![th_row(
        p,
        cols.iter()
            .map(|(l, w)| (*l, Length::FillPortion(*w)))
            .collect()
    )];
    for cells in rows {
        let mut r = row![].spacing(12).align_y(Center);
        for (i, e) in cells.into_iter().enumerate() {
            r = r.push(
                container(e).width(Length::FillPortion(cols.get(i).map(|c| c.1).unwrap_or(1))),
            );
        }
        c = c
            .push(ui::hline(|p| p.bd))
            .push(container(r).padding([14, 20]));
    }
    wide(c.into(), 780.0)
}

fn th_row<'a>(p: ui::P, cols: Vec<(&str, Length)>) -> El<'a> {
    let mut r = row![].spacing(12).align_y(Center);
    for (l, w) in cols {
        r = r.push(container(ui::tm(l.to_string(), 12.0).color(p.mfg)).width(w));
    }
    container(r)
        .padding([10, 20])
        .width(Length::Fill)
        .style(hdr_bg2())
        .into()
}

fn set_card<'a>(p: ui::P, title: &str, sub: &str, body: El<'a>) -> El<'a> {
    card(column![
        head(p, title, sub, vec![]),
        container(body)
            .padding(iced::Padding {
                top: 0.0,
                right: 20.0,
                bottom: 20.0,
                left: 20.0
            })
            .width(Length::Fill),
    ])
}

/// Multi-line text box for a Settings field (its text lives in `s.set.editors`).
fn area<'a>(s: &'a State, key: &str, ph: &str, editable: bool) -> El<'a> {
    match s.set.editors.get(key) {
        Some(c) => {
            let k = key.to_string();
            let e = iced::widget::text_editor(c)
                .placeholder(ph.to_string())
                .size(14)
                .height(Length::Fixed(96.0))
                .padding([9, 12])
                .style(ui::editor_style);
            if editable {
                e.on_action(move |a| Msg::Editor(k.clone(), a)).into()
            } else {
                e.into()
            }
        }
        None => Space::new().height(96).into(),
    }
}

pub fn settings_tab(s: &State) -> Option<El<'_>> {
    let p = ui::pal_of(s.dark);
    let manage = can(s, "settings", "manage");
    Some(match s.set.tab.as_str() {
        "grid" => {
            let v = |k: &str| s.set.values.get(k).cloned().unwrap_or_default();
            let dens = if v("density").is_empty() {
                "Comfortable".to_string()
            } else {
                v("density")
            };
            let psz = if v("pageSize").is_empty() {
                "25".to_string()
            } else {
                v("pageSize")
            };
            let opts = |a: &[&str]| a.iter().map(|x| x.to_string()).collect::<Vec<_>>();
            let cols = if phone() { 1 } else { 3 };
            let cells: Vec<El> = vec![
                column![
                    ui::label("Table density").color(p.fg),
                    ui::pick(
                        opts(&["Compact", "Comfortable", "Spacious"]),
                        Some(dens),
                        |x: String| Msg::SetField("density".into(), x)
                    )
                    .width(Length::Fill)
                ]
                .spacing(8)
                .width(Length::Fill)
                .into(),
                column![
                    ui::label("Row height (px, 40 to 96)").color(p.fg),
                    ui::input("Comfortable is 65", &v("rowHeight"))
                        .on_input(|x| Msg::SetField("rowHeight".into(), x))
                ]
                .spacing(8)
                .width(Length::Fill)
                .into(),
                column![
                    ui::label("Default page size").color(p.fg),
                    ui::pick(opts(&["10", "25", "50", "100"]), Some(psz), |x: String| {
                        Msg::SetField("pageSize".into(), x)
                    })
                    .width(Length::Fill)
                ]
                .spacing(8)
                .width(Length::Fill)
                .into(),
            ];
            let mut g = column![].spacing(16).width(Length::Fill);
            let mut it = cells.into_iter().peekable();
            while it.peek().is_some() {
                let mut r = row![].spacing(16).width(Length::Fill);
                for _ in 0..cols {
                    r = r.push(
                        it.next()
                            .unwrap_or_else(|| Space::new().width(Length::Fill).into()),
                    );
                }
                g = g.push(r);
            }
            g = g.push(
                row![
                    ui::btn(p, ui::K::Pri, "Save", None, false).on_press(Msg::SetSave),
                    ui::btn(p, ui::K::Out, "Reset to defaults", None, false)
                        .on_press(Msg::GridReset),
                ]
                .spacing(8),
            );
            let display = set_card(
                p,
                "Table display",
                "Applied to the data tables the next time a page is opened.",
                g.into(),
            );
            let mut out = column![display].spacing(16);
            for (res, title) in [
                ("people", "People columns"),
                ("companies", "Companies columns"),
            ] {
                let order = crate::app::grid_order(&s.set.values, res);
                let labels: Vec<(String, String)> = registry::resource(res)
                    .map(|r| {
                        r.table_cols()
                            .map(|c| (c.key.to_string(), c.label.to_string()))
                            .collect()
                    })
                    .unwrap_or_default();
                let mut c = column![th_row(
                    p,
                    vec![
                        ("Column", Length::FillPortion(4)),
                        ("Shown", Length::FillPortion(2)),
                        ("Order", Length::Fixed(130.0))
                    ]
                )];
                let n = order.len();
                for (i, (k, on)) in order.iter().enumerate() {
                    let label = labels
                        .iter()
                        .find(|(kk, _)| kk == k)
                        .map(|(_, l)| l.clone())
                        .unwrap_or(k.clone());
                    let (r1, k1, r2, k2, r3, k3) = (
                        res.to_string(),
                        k.clone(),
                        res.to_string(),
                        k.clone(),
                        res.to_string(),
                        k.clone(),
                    );
                    let shown = if i == 0 {
                        ui::check(true)
                    } else {
                        ui::check(*on).on_toggle(move |v| Msg::GridCol(r1.clone(), k1.clone(), v))
                    };
                    c = c.push(ui::hline(|p| p.bd)).push(
                        container(
                            row![
                                container(ui::t(label, 14.0).color(p.fg))
                                    .width(Length::FillPortion(4)),
                                container(shown).width(Length::FillPortion(2)),
                                row![
                                    ui::btn(p, ui::K::Out, "Up", None, true).on_press_maybe(
                                        (i > 1).then(|| Msg::GridMove(r2.clone(), k2.clone(), -1))
                                    ),
                                    ui::btn(p, ui::K::Out, "Down", None, true).on_press_maybe(
                                        (i > 0 && i + 1 < n).then(|| Msg::GridMove(
                                            r3.clone(),
                                            k3.clone(),
                                            1
                                        ))
                                    ),
                                ]
                                .spacing(4)
                                .width(130),
                            ]
                            .spacing(12)
                            .align_y(Center),
                        )
                        .padding([10, 20]),
                    );
                }
                out = out.push(set_card(p, title, "Show, hide and reorder. The first column always stays. Press Save above to keep the changes.", wide(c.into(), 420.0)));
            }
            out.into()
        }
        "company" => {
            const SIZES: [&str; 7] = [
                "Not set", "1-10", "11-50", "51-200", "201-500", "501-1000", "1000+",
            ];
            const MODELS: [&str; 8] = [
                "Not set",
                "B2B",
                "B2C",
                "B2B2C",
                "Marketplace",
                "SaaS subscription",
                "Services or agency",
                "Other",
            ];
            // (key, label, 0 = text, 1 = company size list, 2 = business model list)
            const F: [(&str, &str, u8); 13] = [
                ("name", "Company name", 0),
                ("website", "Company website", 0),
                ("industry", "Industry", 0),
                ("description", "Company description", 3),
                ("products", "Products and services", 3),
                ("audience", "Target audience", 3),
                ("targetIndustries", "Target industries", 0),
                ("size", "Company size", 1),
                ("model", "Business model", 2),
                ("markets", "Main markets", 0),
                ("location", "Company location", 0),
                ("usp", "Unique selling points", 3),
                ("advantages", "Competitive advantages", 3),
            ];
            let cols = if phone() {
                1
            } else if narrow() {
                2
            } else {
                3
            };
            let mut col = column![].spacing(16).width(Length::Fill);
            for chunk in F.chunks(cols) {
                let mut r = row![].spacing(16).width(Length::Fill);
                for (k, l, kind) in chunk {
                    let kk = k.to_string();
                    let cur = s.set.values.get(*k).cloned().unwrap_or_default();
                    let el: El = if *kind == 3 {
                        area(s, k, l, manage)
                    } else if *kind == 0 {
                        let t = ui::input(l, &cur);
                        if manage {
                            t.on_input(move |v| Msg::SetField(kk.clone(), v)).into()
                        } else {
                            t.into()
                        }
                    } else {
                        let opts: Vec<String> = (if *kind == 1 { &SIZES[..] } else { &MODELS[..] })
                            .iter()
                            .map(|x| x.to_string())
                            .collect();
                        let sel = if cur.is_empty() {
                            "Not set".to_string()
                        } else {
                            cur.clone()
                        };
                        ui::pick(opts, Some(sel), move |v: String| {
                            Msg::SetField(
                                kk.clone(),
                                if v == "Not set" { String::new() } else { v },
                            )
                        })
                        .width(Length::Fill)
                        .into()
                    };
                    r = r.push(
                        column![ui::label(l.to_string()).color(p.fg), el]
                            .spacing(8)
                            .width(Length::Fill),
                    );
                }
                for _ in chunk.len()..cols {
                    r = r.push(Space::new().width(Length::Fill));
                }
                col = col.push(r);
            }
            if manage {
                col = col.push(
                    ui::btn(p, ui::K::Pri, "Save Company Details", None, false)
                        .on_press(Msg::SetSave),
                );
            }
            set_card(p, "Company Details", "This is the main business information for competitor research and the AI Assistant.", col.into())
        }
        "support" => {
            let doc = |t: &str, d: &str| -> El<'static> {
                column![
                    ui::tb(t.to_string(), 14.0).color(p.fg),
                    ui::muted(p, d.to_string(), 13.0)
                ]
                .spacing(2)
                .into()
            };
            let list = |title: &str, sub: &str, items: &[(&str, &str)]| -> El<'static> {
                let mut c = column![].spacing(10);
                for (t, d) in items {
                    c = c.push(doc(t, d)).push(ui::hline(|p| p.bd));
                }
                set_card(p, title, sub, c.into())
            };
            let start = list("Getting started", "", &[
                ("Set up your company", "Open Settings, Company Details and save what your company does. Research and the AI Assistant use it."),
                ("Add people and companies", "Use Lists, then import a CSV with the template, or add records one by one in People and Companies."),
                ("Build a sequence", "Open Sequences, add steps, then enroll people. Steps wait until the needed provider is connected."),
                ("Book and track meetings", "Open Meetings, create a booking link or record a meeting by hand."),
                ("Create a contract", "Open Contracts, choose New contract and follow the stages from proposal to closure."),
            ]);
            let docs = list("Documentation", "", &[
                ("People and Companies", "Search, sort, filter and open full profiles. Names are links."),
                ("Emails, Calls and Conversations", "Work from People records. Providers are needed to send or place anything real."),
                ("Meetings", "Booking links, inbound routing and analytics. Calendar needs a provider."),
                ("Contracts", "Fixed-price and hourly contracts with milestones, hours, fees and feedback."),
                ("Settings", "Company Details, Users, Roles, Permissions and display preferences."),
            ]);
            let mut f = column![].spacing(16).width(Length::Fill);
            for chunk in [
                ("email", "Support email"),
                ("phone", "Support phone"),
                ("hours", "Support hours"),
            ]
            .chunks(if phone() { 1 } else { 3 })
            {
                let mut r = row![].spacing(16).width(Length::Fill);
                for (k, l) in chunk {
                    let kk = k.to_string();
                    let t = ui::input(l, s.set.values.get(*k).map(|x| x.as_str()).unwrap_or(""));
                    r = r.push(
                        column![
                            ui::label(l.to_string()).color(p.fg),
                            if manage {
                                t.on_input(move |v| Msg::SetField(kk.clone(), v))
                            } else {
                                t
                            }
                        ]
                        .spacing(8)
                        .width(Length::Fill),
                    );
                }
                f = f.push(r);
            }
            if manage {
                f = f.push(ui::btn(p, ui::K::Pri, "Save", None, false).on_press(Msg::SetSave));
            }
            column![
                start,
                docs,
                set_card(p, "Support contact", "Shown to your team.", f.into())
            ]
            .spacing(16)
            .into()
        }
        "profile" => {
            let me = s.me.as_ref();
            let name = me.map(|m| m.name.clone()).unwrap_or_default();
            let ro = |v: String| -> El<'static> {
                container(ui::t(v, 14.0).color(p.mfg))
                    .padding([9, 12])
                    .width(Length::Fill)
                    .style(ui::fill(|p| ui::mix(p.bg, p.card, 0.4), 8.0))
                    .into()
            };
            let cols = if phone() { 1 } else { 2 };
            let fields = [("name", "Name"), ("title", "Job title"), ("phone", "Phone")];
            let mut f = column![].spacing(16).width(Length::Fill);
            f = f.push(
                row![
                    ui::avatar(&name, 56.0),
                    column![
                        ui::tb(name.clone(), 14.0).color(p.fg),
                        ui::muted(p, me.map(|m| m.email.clone()).unwrap_or_default(), 12.0)
                    ]
                    .spacing(2)
                ]
                .spacing(12)
                .align_y(Center),
            );
            for chunk in fields.chunks(cols) {
                let mut r = row![].spacing(16).width(Length::Fill);
                for (k, l) in chunk {
                    let kk = k.to_string();
                    r = r.push(
                        column![
                            ui::label(l.to_string()).color(p.fg),
                            ui::input(l, s.set.values.get(*k).map(|x| x.as_str()).unwrap_or(""))
                                .on_input(move |v| Msg::SetField(kk.clone(), v))
                        ]
                        .spacing(8)
                        .width(Length::Fill),
                    );
                }
                f = f.push(r);
            }
            f = f.push(
                row![
                    ui::btn(p, ui::K::Pri, "Save profile", None, false).on_press(Msg::SetSave),
                    ui::btn(p, ui::K::Out, "Discard", None, false)
                        .on_press(Msg::Tab("profile".into())),
                ]
                .spacing(8),
            );
            let profile = set_card(p, "Profile", "Your personal account information.", f.into());
            let prefs = set_card(
                p,
                "Personal preferences",
                "Applied right away.",
                column![
                    ui::label("Theme").color(p.fg),
                    ui::pick(
                        vec!["Dark".to_string(), "Light".to_string()],
                        Some(if s.dark { "Dark" } else { "Light" }.to_string()),
                        |v: String| Msg::SetTheme(v == "Dark")
                    )
                    .width(Length::Fixed(260.0)),
                    ui::label("Start page").color(p.fg),
                    ui::pick(
                        crate::app::PAGE_KEYS
                            .iter()
                            .map(|(_, l)| l.to_string())
                            .collect::<Vec<_>>(),
                        Some(
                            crate::app::PAGE_KEYS
                                .iter()
                                .find(|(k, _)| *k
                                    == s.set.values.get("startPage").cloned().unwrap_or_default())
                                .map(|(_, l)| l.to_string())
                                .unwrap_or("Dashboard".into())
                        ),
                        |v: String| Msg::StartPage(
                            crate::app::PAGE_KEYS
                                .iter()
                                .find(|(_, l)| *l == v)
                                .map(|(k, _)| k.to_string())
                                .unwrap_or("dashboard".into())
                        )
                    )
                    .width(Length::Fixed(260.0)),
                ]
                .spacing(8)
                .into(),
            );
            let pw = set_card(
                p,
                "Change password",
                "Use at least 8 characters.",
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
                    ui::btn(p, ui::K::Out, "Change", None, false).on_press(Msg::PwSave),
                ]
                .spacing(8)
                .into(),
            );
            let acct = set_card(
                p,
                "Account information",
                "",
                row![
                    column![
                        ui::muted(p, "Role", 12.0),
                        ui::tb(me.map(|m| m.role.clone()).unwrap_or_default(), 14.0).color(p.fg)
                    ]
                    .spacing(2)
                    .width(Length::Fill),
                    column![
                        ui::muted(p, "Email", 12.0),
                        ro(me.map(|m| m.email.clone()).unwrap_or_default())
                    ]
                    .spacing(2)
                    .width(Length::FillPortion(2)),
                ]
                .spacing(16)
                .into(),
            );
            column![profile, prefs, pw, acct].spacing(16).into()
        }
        "users" => {
            let mut c = column![
                head(
                    p,
                    "Users",
                    "People who can sign in to this workspace.",
                    vec![]
                ),
                ui::hline(|p| p.bd),
                th_row(
                    p,
                    vec![
                        ("Name", Length::FillPortion(3)),
                        ("Email", Length::FillPortion(3)),
                        ("Role", Length::FillPortion(2)),
                        ("Status", Length::FillPortion(2)),
                        ("Invitation", Length::FillPortion(2)),
                        ("Actions", Length::Fixed(130.0)),
                    ]
                ),
            ];
            for u in &s.set.users {
                let id = sv(&u["id"]);
                let active = u["active"] == true;
                let name = sv(&u["name"]);
                let st = if active { "Active" } else { "Switched off" };
                let mut act = row![].width(130);
                if manage {
                    // one real menu per person: resend the invite, change the role, switch off or on
                    let invited = sv(&u["invite"]) == "Invited";
                    let mut choices: Vec<String> = vec![];
                    if invited {
                        choices.push("Resend invite".into());
                    }
                    let cur = sv(&u["role"]);
                    for r in s.set.roles["roles"].as_array().cloned().unwrap_or_default() {
                        let n = sv(&r["name"]);
                        if n != cur {
                            choices.push(format!("Make {n}"));
                        }
                    }
                    choices.push(if active {
                        "Switch off".into()
                    } else {
                        "Switch on".into()
                    });
                    let uid = id.clone();
                    act = act.push(
                        ui::pick(choices, None::<String>, move |c: String| {
                            Msg::UserAct(uid.clone(), c)
                        })
                        .placeholder("Actions")
                        .width(Length::Fill),
                    );
                }
                let inv = sv(&u["invite"]);
                let inv_cell = if inv.is_empty() {
                    "Accepted".to_string()
                } else {
                    inv
                };
                let line = row![
                    container({
                        let you =
                            s.me.as_ref()
                                .map(|m| m.user_id == sv(&u["id"]))
                                .unwrap_or(false);
                        let mut r = row![ui::avatar(&name, 32.0), ui::tm(name, 14.0).color(p.fg)]
                            .spacing(10)
                            .align_y(Center);
                        if you {
                            r = r.push(ui::badge("You".into(), ui::BK::Mut));
                        }
                        r
                    })
                    .width(Length::FillPortion(3)),
                    container(ui::t(sv(&u["email"]), 14.0).color(p.fg))
                        .width(Length::FillPortion(3)),
                    container(ui::t(sv(&u["role"]), 14.0).color(p.fg))
                        .width(Length::FillPortion(2)),
                    container(ui::badge(st.to_string(), ui::status_kind(st)))
                        .width(Length::FillPortion(2)),
                    container(ui::badge(
                        inv_cell.clone(),
                        if inv_cell == "Accepted" {
                            ui::BK::Ok
                        } else {
                            ui::BK::Warn
                        }
                    ))
                    .width(Length::FillPortion(2)),
                    act,
                ]
                .spacing(12)
                .align_y(Center);
                c = c
                    .push(container(line).padding([14, 20]))
                    .push(ui::hline(|p| p.bd));
            }
            let mut out = column![card(wide(c.into(), 900.0))].spacing(16);
            if manage {
                let roles: Vec<String> = s.set.roles["roles"]
                    .as_array()
                    .map(|a| a.iter().map(|r| sv(&r["name"])).collect())
                    .unwrap_or_default();
                let mut f = column![row![
                    field(
                        p,
                        "Name",
                        Length::FillPortion(3),
                        ui::input("Name", &s.set.inv_name)
                            .on_input(Msg::InvName)
                            .into()
                    ),
                    field(
                        p,
                        "Email",
                        Length::FillPortion(3),
                        ui::input("Email", &s.set.inv_email)
                            .on_input(Msg::InvEmail)
                            .into()
                    ),
                    field(
                        p,
                        "Role",
                        Length::FillPortion(2),
                        ui::pick(roles, s.set.inv_role.clone(), Msg::InvRole)
                            .placeholder("Role")
                            .width(Length::Fill)
                            .into()
                    ),
                    column![
                        Space::new().height(22),
                        ui::btn(p, ui::K::Pri, "Add user", Some("plus"), false)
                            .on_press(Msg::Invite)
                    ],
                ]
                .spacing(12)]
                .spacing(10);
                if !s.set.inv_code.is_empty() {
                    f = f.push(
                        ui::t(
                            format!("Invite code (shown once, works 7 days): {}", s.set.inv_code),
                            14.0,
                        )
                        .color(p.fg),
                    );
                }
                out = out.push(set_card(
                    p,
                    "Add user",
                    "The person signs in with the invite code.",
                    wide(f.into(), 560.0),
                ));
            }
            out.into()
        }
        "ai" => {
            let custom = s.set.prompt["isDefault"] != true;
            let llm_on = s
                .set
                .integ
                .iter()
                .any(|r| sv(&r["key"]) == "llm" && sv(&r["status"]) == "Connected");
            let provider = set_card(
                p,
                "AI provider",
                "The AI text provider that writes drafts, summaries and research.",
                row![
                    column![
                        row![
                            ui::badge(if llm_on { "Connected" } else { "Disconnected" }.into(), if llm_on { ui::BK::Ok } else { ui::BK::Mut }),
                            ui::tb(if llm_on { "Connected" } else { "Not connected" }, 14.0).color(p.fg),
                        ].spacing(8).align_y(Center),
                        ui::muted(p, if llm_on { "The assistant answers through your connected AI text provider." } else { "No AI provider is connected. AI writing and research steps stay unavailable." }, 12.0),
                    ].spacing(6).width(Length::Fill),
                    ui::btn(p, ui::K::Out, if llm_on { "Configure" } else { "Connect" }, None, true).on_press(Msg::Tab("integrations".into())),
                ].spacing(12).align_y(Center).into(),
            );
            let val = |k: &str| s.set.values.get(k).cloned().unwrap_or_default();
            let chosen = |k: &str, d: &str| {
                let v = val(k);
                if v.is_empty() {
                    d.to_string()
                } else {
                    v
                }
            };
            let mk = |k: &'static str, l: &str, opts: &[&str], d: &str| -> El<'_> {
                column![
                    ui::label(l.to_string()).color(p.fg),
                    ui::pick(
                        opts.iter().map(|x| x.to_string()).collect::<Vec<_>>(),
                        Some(chosen(k, d)),
                        move |v: String| Msg::SetField(k.to_string(), v)
                    )
                    .width(Length::Fill),
                ]
                .spacing(8)
                .width(Length::Fill)
                .into()
            };
            let model_in = {
                let t = ui::input("Leave empty to use the provider default", &val("model"));
                column![
                    ui::label("Default AI model").color(p.fg),
                    if manage {
                        t.on_input(|v| Msg::SetField("model".into(), v))
                    } else {
                        t
                    }
                ]
                .spacing(8)
                .width(Length::Fill)
            };
            let limit_in = {
                let t = ui::input("No limit", &val("monthlyLimit"));
                column![
                    ui::label("Monthly token limit (optional)").color(p.fg),
                    if manage {
                        t.on_input(|v| Msg::SetField("monthlyLimit".into(), v))
                    } else {
                        t
                    }
                ]
                .spacing(8)
                .width(Length::Fill)
            };
            let use_co = s
                .set
                .values
                .get("useCompany")
                .map(|v| v != "false")
                .unwrap_or(true);
            let has_co = s.set.company_saved;
            let mut rs = column![].spacing(16).width(Length::Fill);
            if phone() {
                rs = rs
                    .push(model_in)
                    .push(mk(
                        "tone",
                        "Tone",
                        &["Professional", "Friendly", "Direct", "Formal"],
                        "Professional",
                    ))
                    .push(mk(
                        "length",
                        "Response length",
                        &["Short", "Medium", "Detailed"],
                        "Medium",
                    ))
                    .push(limit_in);
            } else {
                rs = rs
                    .push(
                        row![
                            El::from(model_in),
                            mk(
                                "tone",
                                "Tone",
                                &["Professional", "Friendly", "Direct", "Formal"],
                                "Professional"
                            ),
                            mk(
                                "length",
                                "Response length",
                                &["Short", "Medium", "Detailed"],
                                "Medium"
                            )
                        ]
                        .spacing(16),
                    )
                    .push(
                        row![
                            limit_in,
                            Space::new().width(Length::Fill),
                            Space::new().width(Length::Fill)
                        ]
                        .spacing(16),
                    );
            }
            rs = rs.push(
                iced::widget::checkbox(use_co)
                    .label("Use my saved Company Details as context for company-related research")
                    .on_toggle(|v| Msg::SetBool("useCompany".into(), v)),
            );
            if !has_co {
                rs = rs.push(
                    row![
                        ui::muted(p, "No Company Details are saved yet.", 12.0),
                        iced::widget::button(
                            ui::t("Open Company Details".to_string(), 12.0).color(p.c3)
                        )
                        .padding(0)
                        .style(iced::widget::button::text)
                        .on_press(Msg::Tab("company".into()))
                    ]
                    .spacing(4),
                );
            }
            if manage {
                rs = rs.push(ui::btn(p, ui::K::Pri, "Save", None, false).on_press(Msg::SetSave));
            }
            let resp = set_card(
                p,
                "AI response settings",
                "These are sent with every AI request.",
                rs.into(),
            );
            let capab = {
                let rows: [(&str, String); 4] = [
                    (
                        "Draft follow-up emails for sequence steps",
                        if llm_on {
                            "Available".into()
                        } else {
                            "Needs an AI provider".into()
                        },
                    ),
                    (
                        "Prepare meetings, summarize and suggest follow-ups",
                        if llm_on {
                            "Available".into()
                        } else {
                            "Needs an AI provider".into()
                        },
                    ),
                    (
                        "Research assistant for companies and competitors",
                        "Sample results only".into(),
                    ),
                    (
                        "Company-aware competitor research",
                        if has_co {
                            "Ready".into()
                        } else {
                            "Needs Company Details".into()
                        },
                    ),
                ];
                let mut c = column![th_row(
                    p,
                    vec![
                        ("Capability", Length::FillPortion(3)),
                        ("Status", Length::FillPortion(2))
                    ]
                )];
                for (n, st) in rows {
                    c = c
                        .push(
                            container(
                                row![
                                    container(ui::t(n.to_string(), 14.0).color(p.fg))
                                        .width(Length::FillPortion(3)),
                                    container(ui::badge(
                                        st.clone(),
                                        if st == "Available" || st == "Ready" {
                                            ui::BK::Ok
                                        } else {
                                            ui::BK::Mut
                                        }
                                    ))
                                    .width(Length::FillPortion(2))
                                ]
                                .spacing(12)
                                .align_y(Center),
                            )
                            .padding([12, 20]),
                        )
                        .push(ui::hline(|p| p.bd));
                }
                set_card(p, "Available AI capabilities", "", wide(c.into(), 520.0))
            };
            let mut pr = column![ui::muted(
                p,
                if custom {
                    "Now in use: a custom prompt"
                } else {
                    "Now in use: Built-in default prompt"
                },
                12.0
            )]
            .spacing(10);
            let mut bt = row![ui::btn(p, ui::K::Pri, "View Prompt", None, false)
                .on_press(Msg::OpenPrompt(Some(false)))]
            .spacing(8);
            if can(s, "assistant", "manage") {
                bt = bt.push(
                    ui::btn(p, ui::K::Out, "Edit prompt", None, false)
                        .on_press(Msg::OpenPrompt(Some(true))),
                );
            }
            pr = pr.push(bt);
            let prompt = set_card(
                p,
                "Default system prompt",
                "The built-in instructions the AI Assistant follows. They are stored separately from your messages and conversation history.",
                pr.into(),
            );
            // chat
            let x = &s.extra;
            let mut ch = column![].spacing(8);
            if x.chat.is_empty() {
                ch = ch.push(ui::muted(p, "No messages yet.", 14.0));
            }
            for m in &x.chat {
                let me = sv(&m["role"]) == "user";
                let bubble = container(ui::t(sv(&m["content"]), 14.0).color(if me {
                    iced::Color::WHITE
                } else {
                    p.fg
                }))
                .padding([8, 12])
                .max_width(520)
                .style(move |_: &Theme| container::Style {
                    background: Some(iced::Background::Color(if me { p.pri } else { p.mutc })),
                    border: iced::border::rounded(10),
                    ..Default::default()
                });
                ch = ch.push(if me {
                    row![Space::new().width(Length::Fill), bubble]
                } else {
                    row![bubble, Space::new().width(Length::Fill)]
                });
            }
            ch = ch.push(
                row![
                    ui::input("Write a message", &x.chat_in)
                        .on_input(Msg::ChatIn)
                        .on_submit(Msg::ChatSend)
                        .width(Length::Fill),
                    ui::btn(
                        p,
                        ui::K::Pri,
                        if x.busy { "Waiting..." } else { "Send" },
                        Some("send"),
                        false
                    )
                    .on_press_maybe((!x.busy).then_some(Msg::ChatSend)),
                    ui::btn(p, ui::K::Out, "Clear", None, false).on_press(Msg::ChatClear),
                ]
                .spacing(8),
            );
            let chat = set_card(
                p,
                "Chat with the assistant",
                "Ask for help with your records.",
                ch.into(),
            );
            column![provider, resp, prompt, capab, chat]
                .spacing(16)
                .into()
        }
        "usage" => {
            let kp = kpis(
                p,
                vec![
                    (
                        "Input tokens (30 days)",
                        sv(&s.set.usage["last30"]["input"]),
                        "chart",
                    ),
                    (
                        "Output tokens (30 days)",
                        sv(&s.set.usage["last30"]["output"]),
                        "sparkle",
                    ),
                ],
            );
            let mut c = column![
                head(p, "Recent requests", "Latest assistant calls.", vec![]),
                ui::hline(|p| p.bd),
                th_row(
                    p,
                    vec![
                        ("When", Length::FillPortion(3)),
                        ("Model", Length::FillPortion(3)),
                        ("Input", Length::FillPortion(1)),
                        ("Output", Length::FillPortion(1))
                    ]
                ),
            ];
            for r in s.set.usage["rows"].as_array().cloned().unwrap_or_default() {
                c = c
                    .push(
                        container(
                            row![
                                container(ui::t(sv(&r["at"]), 14.0).color(p.fg))
                                    .width(Length::FillPortion(3)),
                                container(ui::t(sv(&r["model"]), 14.0).color(p.fg))
                                    .width(Length::FillPortion(3)),
                                container(ui::t(sv(&r["input"]), 14.0).color(p.fg))
                                    .width(Length::FillPortion(1)),
                                container(ui::t(sv(&r["output"]), 14.0).color(p.fg))
                                    .width(Length::FillPortion(1)),
                            ]
                            .spacing(12),
                        )
                        .padding([12, 20]),
                    )
                    .push(ui::hline(|p| p.bd));
            }
            if s.set.usage["rows"]
                .as_array()
                .map(|a| a.is_empty())
                .unwrap_or(true)
            {
                column![
                    note_box(p, "", "No AI usage has been recorded. Usage appears here only when a connected AI provider reports tokens for a request made from this app. Nothing on this page is estimated or invented."),
                    set_card(p, "Usage limit", "Set the monthly limit in AI Assistant settings.", ui::muted(p, "Usage limits are enforced for requests made from this app once a provider is connected.", 14.0).into()),
                ].spacing(16).into()
            } else {
                column![kp, card(wide(c.into(), 640.0))].spacing(16).into()
            }
        }
        "roles" => {
            let mut c = column![
                head(p, "Roles", "Built-in roles cannot be removed.", vec![]),
                ui::hline(|p| p.bd),
                th_row(
                    p,
                    vec![
                        ("Role", Length::FillPortion(3)),
                        ("Type", Length::FillPortion(2)),
                        ("Users", Length::FillPortion(1)),
                        ("Actions", Length::Fixed(110.0))
                    ]
                ),
            ];
            for r in s.set.roles["roles"].as_array().cloned().unwrap_or_default() {
                let rid = sv(&r["id"]);
                let builtin = r["builtin"] == true;
                let mut act = row![].width(110);
                if !builtin && manage {
                    act = act.push(
                        ui::btn(p, ui::K::Des, "Delete", Some("trash"), true)
                            .on_press(Msg::RoleDel(rid)),
                    );
                }
                c = c
                    .push(
                        container(
                            row![
                                container(ui::tm(sv(&r["name"]), 14.0).color(p.fg))
                                    .width(Length::FillPortion(3)),
                                container(ui::badge(
                                    if builtin {
                                        "Built in".into()
                                    } else {
                                        "Custom".into()
                                    },
                                    ui::BK::Mut
                                ))
                                .width(Length::FillPortion(2)),
                                container(ui::t(sv(&r["users"]), 14.0).color(p.fg))
                                    .width(Length::FillPortion(1)),
                                act,
                            ]
                            .spacing(12)
                            .align_y(Center),
                        )
                        .padding([14, 20]),
                    )
                    .push(ui::hline(|p| p.bd));
            }
            let mut out = column![card(wide(c.into(), 640.0))].spacing(16);
            if manage {
                out = out.push(set_card(
                    p,
                    "Create role",
                    "Set what the role can do on the Permissions tab.",
                    row![
                        ui::input("New role name", &s.set.new_role)
                            .on_input(Msg::NewRole)
                            .width(Length::Fill),
                        ui::btn(p, ui::K::Pri, "Create role", Some("plus"), false)
                            .on_press(Msg::RoleAdd),
                    ]
                    .spacing(8)
                    .into(),
                ));
            }
            out.into()
        }
        "perms" => {
            let mut out = column![].spacing(16);
            let all: Vec<Value> = s.set.roles["roles"].as_array().cloned().unwrap_or_default();
            let names: Vec<String> = all.iter().map(|r| sv(&r["name"])).collect();
            let sel = if names.contains(&s.set.perm_role) {
                s.set.perm_role.clone()
            } else {
                names.first().cloned().unwrap_or_default()
            };
            out = out.push(set_card(
                p,
                "Permissions",
                "Choose a role, then tick what it may do. Custom roles are saved with Save permissions.",
                column![ui::label("Role").color(p.fg), ui::pick(names, Some(sel.clone()), Msg::PermRole).width(Length::Fixed(260.0))].spacing(8).into(),
            ));
            for r in all.into_iter().filter(|r| sv(&r["name"]) == sel) {
                let rid = sv(&r["id"]);
                let builtin = r["builtin"] == true;
                let mut hd = row![Space::new().width(Length::FillPortion(3))].spacing(4);
                for (_, l) in shared::perms::PERM_ACT {
                    hd = hd.push(
                        container(ui::tm(*l, 12.0).color(p.mfg))
                            .width(Length::FillPortion(1))
                            .center_x(Length::FillPortion(1)),
                    );
                }
                let mut m = column![hd].spacing(0);
                for (res, label) in shared::perms::PERM_RES {
                    let mut rr =
                        row![container(ui::t(*label, 14.0).color(p.fg))
                            .width(Length::FillPortion(3))]
                        .align_y(Center);
                    for (act, _) in shared::perms::PERM_ACT {
                        let on = r["perms"][*res]
                            .as_array()
                            .map(|a| a.iter().any(|x| x.as_str() == Some(act)))
                            .unwrap_or(false);
                        let (rid2, res2, act2) = (rid.clone(), res.to_string(), act.to_string());
                        let cb = ui::check(on);
                        rr = rr.push(
                            container(if builtin || !manage {
                                cb
                            } else {
                                cb.on_toggle(move |v| {
                                    Msg::PermToggle(rid2.clone(), res2.clone(), act2.clone(), v)
                                })
                            })
                            .width(Length::FillPortion(1))
                            .center_x(Length::FillPortion(1)),
                        );
                    }
                    m = m
                        .push(ui::hline(|p| p.bd))
                        .push(container(rr).padding([8, 0]));
                }
                if !builtin && manage {
                    m = m.push(Space::new().height(12)).push(
                        row![
                            ui::btn(p, ui::K::Pri, "Save permissions", None, false)
                                .on_press(Msg::RoleSave(rid.clone())),
                            ui::btn(p, ui::K::Out, "Delete role", Some("trash"), false)
                                .on_press(Msg::RoleDel(rid)),
                        ]
                        .spacing(8),
                    );
                }
                out = out.push(set_card(
                    p,
                    &sv(&r["name"]),
                    &format!(
                        "{} users{}",
                        sv(&r["users"]),
                        if builtin {
                            " · built in, cannot be changed"
                        } else {
                            ""
                        }
                    ),
                    wide(m.into(), 520.0),
                ));
            }
            out.into()
        }
        "notif" => {
            const EV: [(&str, &str); 10] = [
                ("replies", "New prospect replies"),
                ("email", "Email activity"),
                ("calls", "Completed calls"),
                ("meetings", "Upcoming meetings"),
                ("meetchg", "Meeting changes"),
                ("followups", "Follow-up reminders"),
                ("overdue", "Overdue tasks"),
                ("sequences", "Sequence activity"),
                ("contracts", "Contract updates"),
                ("system", "System notifications"),
            ];
            let mut c = column![th_row(
                p,
                vec![
                    ("Event", Length::FillPortion(4)),
                    ("In-app", Length::FillPortion(1)),
                    ("Email", Length::FillPortion(1))
                ]
            )];
            for (k, l) in EV {
                let (ka, ke) = (format!("{k}_app"), format!("{k}_email"));
                // in-app defaults to on, email to off, as in the reference
                let on_a = s.set.values.get(&ka).map(|v| v != "false").unwrap_or(true);
                let on_e = s.set.values.get(&ke).map(|v| v == "true").unwrap_or(false);
                c = c.push(ui::hline(|p| p.bd)).push(
                    container(
                        row![
                            container(ui::t(l, 14.0).color(p.fg)).width(Length::FillPortion(4)),
                            container(
                                ui::check(on_a).on_toggle(move |v| Msg::SetBool(ka.clone(), v))
                            )
                            .width(Length::FillPortion(1)),
                            container(
                                ui::check(on_e).on_toggle(move |v| Msg::SetBool(ke.clone(), v))
                            )
                            .width(Length::FillPortion(1)),
                        ]
                        .align_y(Center),
                    )
                    .padding([14, 20]),
                );
            }
            c = c.push(Space::new().height(12)).push(
                container(ui::btn(p, ui::K::Pri, "Save", None, false).on_press(Msg::SetSave))
                    .padding([0, 20]),
            );
            let body = set_card(
                p,
                "Notifications",
                "Choose how you want to be told about each event.",
                wide(c.into(), 320.0),
            );
            if disconnected(s, "email") {
                column![note_box(p, "", "No email provider is connected. Email notifications are saved as a preference and will start when a provider is connected."), body].spacing(16).into()
            } else {
                body
            }
        }
        _ => return None,
    })
}
