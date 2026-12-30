//! THE BADGE LEAVES THE REGISTER, by the compiled binary: a small catalogue
//! and a register of its own (AO_ACPC_REGISTER, AO_ACDS_RECORD in a scratch
//! directory), a certificate issued on a passed sheet, exported as an Open
//! Badges 3.0 credential to a file — unsigned and signed with an issuer key
//! on disk — read back and verified, and refused once it is revoked.

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn scratch() -> Scratch {
    let d = std::env::temp_dir().join(format!("acpc-badge-it-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::create_dir_all(d.join("cat/certification/exams")).unwrap();
    Scratch(d)
}

fn acpc(d: &Path, args: &[&str]) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_aoex-acpc"));
    c.arg("--catalogue").arg(d.join("cat")).args(args).current_dir(d).env("AO_ACPC_REGISTER", d.join("register")).env("AO_ACDS_RECORD", d.join("record")).stdin(Stdio::null());
    for v in ["AO_HOME", "AO_OUTPUT", "AO_DRY_RUN", "AO_SESSION"] {
        c.env_remove(v);
    }
    c.output().unwrap()
}

fn ok(d: &Path, args: &[&str]) -> String {
    let o = acpc(d, args);
    assert!(o.status.success(), "{args:?}: {}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn small_catalogue(d: &Path) {
    let c = d.join("cat/certification");
    std::fs::write(
        c.join("certifications.yaml"),
        "tiers:\n- {id: registered, title: R, order: 1, description: d, requires: []}\n\
         certifications:\n- {id: T-OPR, title: Operator, level: operator, description: d, courses: [AOP121], exam: T-OPR-EXAM, validity-months: 24, recertification: r}\n",
    )
    .unwrap();
    std::fs::write(
        c.join("exams/T-OPR-EXAM.yaml"),
        "id: T-OPR-EXAM\ncertification: T-OPR\ntitle: T\nminutes: 10\npassing-score: 50\nrelease-line: v1.1\ndraws: [{pool: p, questions: 2}]\npools:\n- id: p\n  title: P\n  questions:\n\
         \x20 - {id: q1, q: a, choices: [x, y], answer: 0, explain: e, source: ao-ao/README.md}\n\
         \x20 - {id: q2, q: b, choices: [x, y], answer: 1, explain: e, source: ao-ao/README.md}\n\
         practical:\n- {id: t1, title: T, minutes: 5, families: [prot], sources: [ao-ao/README.md], lab: {setup: [], tasks: [t], check: {command: \"true\", proves: p}}}\n",
    )
    .unwrap();
    std::fs::write(d.join("opr.yaml"), "exam: T-OPR-EXAM\nseed: 1\nanswers: {q1: a, q2: b}\n").unwrap();
}

fn ed25519_pems() -> (String, String) {
    use base64::Engine;
    use ring::signature::KeyPair;
    let rng = ring::rand::SystemRandom::new();
    let pkcs8 = ring::signature::Ed25519KeyPair::generate_pkcs8(&rng).unwrap();
    let kp = ring::signature::Ed25519KeyPair::from_pkcs8(pkcs8.as_ref()).unwrap();
    let mut spki = vec![0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00];
    spki.extend_from_slice(kp.public_key().as_ref());
    let b = base64::engine::general_purpose::STANDARD;
    (
        format!("-----BEGIN PRIVATE KEY-----\n{}\n-----END PRIVATE KEY-----\n", b.encode(pkcs8.as_ref())),
        format!("-----BEGIN PUBLIC KEY-----\n{}\n-----END PUBLIC KEY-----\n", b.encode(&spki)),
    )
}

// tests: export badge, verify badge
#[test]
fn a_certificate_is_exported_as_a_badge_file_signed_by_a_key_on_disk_and_verified() {
    let s = scratch();
    let d = s.0.as_path();
    small_catalogue(d);
    let sheet = d.join("opr.yaml");
    let issued = ok(d, &["create", "certificate", "--holder", "ann", "--partner", "p1", "--certification", "T-OPR", "--sheet", sheet.to_str().unwrap(), "--task-passed", "t1"]);
    assert!(issued.starts_with("issued T-OPR-0001 "), "{issued}");
    // unsigned: the credential as JSON, its directory made
    let json = d.join("out/ann.json");
    let o = ok(d, &["export", "badge", "T-OPR-0001", "--out", json.to_str().unwrap()]);
    assert!(o.trim_end().ends_with("(unsigned)"), "{o}");
    let vc: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&json).unwrap()).unwrap();
    assert_eq!(vc["type"], serde_json::json!(["VerifiableCredential", "OpenBadgeCredential"]));
    assert_eq!(vc["credentialSubject"]["achievement"]["achievementType"], "Certification");
    // signed with the issuer's key from a file: a VC-JWT the public key verifies
    let (private, public) = ed25519_pems();
    std::fs::write(d.join("issuer.pem"), private).unwrap();
    std::fs::write(d.join("issuer.pub.pem"), public).unwrap();
    let jwt = d.join("ann.jwt");
    let key = format!("file:{}", d.join("issuer.pem").display());
    let o = ok(d, &["export", "badge", "T-OPR-0001", "--key", &key, "--out", jwt.to_str().unwrap()]);
    assert!(o.trim_end().ends_with("(VC-JWT)"), "{o}");
    assert_eq!(std::fs::read_to_string(&jwt).unwrap().trim().split('.').count(), 3, "header.payload.signature");
    let pubk = d.join("issuer.pub.pem");
    let v = ok(d, &["verify", "badge", jwt.to_str().unwrap(), "--public-key", pubk.to_str().unwrap()]);
    assert!(v.lines().next().unwrap_or("").ends_with("  VERIFIED"), "{v}");
    // revoked: the badge no longer verifies and is not exported again
    ok(d, &["revoke", "certificate", "T-OPR-0001", "--reason", "issued in error"]);
    let o = acpc(d, &["verify", "badge", jwt.to_str().unwrap(), "--public-key", pubk.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&o.stdout).contains("the register says: revoked"));
    assert!(!acpc(d, &["export", "badge", "T-OPR-0001"]).status.success(), "a revoked certificate is never exported");
}

// tests: create certificate
#[test]
fn certificates_issued_at_the_same_moment_have_their_own_numbers() {
    let s = scratch();
    let d = s.0.as_path();
    small_catalogue(d);
    let sheet = d.join("opr.yaml");
    std::thread::scope(|t| {
        for i in 0..12 {
            let sheet = &sheet;
            t.spawn(move || ok(d, &["create", "certificate", "--holder", &format!("h{i}"), "--certification", "T-OPR", "--sheet", sheet.to_str().unwrap(), "--task-passed", "t1"]));
        }
    });
    let reg: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(d.join("register/certificates.json")).unwrap()).unwrap();
    let ids: std::collections::BTreeSet<&str> = reg["certificates"].as_array().unwrap().iter().map(|c| c["id"].as_str().unwrap()).collect();
    assert_eq!((ids.len(), reg["certificates"].as_array().unwrap().len()), (12, 12), "{ids:?}");
}

// tests: create certificate
#[test]
fn a_holder_whose_record_does_not_read_gets_no_certificate_without_the_partner() {
    let s = scratch();
    let d = s.0.as_path();
    small_catalogue(d);
    std::fs::create_dir_all(d.join("record")).unwrap();
    std::fs::write(d.join("record/ann.json"), "{ \"learner\": \"an").unwrap();
    let o = acpc(d, &["create", "certificate", "--holder", "ann", "--certification", "T-OPR", "--sheet", d.join("opr.yaml").to_str().unwrap(), "--task-passed", "t1"]);
    assert!(!o.status.success() && String::from_utf8_lossy(&o.stderr).contains("not a learner record"));
    assert!(!d.join("register/certificates.json").exists());
}
