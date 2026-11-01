use std::path::PathBuf;

use acds_lib::check::{check, check_catalogue};
use acds_lib::Fleet;

use crate::catalogue;

fn fleet_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

#[test]
fn the_embedded_catalogue_parses_and_checks_clean_alone() {
    let cat = catalogue();
    assert_eq!(cat.member.as_deref(), Some("acpc"));
    let r = check_catalogue(&cat);
    let errors: Vec<_> = r.findings.iter().filter(|f| f.severity == "error").collect();
    assert!(errors.is_empty(), "{errors:#?}");
    // every course is this member's (its code's prefix)
    for c in &cat.courses {
        assert_eq!(cat.vocabulary.member_of(&c.code).map(|x| x.id.as_str()), Some("acpc"), "{}", c.code);
    }
}

/// THE GATE against the fleet of checkouts this repo sits in (skipped in a
/// standalone clone, where ../ao-ao is not there): sources, commands,
/// citations — and another member's courses this one names.
#[test]
fn the_embedded_catalogue_checks_clean_against_the_fleet() {
    let root = fleet_root();
    if !root.join("ao-ao").join("REPOS.toml").exists() {
        eprintln!("no fleet beside this checkout — skipped");
        return;
    }
    let r = check(&catalogue(), &Fleet::checkouts(&root));
    let errors: Vec<_> = r.findings.iter().filter(|f| f.severity == "error").collect();
    assert!(errors.is_empty(), "{errors:#?}");
}
