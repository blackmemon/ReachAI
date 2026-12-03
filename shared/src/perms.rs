//! Roles and permissions. Resources and actions are those of the artifact's Permissions tab.

use std::collections::BTreeMap;

pub type PermMap = BTreeMap<String, Vec<String>>;

pub const PERM_RES: &[(&str, &str)] = &[
    ("people", "People"),
    ("companies", "Companies"),
    ("emails", "Emails"),
    ("calls", "Calls"),
    ("conversations", "Conversations"),
    ("meetings", "Meetings"),
    ("followups", "Follow-ups"),
    ("sequences", "Sequences"),
    ("templates", "Templates"),
    ("lists", "Lists"),
    ("research", "Research"),
    ("competitors", "Competitors"),
    ("contracts", "Contracts"),
    ("assistant", "AI Assistant"),
    ("settings", "Settings"),
];
pub const PERM_ACT: &[(&str, &str)] = &[
    ("view", "View"),
    ("create", "Create"),
    ("edit", "Edit"),
    ("delete", "Delete"),
    ("export", "Export"),
    ("manage", "Manage"),
];

pub fn all() -> PermMap {
    PERM_RES
        .iter()
        .map(|(r, _)| {
            (
                r.to_string(),
                PERM_ACT.iter().map(|(a, _)| a.to_string()).collect(),
            )
        })
        .collect()
}

pub fn some(acts: &[&str], skip: &[&str]) -> PermMap {
    PERM_RES
        .iter()
        .map(|(r, _)| {
            let v = if skip.contains(r) {
                vec![]
            } else {
                acts.iter().map(|a| a.to_string()).collect()
            };
            (r.to_string(), v)
        })
        .collect()
}

/// Built-in roles of the artifact: Owner, Admin, Member, Viewer.
pub fn builtin_roles() -> Vec<(&'static str, PermMap)> {
    vec![
        ("Owner", all()),
        ("Admin", all()),
        (
            "Member",
            some(&["view", "create", "edit", "export"], &["settings"]),
        ),
        ("Viewer", some(&["view"], &["settings"])),
    ]
}

pub fn allows(p: &PermMap, resource: &str, action: &str) -> bool {
    p.get(resource)
        .map(|v| v.iter().any(|a| a == action))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn member_cannot_touch_settings_or_delete() {
        let m = &builtin_roles()[2].1;
        assert!(allows(m, "people", "export"));
        assert!(!allows(m, "people", "delete"));
        assert!(!allows(m, "settings", "view"));
        assert!(!allows(&builtin_roles()[3].1, "people", "create"));
    }
}
