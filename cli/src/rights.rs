//! WHAT A vift COMMAND NEEDS — the access check's card (ao-clap
//! `command_spec::access`): one permission per operation, the same on the
//! CLI, REST and the GUI (architecture.md "Rights").
//!
//! | operations | permission |
//! |---|---|
//! | list, show, check, inventory, capacity, events, search, report, advise, members, info, docs, config | read |
//! | drain host, undrain host, retire host | operate |
//! | add host, update host, remove host, define estate, delete estate | configure |
//! | create vm, create container | change — and the member's own check: the call is handed to vvft or vcft |
//!
//! The scope of a check is the family (`ao:vift`): a grant narrowed to one
//! host or one label is not read from the call.

/// The permission an operation (its verb-first path) needs.
pub fn permission(path: &[String]) -> &'static str {
    let verb = path.first().map(String::as_str).unwrap_or("");
    let object = path.get(1).map(String::as_str).unwrap_or("");
    match (verb, object) {
        ("list" | "show" | "check" | "inventory" | "capacity" | "events" | "search" | "report" | "advise" | "members" | "info" | "docs" | "config" | "help" | "", _) => "read",
        ("drain" | "undrain" | "retire", _) => "operate",
        ("add" | "update" | "remove", "host") | ("define" | "delete", "estate") => "configure",
        _ => "change",
    }
}

/// The card of a call: its command as the parser reads it (either syntax
/// order), then `permission:`; no operation of the suite asks for four eyes
/// of its own — a drain's moves are vvft's operations, checked there.
pub fn card(verbs: &[String], _args: &[String]) -> Option<String> {
    let t = crate::tree();
    let path = command_spec::syntax_order::canonical("vift", verbs, &|p| command_spec::syntax_order::clap_node(&t, p)).unwrap_or_else(|_| verbs.to_vec());
    let path: Vec<String> = path.into_iter().take(2).collect();
    Some(format!("permission: {}\nfour-eyes: false\n", permission(&path)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use vift_lib_core::{leaves, surface::FAMILY};

    fn v(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn each_operation_needs_its_permission() {
        for (path, want) in [
            (&["list", "hosts"][..], "read"),
            (&["show", "platform"], "read"),
            (&["check", "host"], "read"),
            (&["inventory"], "read"),
            (&["events"], "read"),
            (&["search", "estates"], "read"),
            (&["advise", "placement"], "read"),
            (&["report", "estates"], "read"),
            (&["drain", "host"], "operate"),
            (&["undrain", "host"], "operate"),
            (&["retire", "host"], "operate"),
            (&["add", "host"], "configure"),
            (&["update", "host"], "configure"),
            (&["remove", "host"], "configure"),
            (&["define", "estate"], "configure"),
            (&["delete", "estate"], "configure"),
            (&["create", "vm"], "change"),
            (&["create", "container"], "change"),
        ] {
            assert_eq!(permission(&v(path)), want, "{path:?}");
        }
    }

    #[test]
    fn every_command_of_the_table_has_a_permission_and_no_write_is_a_read() {
        let writes = ["add", "update", "remove", "create", "drain", "undrain", "retire", "define", "delete"];
        for (path, _) in leaves(&FAMILY) {
            let words: Vec<String> = path.split(' ').map(String::from).collect();
            let p = permission(&words);
            assert!(["read", "operate", "configure", "change"].contains(&p), "{path}: {p}");
            assert_eq!(p == "read", !writes.contains(&words[0].as_str()), "{path}: {p}");
        }
    }

    #[test]
    fn the_card_names_the_permission_in_either_syntax_order() {
        assert_eq!(card(&v(&["add", "host"]), &[]).as_deref(), Some("permission: configure\nfour-eyes: false\n"));
        assert_eq!(card(&v(&["host", "add"]), &[]).as_deref(), Some("permission: configure\nfour-eyes: false\n"));
        assert_eq!(card(&v(&["host", "drain"]), &[]).as_deref(), Some("permission: operate\nfour-eyes: false\n"));
        assert_eq!(card(&v(&["events"]), &[]).as_deref(), Some("permission: read\nfour-eyes: false\n"));
    }
}
