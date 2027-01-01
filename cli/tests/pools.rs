//! RESOURCE POOLS END TO END (hermetic: this package's binary only, an
//! estate of its own under a temporary directory; the organisations of the
//! accounts from a file, `vift.pools.organisations`):
//!
//! * a tenant neither sees nor uses another organisation's pool;
//! * many processes that reserve at the same moment never exceed a pool;
//! * a create whose host was lost in the middle keeps its share, and
//!   `check pools` names it.

use std::process::{Command, Output};

const BIN: &str = env!("CARGO_BIN_EXE_aoex-vift");

struct Estate(tempfile::TempDir);

impl Estate {
    fn new() -> Self {
        let d = tempfile::tempdir().unwrap();
        for s in ["home", "data", "user"] {
            std::fs::create_dir_all(d.path().join(s)).unwrap();
        }
        std::fs::write(d.path().join("organisations.env"), "ann=nokuma\nben=nokuma\ncarl=brandt\n").unwrap();
        Estate(d)
    }
    fn cmd(&self, who: &str, args: &[&str]) -> Command {
        let mut c = Command::new(BIN);
        c.args(args)
            .env("AO_HOME", self.0.path().join("home"))
            .env("AO_DATA", self.0.path().join("data"))
            .env("HOME", self.0.path().join("user"))
            .env("AO_USERS_FILE", self.0.path().join("no-accounts.toml"))
            .env("AO_VIFT_POOLS_ORGANISATIONS", self.0.path().join("organisations.env"))
            .env("AO_VIFT_AOEX", "/bin/false")
            .env("AO_USER", who)
            .env("USER", who)
            .env("PATH", "/usr/bin:/bin")
            .env_remove("AO_SESSION")
            .env_remove("AO_VIFT_POOLS_REQUIRED")
            .env_remove("AO_VIFT_POOLS_ESTATE_ACCOUNTS")
            .env_remove("AO_CFGS_CATALOGUE_ROOT");
        c
    }
    fn run(&self, who: &str, args: &[&str]) -> Output {
        self.cmd(who, args).output().unwrap()
    }
    fn json(&self, who: &str, args: &[&str]) -> serde_json::Value {
        let o = self.run(who, &[args, &["--output", "json"]].concat());
        assert!(o.status.success(), "{args:?}: {}", text(&o));
        serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{args:?}: {e}: {}", text(&o)))
    }
}

fn text(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).to_string() + &String::from_utf8_lossy(&o.stderr)
}

// tests: create pool, list pools, show pool, reserve share, confirm share, release share, update pool, delete pool
#[test]
fn a_tenant_neither_sees_nor_uses_another_organisations_pool() {
    let e = Estate::new();
    assert!(e.run("aoadm", &["create", "pool", "--name", "lab", "--organisation", "nokuma", "--cpus", "8", "--memory", "16GiB", "--vms", "3"]).status.success());
    assert!(e.run("aoadm", &["create", "pool", "--name", "shop", "--organisation", "brandt", "--cpus", "4"]).status.success());
    // each sees its own; the estate's account both
    let names = |who: &str| -> Vec<String> { e.json(who, &["list", "pools"])["pools"].as_array().unwrap().iter().map(|p| p["name"].as_str().unwrap().to_string()).collect() };
    assert_eq!(names("ann"), ["lab"]);
    assert_eq!(names("carl"), ["shop"]);
    assert_eq!(names("aoadm"), ["lab", "shop"]);
    assert_eq!(names("dora"), Vec::<String>::new(), "an individual has none");
    // another's pool is a pool that is not there: shown, used, changed, deleted
    let gone = text(&e.run("carl", &["show", "pool", "--name", "nowhere"])).replace("nowhere", "lab");
    for call in [vec!["show", "pool", "--name", "lab"], vec!["reserve", "share", "--pool", "lab", "--workload", "libvirt://a/system/x", "--cpus", "1"], vec!["update", "pool", "--name", "lab", "--cpus", "99"], vec!["delete", "pool", "--name", "lab"]] {
        let o = e.run("carl", &call);
        assert!(!o.status.success(), "{call:?}");
        assert!(text(&o).contains("no pool lab"), "{call:?}: {}", text(&o));
    }
    assert_eq!(text(&e.run("carl", &["show", "pool", "--name", "lab"])), gone, "the same words as for a pool that is not there");
    // its own organisation uses it, up to its limits
    let r = e.json("ann", &["reserve", "share", "--pool", "lab", "--workload", "libvirt://a/system/one", "--cpus", "4", "--memory", "8GiB"]);
    assert_eq!((r["reserved"].as_bool(), r["memory_mib"].as_u64(), r["state"].as_str()), (Some(true), Some(8192), Some("reserved")));
    assert_eq!(e.json("ben", &["confirm", "share", "--workload", "libvirt://a/system/one"])["state"], "held");
    let o = e.run("ben", &["reserve", "share", "--pool", "lab", "--workload", "libvirt://a/system/two", "--cpus", "5", "--memory", "1GiB"]);
    assert!(!o.status.success() && text(&o).contains("the pool lab would hold 9 vCPUs of 8"), "{}", text(&o));
    // carl can neither confirm nor release ann's share, and a share of his own names no pool of another
    assert!(!e.run("carl", &["confirm", "share", "--workload", "libvirt://a/system/one"]).status.success());
    assert_eq!(e.json("carl", &["release", "share", "--workload", "libvirt://a/system/one"])["released"], false);
    let o = e.run("carl", &["reserve", "share", "--pool", "shop", "--workload", "libvirt://a/system/one", "--cpus", "1"]);
    assert!(!o.status.success() && !text(&o).contains("lab"), "{}", text(&o));
    // an update names no pool and only what changes: the rest of its share stays; a larger one that does not fit leaves it
    let r = e.json("ben", &["reserve", "share", "--workload", "libvirt://a/system/one", "--cpus", "6"]);
    assert_eq!((r["pool"].as_str(), r["cpus"].as_u64(), r["memory_mib"].as_u64(), r["was"]["cpus"].as_u64()), (Some("lab"), Some(6), Some(8192), Some(4)));
    assert!(!e.run("ben", &["reserve", "share", "--workload", "libvirt://a/system/one", "--cpus", "9"]).status.success());
    assert!(e.run("ben", &["reserve", "share", "--workload", "libvirt://a/system/one", "--cpus", "4"]).status.success());
    let shown = e.json("ann", &["show", "pool", "--name", "lab"]);
    assert_eq!(shown["shares"][0]["state"], "held", "an update keeps a held share held");
    assert_eq!((shown["held"]["cpus"].as_u64(), shown["free"]["cpus"].as_u64(), shown["shares"].as_array().map(Vec::len)), (Some(4), Some(4), Some(1)));
    // a limit is not set below what is held; a pool that holds a share stays
    let o = e.run("aoadm", &["update", "pool", "--name", "lab", "--cpus", "2"]);
    assert!(!o.status.success() && text(&o).contains("not set below what is held"), "{}", text(&o));
    assert!(!e.run("aoadm", &["delete", "pool", "--name", "lab"]).status.success());
    assert_eq!(e.json("ann", &["release", "share", "--workload", "libvirt://a/system/one"])["released"], true);
    assert!(e.run("aoadm", &["delete", "pool", "--name", "lab"]).status.success());
    // a tenant makes pools of its own organisation only, and a taken name stays taken
    assert!(!e.run("carl", &["create", "pool", "--name", "mine", "--organisation", "nokuma"]).status.success());
    assert!(e.run("carl", &["create", "pool", "--name", "web", "--organisation", "brandt", "--parent", "shop", "--cpus", "2"]).status.success());
    assert!(!e.run("ann", &["create", "pool", "--name", "web", "--organisation", "nokuma"]).status.success());
}

// tests: reserve share
#[test]
fn many_requests_at_the_same_moment_never_exceed_a_pool() {
    let e = Estate::new();
    assert!(e.run("aoadm", &["create", "pool", "--name", "lab", "--organisation", "nokuma", "--cpus", "6", "--memory", "12GiB"]).status.success());
    let kids: Vec<_> = (0..24)
        .map(|i| {
            let w = format!("libvirt://a/system/vm-{i}");
            e.cmd(if i % 2 == 0 { "ann" } else { "ben" }, &["reserve", "share", "--pool", "lab", "--workload", &w, "--cpus", "1", "--memory", "2GiB"]).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().unwrap()
        })
        .collect();
    let ok = kids.into_iter().map(|mut k| k.wait().unwrap().success()).filter(|ok| *ok).count();
    assert_eq!(ok, 6, "six fit");
    let p = e.json("ann", &["show", "pool", "--name", "lab"]);
    assert_eq!((p["held"]["cpus"].as_u64(), p["held"]["memory_mib"].as_u64(), p["free"]["cpus"].as_u64(), p["shares"].as_array().map(Vec::len)), (Some(6), Some(12288), Some(0), Some(6)));
}

// tests: check pools, reserve share
#[test]
fn a_create_lost_in_the_middle_keeps_its_share_and_a_required_pool_is_asked_for() {
    let e = Estate::new();
    assert!(e.run("aoadm", &["create", "pool", "--name", "lab", "--organisation", "nokuma", "--cpus", "2"]).status.success());
    assert!(e.run("ann", &["reserve", "share", "--pool", "lab", "--workload", "libvirt://a/system/lost", "--cpus", "2"]).status.success());
    // nobody confirms, nobody releases: the room stays taken, and the check names it once it is old
    assert!(!e.run("ben", &["reserve", "share", "--pool", "lab", "--workload", "libvirt://a/system/next", "--cpus", "1"]).status.success());
    let o = e.cmd("ann", &["check", "pools", "--output", "json"]).env("AO_VIFT_POOLS_RESERVATION", "60").output().unwrap();
    assert!(o.status.success(), "young: {}", text(&o));
    std::thread::sleep(std::time::Duration::from_millis(2100));
    let o = e.cmd("ann", &["check", "pools"]).env("AO_VIFT_POOLS_RESERVATION", "1").output().unwrap();
    assert!(!o.status.success() && text(&o).contains("is reserved for") && text(&o).contains("the inventory does not answer"), "{}", text(&o));
    // without a pool: nothing is held — unless the estate requires one of its tenants
    assert_eq!(e.json("ann", &["reserve", "share", "--workload", "libvirt://a/system/free", "--cpus", "64"])["reserved"], false);
    let o = e.cmd("ann", &["reserve", "share", "--workload", "libvirt://a/system/free", "--cpus", "64"]).env("AO_VIFT_POOLS_REQUIRED", "true").output().unwrap();
    assert!(!o.status.success() && text(&o).contains("in a pool only"), "{}", text(&o));
    assert!(e.cmd("aoadm", &["reserve", "share", "--workload", "libvirt://a/system/free"]).env("AO_VIFT_POOLS_REQUIRED", "true").output().unwrap().status.success(), "the estate's own account");
}
