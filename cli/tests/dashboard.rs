//! The suite's dashboard of the history of values
//! (specs/run/dashboards/vift-workloads.yaml) is a Dashboard manifest as
//! obsv's catalog holds them, and every metric a panel asks for is one a
//! member writes (vvft `history.rs`: the measurements vvft_host and vvft_vm;
//! vcft `history.rs`: vcft_container — a field `f` of a measurement `m` is
//! the metric `m_f`).

const WRITTEN: [&str; 14] = [
    "vvft_host_cpu", "vvft_host_mem", "vvft_host_mem_of",
    "vvft_vm_cpu", "vvft_vm_cpus", "vvft_vm_mem", "vvft_vm_mem_of", "vvft_vm_rd", "vvft_vm_wr", "vvft_vm_rx", "vvft_vm_tx",
    "vcft_container_cpu_percent", "vcft_container_mem_bytes", "vcft_container_pids",
];

fn metrics(query: &str) -> Vec<String> {
    query.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).filter(|w| w.starts_with("vvft_") || w.starts_with("vcft_")).map(str::to_string).collect()
}

// tests: watch events
#[test]
fn every_panel_reads_what_a_member_writes() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../specs/run/dashboards/vift-workloads.yaml")).unwrap();
    let d: serde_yaml::Value = serde_yaml::from_str(&text).unwrap();
    assert_eq!((d["apiVersion"].as_str(), d["kind"].as_str(), d["metadata"]["name"].as_str()), (Some("ao.aomation.de/v1"), Some("Dashboard"), Some("vift-workloads")));
    let variables: Vec<&str> = d["spec"]["variables"].as_sequence().unwrap().iter().filter_map(|v| v["name"].as_str()).collect();
    let panels = d["spec"]["panels"].as_sequence().unwrap();
    assert!(panels.len() >= 10, "{}", panels.len());
    let mut read = std::collections::BTreeSet::new();
    for p in panels {
        let (title, kind, query, unit) = (p["title"].as_str().unwrap_or(""), p["type"].as_str().unwrap_or(""), p["query"].as_str().unwrap_or(""), p["unit"].as_str().unwrap_or(""));
        assert!(!title.is_empty() && !unit.is_empty() && ["stat", "timeseries", "table"].contains(&kind), "{p:?}");
        let m = metrics(query);
        assert!(!m.is_empty(), "{title}: a panel that reads no metric of a member: {query}");
        for name in m {
            assert!(WRITTEN.contains(&name.as_str()), "{title}: no member writes {name}");
            read.insert(name);
        }
        // a variable a query names is one the dashboard declares
        for v in query.split('$').skip(1).map(|r| r.split(|c: char| !c.is_ascii_alphanumeric()).next().unwrap_or("")) {
            assert!(variables.contains(&v), "{title}: the variable ${v} is not declared");
        }
        assert_eq!(query.matches('(').count(), query.matches(')').count(), "{title}: {query}");
    }
    // VMs, containers and hosts are all drawn
    for head in ["vvft_host_", "vvft_vm_", "vcft_container_"] {
        assert!(read.iter().any(|m| m.starts_with(head)), "no panel reads {head}*");
    }
}
