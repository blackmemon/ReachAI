//! The one table of pages (resources) and their columns. Column labels are the exact
//! labels of the ReachAI artifact. The server, the CLI and the frontend all read this table.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ColKind {
    Text,
    Long,
    Number,
    Date,
    Time,
    Email,
    Phone,
    Url,
    Select,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Column {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: ColKind,
    pub options: &'static [&'static str],
    pub required: bool,
    /// shown in the table by default (false = extra field, shown on the record and in "all fields")
    pub table: bool,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Resource {
    pub key: &'static str,
    pub label: &'static str,
    pub one: &'static str,
    /// permission resource (see perms.rs)
    pub perm: &'static str,
    pub cols: &'static [Column],
    /// import allowed (People and Companies only)
    pub import: bool,
    /// column keys used for duplicate detection on import
    pub dup: &'static [&'static str],
}

const fn c(key: &'static str, label: &'static str, kind: ColKind, required: bool) -> Column {
    Column {
        key,
        label,
        kind,
        options: &[],
        required,
        table: true,
    }
}
const fn x(key: &'static str, label: &'static str, kind: ColKind) -> Column {
    Column {
        key,
        label,
        kind,
        options: &[],
        required: false,
        table: false,
    }
}
const fn s(
    key: &'static str,
    label: &'static str,
    options: &'static [&'static str],
    required: bool,
) -> Column {
    Column {
        key,
        label,
        kind: ColKind::Select,
        options,
        required,
        table: true,
    }
}

const fn xs(
    key: &'static str,
    label: &'static str,
    options: &'static [&'static str],
) -> Column {
    Column {
        key,
        label,
        kind: ColKind::Select,
        options,
        required: false,
        table: false,
    }
}

use ColKind::*;

pub const SIZES: &[&str] = &["1-10", "11-50", "51-200", "201-500", "501-1000", "1000+"];
const THREAT: &[&str] = &["Low", "Medium", "High"];
const PRIORITY: &[&str] = &["High", "Medium", "Low"];
const TASK_ST: &[&str] = &["Open", "In progress", "Done"];
const GENERIC_ST: &[&str] = &["Active", "Paused", "Draft", "Completed", "Archived"];
const PERSON_ST: &[&str] = &[
    "Active",
    "Replied",
    "Meeting booked",
    "Not interested",
    "Do not contact",
];
const MAIL_ST: &[&str] = &["Draft", "Scheduled", "Sent", "Replied", "Failed"];
const MEET_ST: &[&str] = &["Scheduled", "Held", "Cancelled", "No-show"];
const DIR: &[&str] = &["Outbound", "Inbound"];
const OUTCOME: &[&str] = &[
    "Interested",
    "Not Interested",
    "No Answer",
    "Busy",
    "Wrong Number",
    "Voicemail",
    "Meeting Booked",
    "Follow-up Required",
];
const CHANNEL: &[&str] = &["Email", "Phone", "Text", "Chat"];
const CONTRACT_T: &[&str] = &["Fixed price", "Hourly"];
const CONTRACT_ST: &[&str] = &[
    "Proposal",
    "Offer sent",
    "Offer review",
    "Accepted",
    "Rejected",
    "Active",
    "Completed",
    "Closed",
];

macro_rules! cols { ($($e:expr),* $(,)?) => { &[$($e),*] }; }

pub const RESOURCES: &[Resource] = &[
    Resource {
        key: "tasks",
        label: "Tasks",
        one: "task",
        perm: "followups",
        import: false,
        dup: &[],
        cols: cols![
            c("task", "Task", Text, true),
            c("type", "Type", Text, false),
            c("contact", "Contact", Text, false),
            c("owner", "Assigned to", Text, false),
            s("priority", "Priority", PRIORITY, false),
            c("due", "Due", Text, false),
            s("status", "Status", TASK_ST, false),
            c("company", "Company", Text, false),
            c("created_by", "Created by", Text, false)
        ],
    },
    Resource {
        key: "people",
        label: "People",
        one: "person",
        perm: "people",
        import: true,
        dup: &["email", "phone_number"],
        cols: cols![
            c("name", "Name", Text, true),
            c("company", "Company", Text, false),
            c("industry", "Industry", Text, false),
            c("job_title", "Job Title", Text, false),
            c("phone_number", "Phone Number", Phone, false),
            c("email", "Email", Email, false),
            c("links", "Links", Text, false),
            c("website", "Website", Url, false),
            c("location", "Location", Text, false),
            s("status", "Status", PERSON_ST, false)
        ],
    },
    Resource {
        key: "companies",
        label: "Companies",
        one: "company",
        perm: "companies",
        import: true,
        dup: &["company", "website"],
        cols: cols![
            c("company", "Company", Text, true),
            c("industry", "Industry", Text, false),
            s("company_size", "Company Size", SIZES, false),
            c("phone_number", "Phone Number", Phone, false),
            c("email", "Email", Email, false),
            c("website", "Website", Url, false),
            c("location", "Location", Text, false),
            x("people", "People", Number),
            s("status", "Status", GENERIC_ST, false)
        ],
    },
    Resource {
        key: "lists",
        label: "Lists",
        one: "list",
        perm: "lists",
        import: false,
        dup: &[],
        cols: cols![
            c("list", "List name", Text, true),
            c("contacts", "Records", Number, false),
            c("campaign", "Campaign", Text, false),
            c("industry", "Industry", Text, false),
            c("location", "Location", Text, false),
            c("market", "Market", Text, false),
            c("access", "Your access", Text, false),
            c("shared", "Shared", Text, false),
            c("updated", "Updated", Date, false),
            x("description", "Description", Long),
            xs("type", "Type", &["Companies", "Contacts"]),
            xs("status", "Status", GENERIC_ST)
        ],
    },
    Resource {
        key: "enrichment",
        label: "Enrichment",
        one: "record",
        perm: "research",
        import: false,
        dup: &[],
        cols: cols![
            c("record", "Name", Text, true),
            c("company", "Company", Text, false),
            c("job_title", "Job Title", Text, false),
            c("missing", "Missing field", Text, false),
            c("fields_found", "Fields found", Number, false),
            x("industry", "Industry", Text),
            x("location", "Location", Text),
            x("source", "Source", Text),
            x("last_run", "Last run", Date),
            xs("kind", "Kind", &["People", "Companies"]),
            xs("status", "Status", GENERIC_ST)
        ],
    },
    Resource {
        key: "emails",
        label: "Emails",
        one: "email",
        perm: "emails",
        import: false,
        dup: &[],
        cols: cols![
            c("to", "To", Email, true),
            c("subject", "Subject", Text, true),
            c("message", "Message", Long, false),
            c("campaign", "Campaign", Text, false),
            c("date", "Date", Date, false),
            s("status", "Status", MAIL_ST, false)
        ],
    },
    Resource {
        key: "templates",
        label: "Templates",
        one: "template",
        perm: "templates",
        import: false,
        dup: &[],
        cols: cols![
            c("template", "Template", Text, true),
            c("category", "Category", Text, false),
            c("subject", "Subject", Text, false),
            c("used_in", "Used in sequences", Number, false),
            c("updated", "Updated", Date, false),
            s("status", "Status", GENERIC_ST, false)
        ],
    },
    Resource {
        key: "sequences",
        label: "Sequences",
        one: "sequence",
        perm: "sequences",
        import: false,
        dup: &[],
        cols: cols![
            c("sequence", "Sequence", Text, true),
            c("steps", "Steps", Number, false),
            c("enrolled", "Enrolled", Number, false),
            c("active", "Active", Number, false),
            c("replied", "Replied", Number, false),
            s("status", "Status", GENERIC_ST, false),
            c("reply_rate", "Reply rate", Text, false),
            x("note", "Note", Long)
        ],
    },
    Resource {
        key: "domains",
        label: "Domain Health",
        one: "domain",
        perm: "sequences",
        import: false,
        dup: &[],
        cols: cols![
            c("domain", "Domain", Text, true),
            c("spf", "SPF", Text, false),
            c("dkim", "DKIM", Text, false),
            c("reputation", "Reputation", Text, false),
            s("status", "Status", GENERIC_ST, false)
        ],
    },
    Resource {
        key: "calls",
        label: "Calls",
        one: "call",
        perm: "calls",
        import: false,
        dup: &[],
        cols: cols![
            c("contact", "Contact", Text, true),
            s("direction", "Direction", DIR, false),
            c("duration", "Duration", Text, false),
            c("date", "Date", Date, false),
            s("outcome", "Outcome", OUTCOME, false)
        ],
    },
    Resource {
        key: "conversations",
        label: "Conversations",
        one: "conversation",
        perm: "conversations",
        import: false,
        dup: &[],
        cols: cols![
            c("contact", "Contact", Text, true),
            c("company", "Company", Text, false),
            s("channel", "Channel", CHANNEL, false),
            s("status", "Status", GENERIC_ST, false)
        ],
    },
    Resource {
        key: "meetings",
        label: "Meetings",
        one: "meeting",
        perm: "meetings",
        import: false,
        dup: &[],
        cols: cols![
            c("meeting", "Meeting", Text, true),
            c("with", "With", Text, true),
            c("date", "Date", Date, false),
            c("time", "Time", Time, false),
            c("length", "Length", Text, false),
            s("status", "Status", MEET_ST, false),
            c("host", "Host", Text, false),
            c("calendar", "Calendar", Text, false)
        ],
    },
    Resource {
        key: "contracts",
        label: "Contracts",
        one: "contract",
        perm: "contracts",
        import: false,
        dup: &[],
        cols: cols![
            c("contract", "Contract", Text, true),
            c("client", "Client", Text, false),
            c("person", "Person", Text, false),
            s("type", "Type", CONTRACT_T, false),
            s("status", "Status", CONTRACT_ST, false),
            c("value", "Value", Number, false),
            c("start", "Start", Date, false),
            c("end", "End", Date, false)
        ],
    },
    Resource {
        key: "followups",
        label: "Follow-ups",
        one: "follow-up",
        perm: "followups",
        import: false,
        dup: &[],
        cols: cols![
            c("contact", "Contact", Text, true),
            c("company", "Company", Text, false),
            c("sequence", "Sequence", Text, false),
            c("current_step", "Current step", Text, false),
            s("status", "Status", GENERIC_ST, false),
            c("next_action", "Next action", Text, false),
            c("engagement", "Engagement", Text, false),
            c("replied", "Replied", Text, false),
            c("last_activity", "Last activity", Date, false)
        ],
    },
    Resource {
        key: "campaigns",
        label: "All Campaigns",
        one: "campaign",
        perm: "sequences",
        import: false,
        dup: &[],
        cols: cols![
            c("campaign", "Campaign", Text, true),
            c("audience", "Audience", Text, false),
            c("sent", "Sent", Number, false),
            c("replies", "Replies", Number, false),
            s("status", "Status", GENERIC_ST, false),
            x("note", "Note", Text)
        ],
    },
    Resource {
        key: "schedule",
        label: "Schedule",
        one: "schedule",
        perm: "sequences",
        import: false,
        dup: &[],
        cols: cols![
            c("campaign", "Campaign", Text, true),
            c("start_date", "Start date", Date, false),
            c("time", "Time", Time, false),
            c("time_zone", "Time zone", Text, false),
            s("status", "Status", GENERIC_ST, false),
            x("note", "Note", Text)
        ],
    },
    Resource {
        key: "reports",
        label: "Reports",
        one: "report",
        perm: "research",
        import: false,
        dup: &[],
        cols: cols![
            c("report", "Report", Text, true),
            c("type", "Type", Text, false),
            c("period", "Period", Text, false),
            c("created", "Created", Date, false),
            s("status", "Status", GENERIC_ST, false),
            x("note", "Note", Text)
        ],
    },
    Resource {
        key: "r_ai",
        label: "ReachAI research",
        one: "company",
        perm: "research",
        import: false,
        dup: &[],
        cols: cols![
            c("company", "Company", Text, true),
            c("industry", "Industry", Text, false),
            s("company_size", "Size", SIZES, false),
            c("location", "Location", Text, false),
            c("website", "Website", Url, false),
            c("email", "Email", Email, false),
            c("phone", "Phone", Phone, false),
            c("contacts", "Contacts", Number, false),
            c("progress", "Progress", Number, false),
            s("status", "Status", GENERIC_ST, false),
            x("keywords", "Keywords", Text)
        ],
    },
    Resource {
        key: "r_ai_contacts",
        label: "Research contacts",
        one: "contact",
        perm: "research",
        import: false,
        dup: &[],
        cols: cols![
            c("name", "Name", Text, true),
            c("job_title", "Job Title", Text, false),
            c("company", "Company", Text, false),
            c("email", "Email", Email, false),
            c("phone_number", "Phone Number", Phone, false),
            c("location", "Location", Text, false),
            s("status", "Status", GENERIC_ST, false)
        ],
    },
    Resource {
        key: "r_ai_lists",
        label: "Research lists",
        one: "list",
        perm: "research",
        import: false,
        dup: &[],
        cols: cols![
            c("list", "List", Text, true),
            s("type", "Type", &["Companies", "Contacts"], false),
            s("status", "Status", GENERIC_ST, false)
        ],
    },
    Resource {
        key: "r_comp",
        label: "Competitors",
        one: "competitor",
        perm: "competitors",
        import: false,
        dup: &[],
        cols: cols![
            c("competitor", "Competitor", Text, true),
            c("industry", "Industry", Text, false),
            c("website", "Website", Url, false),
            c("location", "Location", Text, false),
            s("company_size", "Size", SIZES, false),
            c("target_market", "Target Market", Text, false),
            s("threat_level", "Threat Level", THREAT, false),
            s("status", "Status", GENERIC_ST, false),
            x("products", "Products and services", Long),
            x("positioning", "Positioning", Long),
            x("strengths", "Strengths", Long),
            x("weaknesses", "Weaknesses", Long),
            x("opportunities", "Opportunities", Long),
            x("pricing", "Pricing", Long)
        ],
    },
    Resource {
        key: "r_comp_lists",
        label: "Competitor lists",
        one: "list",
        perm: "competitors",
        import: false,
        dup: &[],
        cols: cols![
            c("list", "List", Text, true),
            c("focus", "Focus", Text, false),
            s("status", "Status", GENERIC_ST, false)
        ],
    },
    Resource {
        key: "r_data",
        label: "Data Collections",
        one: "collection",
        perm: "research",
        import: false,
        dup: &[],
        cols: cols![
            c("collection", "Collection", Text, true),
            c("source", "Source", Text, true),
            c("records", "Records", Number, false),
            c("created", "Created", Date, false),
            c("complete", "Complete", Text, false),
            s("status", "Status", GENERIC_ST, false)
        ],
    },
];

pub fn resource(key: &str) -> Option<&'static Resource> {
    RESOURCES.iter().find(|r| r.key == key)
}

impl Resource {
    pub fn col(&self, key: &str) -> Option<&'static Column> {
        self.cols.iter().find(|c| c.key == key)
    }
    /// The column shown as the clickable first column (the "name").
    pub fn name_col(&self) -> &'static Column {
        &self.cols[0]
    }
    pub fn table_cols(&self) -> impl Iterator<Item = &'static Column> + '_ {
        self.cols.iter().filter(|c| c.table)
    }
}

/// Sidebar groups, in the order of the artifact.
pub const NAV: &[(&str, &[(&str, &str)])] = &[
    (
        "Overview",
        &[("dashboard", "Dashboard"), ("tasks", "Tasks")],
    ),
    (
        "Contacts",
        &[
            ("people", "People"),
            ("companies", "Companies"),
            ("lists", "Lists"),
            ("enrichment", "Enrichment"),
        ],
    ),
    (
        "Outreach",
        &[
            ("emails", "Emails"),
            ("templates", "Templates"),
            ("sequences", "Sequences"),
            ("domains", "Domain Health"),
            ("calls", "Calls"),
        ],
    ),
    (
        "Sales",
        &[
            ("conversations", "Conversations"),
            ("meetings", "Meetings"),
            ("contracts", "Contracts"),
            ("followups", "Follow-ups"),
        ],
    ),
    ("Research", &[("research", "Research")]),
    (
        "Campaigns",
        &[("campaigns", "All Campaigns"), ("schedule", "Schedule")],
    ),
    (
        "Administration",
        &[
            ("reports", "Reports"),
            ("settings", "Settings"),
            ("help", "Help"),
        ],
    ),
];

/// Research page tabs: (tab label, resource key)
pub const RESEARCH_TABS: &[(&str, &str)] = &[
    ("ReachAI", "r_ai"),
    ("Competitors", "r_comp"),
    ("Data Collections", "r_data"),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_resource_has_a_name_column_and_unique_keys() {
        for r in RESOURCES {
            assert!(!r.cols.is_empty(), "{}", r.key);
            let mut seen = std::collections::HashSet::new();
            for col in r.cols {
                assert!(seen.insert(col.key), "dup col {} in {}", col.key, r.key);
            }
            for d in r.dup {
                assert!(r.col(d).is_some());
            }
        }
        assert_eq!(RESOURCES.iter().filter(|r| r.import).count(), 2);
    }
}
