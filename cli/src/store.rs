//! WHERE vift KEEPS WHAT THE ESTATE KNOWS — the hosts under management
//! (`hosts.json`, its audit) and the add-on's record (`enterprise.json`: the
//! hosts drained and retired, the placement rules, the estates).
//!
//! It is one record for all nodes: the directory `vift/` of the ESTATE STORE
//! (estm's: the setting estm.estate.store, `AO_ESTATE_STORE`, this node's
//! note, `$AO_DATA/cephfs/estate`), where the platforms and the inventory
//! are too. A node of its own keeps it in `$AO_DATA/vift`. A host drained on
//! one node is drained for a balance on every other, a placement rule is
//! kept wherever a workload is moved from.
//!
//! A record a node wrote for itself before is read with the estate's (what
//! the estate has under the same name wins) and taken over by the first
//! change made on that node: the file is kept beside as `<name>.taken-over`.

use std::path::{Path, PathBuf};

use command_spec::access_token::{ao_data_here, ao_home};

/// The node's own directory: `$AO_DATA/vift`.
pub fn own() -> Result<PathBuf, String> {
    let f = fndn_prim::place::Family::new("vift").map_err(|e| e.to_string())?;
    Ok(fndn_prim::place::Roots::now().data_of(&f))
}

/// The estate's record, or the node's own where the estate has no store.
/// A store that is named and not there is an error: a node whose shared
/// filesystem is not mounted must not start a record of its own.
pub fn dir() -> Result<PathBuf, String> {
    let home = ao_home(&|k| std::env::var(k).ok());
    let roots = estm_lib::Roots::new(home.clone(), ao_data_here(), "");
    match estm_lib::store::estate_store(&roots, &estm_lib::settings::Settings::load(&home)) {
        None => own(),
        Some(s) if s.is_dir() => Ok(s.join("vift")),
        Some(s) => Err(format!("the estate store {} is not there — is the estate's shared filesystem mounted on this node? (an operator makes the directory once)", s.display())),
    }
}

/// The node's own file of this name, where it is another than the estate's
/// and still there.
pub fn earlier(d: &Path, name: &str) -> Option<PathBuf> {
    let p = own().ok().filter(|o| o != d)?.join(name);
    p.is_file().then_some(p)
}

/// What the node kept for itself is in the estate's record now.
pub fn taken_over(d: &Path, name: &str) -> Result<(), String> {
    let Some(p) = earlier(d, name) else { return Ok(()) };
    std::fs::rename(&p, p.with_file_name(format!("{name}.taken-over"))).map_err(|e| format!("{}: {e}", p.display()))
}
