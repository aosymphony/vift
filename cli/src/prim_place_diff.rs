//! THE OLD-VERSUS-NEW DIFFERENTIAL TESTS (hand-written) of the roots copies this crate carried that moved to
//! `fndn_prim::place`: each runs the copy as it stood and its replacement over the same worlds; they may differ
//! only by the expected divergences of their class (fndn-prim fixtures/expected-divergences.tsv).

use fndn_prim::place_kit::{lookup, place_bin, check_bin};

#[test]
fn installed_binary() {
    // cli/src/main.rs installed: the member's binary (PATH only before)
    let old = |env: &[(String, String)]| {
        let e = lookup(env);
        e("PATH").and_then(|p| std::env::split_paths(&p).map(|d| d.join("aoex-vvft")).find(|p| p.is_file()).map(|p| p.display().to_string()))
    };
    let why = "PATH only";
    check_bin("op/vift cli main.rs installed", "vvft", old, |env| place_bin(env, "vvft").ok().map(|p| p.display().to_string()), &[("override-file", why), ("home-bin", why), ("plugin-dir", why)]);
}
