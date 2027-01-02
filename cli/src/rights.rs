//! WHAT A vift COMMAND NEEDS — the access check's card (ao-clap
//! `command_spec::access`): one permission per operation, the same on the
//! CLI, REST and the GUI (architecture.md "Rights"). The vocabulary is the
//! members' (vvft, vcft): read, operate, change, configure.
//!
//! | operations | permission |
//! |---|---|
//! | list, show (also pools: an account sees its organisation's only), check, inventory, capacity, events, search, advise, report, members, info, docs, config, get | read |
//! | drain host, undrain host, balance hosts, watch events | operate |
//! | create placement-rule, delete placement-rule, set policy, delete policy, apply workloads (its calls are the members', each checked there again); create vm, create container are handed to the member, which checks its own command | change |
//! | add host, update host, remove host, onboard host, retire host, define estate, delete estate, create pool, update pool, delete pool | configure |
//!
//! FOUR EYES (an approval by a second person, `--approval <id>`): emptying,
//! retiring or balancing hosts of which one is labelled env=prod, with the
//! add-on vift.enterprise ([`crate::needs_approval`]).
//!
//! Whose hosts, platforms and labels a grant reaches is the access check's:
//! it is handed the call's own parameters (`--name`, `--host`, `--label`).

/// The permissions a vift command may need.
pub const PERMISSIONS: &[&str] = &["read", "operate", "change", "configure"];

/// The words that begin a command (the others are objects).
const ACTIONS: &[&str] = &[
    "list", "show", "check", "inventory", "capacity", "events", "search", "advise", "report", "members", "info", "docs", "config", "get", "help", "drain", "undrain", "balance", "watch", "create", "delete", "set", "add", "update", "remove", "onboard", "retire",
    "define", "apply", "reserve", "confirm", "release",
];

/// A call's words with the action first: `host add` is `add host`.
pub fn action_first(words: &[String]) -> (String, String) {
    let a = words.first().map(String::as_str).unwrap_or("");
    let b = words.get(1).map(String::as_str).unwrap_or("");
    // `events` is a command of its own and the object of `watch events`
    if (!ACTIONS.contains(&a) || (a, b) == ("events", "watch")) && ACTIONS.contains(&b) {
        (b.to_string(), a.to_string())
    } else {
        (a.to_string(), b.to_string())
    }
}

/// The permission an operation needs (its action and its object).
pub fn permission(action: &str, object: &str) -> &'static str {
    match action {
        "list" | "show" | "check" | "inventory" | "capacity" | "events" | "search" | "advise" | "report" | "members" | "info" | "docs" | "config" | "get" | "help" | "" => "read",
        "drain" | "undrain" | "balance" | "watch" => "operate",
        "add" | "update" | "remove" | "onboard" | "retire" | "define" => "configure",
        "delete" if object.trim_end_matches('s') == "estate" => "configure",
        "create" | "delete" if object == "pool" => "configure",
        _ => "change",
    }
}

/// The card the access check reads for a call: `permission:` and `four-eyes:`.
pub fn card(words: &[String], four_eyes: bool) -> String {
    let (action, object) = action_first(words);
    format!("permission: {}\nfour-eyes: {four_eyes}\n", permission(&action, &object))
}

/// Every command of the CLI spec says the permission it asks
/// (`permission:`): the specification declares what this table decides, so
/// the router, REST and the GUI name it before a call. `create vm` and
/// `create container` declare none: the member that makes the workload asks
/// for its own command, with the call's own parameters.
pub fn declare(top: &mut std::collections::BTreeMap<String, command_spec::CommandNode>) {
    for (word, node) in top.iter_mut() {
        if node.subcommands.is_empty() {
            node.permission = Some(permission(word, "").into());
        }
        for (object, sub) in node.subcommands.iter_mut() {
            if word == "create" && matches!(object.as_str(), "vm" | "container") {
                continue;
            }
            sub.permission = Some(permission(word, object).into());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vift_lib_core::surface::FAMILY;

    fn v(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    // tests: check
    #[test]
    fn each_operation_needs_its_permission() {
        for (call, want) in [
            ("list hosts", "read"),
            ("show platform", "read"),
            ("check host", "read"),
            ("check placement", "read"),
            ("inventory", "read"),
            ("capacity", "read"),
            ("events", "read"),
            ("search estates", "read"),
            ("advise placement", "read"),
            ("report estates", "read"),
            ("drain host", "operate"),
            ("undrain host", "operate"),
            ("balance hosts", "operate"),
            ("watch events", "operate"),
            ("create vm", "change"),
            ("create container", "change"),
            ("create placement-rule", "change"),
            ("delete placement-rule", "change"),
            ("set policy", "change"),
            ("add host", "configure"),
            ("update host", "configure"),
            ("remove host", "configure"),
            ("onboard host", "configure"),
            ("apply workloads", "change"),
            ("retire host", "configure"),
            ("define estate", "configure"),
            ("delete estate", "configure"),
            ("create pool", "configure"),
            ("update pool", "configure"),
            ("delete pool", "configure"),
            ("list pools", "read"),
            ("show pool", "read"),
            ("check pools", "read"),
            ("reserve share", "change"),
            ("confirm share", "change"),
            ("release share", "change"),
        ] {
            let w = v(&call.split(' ').collect::<Vec<_>>());
            let (a, o) = action_first(&w);
            assert_eq!(permission(&a, &o), want, "{call}");
        }
    }

    // tests: check
    #[test]
    fn every_command_of_the_table_has_a_permission_of_the_vocabulary() {
        for (path, _) in vift_lib_core::leaves(&FAMILY) {
            let w = v(&path.split(' ').collect::<Vec<_>>());
            let (a, o) = action_first(&w);
            assert!(ACTIONS.contains(&a.as_str()), "{path}: its action is not in the table of rights.rs — say what it needs");
            assert!(PERMISSIONS.contains(&permission(&a, &o)), "{path}");
        }
    }

    // tests: check
    #[test]
    fn the_other_syntax_order_needs_the_same() {
        assert_eq!(action_first(&v(&["host", "add"])), ("add".to_string(), "host".to_string()));
        assert_eq!(action_first(&v(&["hosts", "list"])), ("list".to_string(), "hosts".to_string()));
        assert_eq!(action_first(&v(&["events", "watch"])), ("watch".to_string(), "events".to_string()));
        assert_eq!(action_first(&v(&["events"])), ("events".to_string(), String::new()));
        assert_eq!(card(&v(&["estate", "delete"]), false), "permission: configure\nfour-eyes: false\n");
        assert_eq!(card(&v(&["drain", "host"]), true), "permission: operate\nfour-eyes: true\n");
        assert_eq!(card(&v(&[]), false), "permission: read\nfour-eyes: false\n");
    }
}
