//! THE CERTIFICATE REGISTER ON THE COMMAND LINE — acpc owns it: `create
//! certificate` (issued on a passed exam: the graded answer sheet, every
//! practical task, the prerequisites held; a renewal replaces the holder's
//! last certificate), `revoke certificate`, `list | show certificate(s)`,
//! `list renewals` (expiring, expired, proven on an older release line),
//! `list | show partner(s)` (the tier computed from the certified people),
//! `export badge` (the Open Badges 3.0 credential, signed as a VC-JWT) and
//! `verify badge`.
//!
//! The format, the states and the tier are the suite's (acds-lib
//! `register`, `badge`); the learner record (`aoex acds show learner`) reads
//! the same register.

use std::path::{Path, PathBuf};

use acds_lib::badge::{self, Issuer, KeyRef};
use acds_lib::exam::{self, Sheet};
use acds_lib::record;
use acds_lib::register::{self, Certificate, Register, Revocation, State};
use acds_lib::render::{print_json, Output};
use acds_lib::Catalogue;
use chrono::NaiveDate;
use clap::Subcommand;
use serde_json::{json, Value};

/// The register's directory: `--register-dir`, else `$AO_ACPC_REGISTER`,
/// else `$AO_DATA/acpc/register`.
pub fn dir(given: Option<&Path>) -> PathBuf {
    given.map(Path::to_path_buf).unwrap_or_else(register::default_dir)
}

#[derive(Subcommand)]
pub enum CreateCmd {
    /// Issue a certificate on a passed exam.
    ///
    /// ISSUE a certificate of a certification to its holder (the learner
    /// id): the exam's answer sheet (`--sheet`) is graded and must pass,
    /// every practical task of the exam must be named passed
    /// (`--task-passed`, graded by `aoex acpc exam lab`), and every
    /// certification it requires must be held. Valid until issued + the
    /// certification's validity; the exam's release line is carried. A
    /// certificate the holder has of the same certification is RENEWED:
    /// the new one replaces it. The partner is `--partner`, else the one
    /// of the holder's learner record. `--dry-run` shows the certificate,
    /// issues nothing.
    Certificate {
        /// The holder's learner id (the AO account name).
        #[arg(long, value_name = "HOLDER")]
        holder: String,
        /// The certification (AOCP-OPR, AOCP-ADM, AOCP-ADV).
        #[arg(long, value_name = "CERTIFICATION")]
        certification: String,
        /// The holder's graded answer sheet of the certification's exam
        /// (`{exam, seed, answers}`, YAML or JSON).
        #[arg(long, value_name = "SHEET")]
        sheet: PathBuf,
        /// A practical task passed (repeatable): every task of the exam.
        #[arg(long = "task-passed", value_name = "TASK")]
        task_passed: Vec<String>,
        /// The partner organisation; empty = the holder's in the learner
        /// record, else none.
        #[arg(long, value_name = "PARTNER")]
        partner: Option<String>,
        /// The day of issue (YYYY-MM-DD); empty = today.
        #[arg(long, value_name = "ISSUED")]
        issued: Option<String>,
        /// Show the certificate, issue nothing.
        #[arg(long, value_name = "DRY_RUN")]
        dry_run: bool,
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
}

#[derive(Subcommand)]
pub enum RevokeCmd {
    /// Revoke a certificate: it no longer holds, for a tier or a badge.
    ///
    /// REVOKE a certificate (issued in error, a breach of the exam rules):
    /// it stays in the register, marked revoked with the day and the
    /// reason; it counts for no tier and its badge fails verification.
    /// `--dry-run` shows what would be revoked.
    Certificate {
        /// The certificate's id (AOCP-OPR-0001).
        #[arg(value_name = "CERTIFICATE")]
        certificate: String,
        /// Why it is revoked.
        #[arg(long, value_name = "REASON")]
        reason: String,
        /// Show the revocation, revoke nothing.
        #[arg(long, value_name = "DRY_RUN")]
        dry_run: bool,
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
}

#[derive(Subcommand)]
pub enum ExportCmd {
    /// Export a certificate as an Open Badges 3.0 credential.
    ///
    /// The certificate as an OpenBadgeCredential (Open Badges 3.0, W3C
    /// Verifiable Credentials 2.0): issuer, achievement (the
    /// certification, its criteria), the holder, valid from / until, the
    /// evidence (exam, seed, score, practical tasks). With `--key` it is
    /// signed as a VC-JWT (file:<PEM> — RSA gives RS256, Ed25519 EdDSA;
    /// openbao:<mount>/<key> once the USER has set the key up), else
    /// written unsigned. Only a certificate that holds is exported.
    /// `--out` writes it to a file (default: printed).
    Badge {
        /// The certificate's id.
        #[arg(value_name = "CERTIFICATE")]
        certificate: String,
        /// The signing key: file:<PEM> or openbao:<mount>/<key>; empty =
        /// unsigned.
        #[arg(long, value_name = "KEY")]
        key: Option<String>,
        /// The issuer profile's id (a URL).
        #[arg(long, value_name = "ISSUER_ID", default_value = "https://aomation.net/academy")]
        issuer_id: String,
        /// The issuer's name.
        #[arg(long, value_name = "ISSUER_NAME", default_value = "aomation GmbH — AO Academy")]
        issuer_name: String,
        /// The file to write the credential to (its directory is made);
        /// empty = printed.
        #[arg(long = "out", value_name = "OUTPUT_FILE")]
        out: Option<PathBuf>,
    },
}

#[derive(Subcommand)]
pub enum VerifyCmd {
    /// Verify an Open Badges 3.0 credential: signature, dates, register.
    ///
    /// VERIFY a credential `export badge` wrote: a VC-JWT's signature
    /// against the issuer's public key (`--public-key`, PEM), the dates
    /// (valid on the day), and the certificate's state in this register (a
    /// revoked or renewed one fails). An unsigned credential is checked but
    /// never verified. Verified exits 0, otherwise 1.
    Badge {
        /// The credential file (VC-JWT or JSON).
        #[arg(value_name = "BADGE")]
        badge: PathBuf,
        /// The issuer's public key (PEM).
        #[arg(long, value_name = "PUBLIC_KEY")]
        public_key: Option<PathBuf>,
        /// text for a person, json for a program.
        #[arg(long, value_enum, value_name = "OUTPUT", default_value = "text")]
        output: Output,
    },
}

/// ONE AT A TIME: held from before the register is read until after it is
/// written, so two certificates never get one number and a revocation is not
/// written over.
fn turn(dir: &Path) -> Result<std::fs::File, String> {
    let p = dir.join(".lock");
    let say = |e: std::io::Error| format!("{}: {e}", p.display());
    std::fs::create_dir_all(dir).map_err(say)?;
    let f = std::fs::OpenOptions::new().create(true).append(true).open(&p).map_err(say)?;
    f.lock().map_err(say)?;
    Ok(f)
}

fn cert_json(c: &Certificate, today: NaiveDate) -> Value {
    let mut v = serde_json::to_value(c).unwrap_or(Value::Null);
    v["state"] = json!(c.state(today).as_str());
    v
}

fn cert_line(c: &Certificate, today: NaiveDate) -> String {
    format!(
        "{:<16} {:<10} {:<16} {:<12} {} → {}  {}",
        c.id,
        c.certification,
        c.holder,
        c.partner.as_deref().unwrap_or("-"),
        c.issued,
        c.valid_until,
        c.state(today).as_str()
    )
}

#[allow(clippy::too_many_arguments)]
pub fn create_certificate(
    cat: &Catalogue,
    reg_dir: &Path,
    holder: &str,
    certification: &str,
    sheet: &Path,
    tasks: Vec<String>,
    partner: Option<String>,
    issued: Option<String>,
    dry_run: bool,
    output: Output,
) -> Result<bool, String> {
    register::valid_id("holder", holder)?;
    let cert = cat.certification(certification).ok_or_else(|| format!("{certification}: no such certification — `aoex acpc list certifications` lists them"))?;
    let ex = cat.exam(&cert.exam).ok_or_else(|| format!("{}: the exam of {} is not in the catalogue", cert.exam, cert.id))?;
    let text = std::fs::read_to_string(sheet).map_err(|e| format!("{}: {e}", sheet.display()))?;
    let s: Sheet = serde_yaml::from_str(&text).map_err(|e| format!("{}: not an answer sheet: {e}", sheet.display()))?;
    let g = exam::grade(ex, &s)?;
    if !g.passed {
        return Err(format!("{holder}: the sheet scores {} %, the exam {} passes at {} % — no certificate", g.score, ex.id, ex.passing_score));
    }
    let missing: Vec<&str> = ex.practical.iter().filter(|t| !tasks.contains(&t.id)).map(|t| t.id.as_str()).collect();
    if !missing.is_empty() {
        return Err(format!("{holder}: the practical task(s) {} not passed — `aoex acpc exam lab {} <task>` grades each, `--task-passed` names it", missing.join(", "), ex.id));
    }
    if let Some(t) = tasks.iter().find(|t| !ex.practical.iter().any(|p| &p.id == *t)) {
        return Err(format!("--task-passed {t}: no practical task of {}", ex.id));
    }
    let today = match &issued {
        Some(d) => register::parse_date("issued", d)?,
        None => register::today(),
    };
    let _turn = (!dry_run).then(|| turn(reg_dir)).transpose()?;
    let mut reg = register::load(reg_dir)?;
    let missing = register::missing_prerequisites(&reg, holder, cert, today);
    if !missing.is_empty() {
        return Err(format!("{holder}: {} requires {} held first", cert.id, missing.join(", ")));
    }
    let partner = match partner.filter(|p| !p.is_empty()) {
        Some(p) => {
            register::valid_id("partner", &p)?;
            Some(p)
        }
        // a record that does not read is no "without a partner"
        None if record::exists(&record::default_dir(), holder) => record::load(&record::default_dir(), holder)?.partner,
        None => None,
    };
    let renews = reg.latest(holder, &cert.id).map(|c| c.id.clone());
    let c = Certificate {
        id: reg.next_id(&cert.id),
        holder: holder.into(),
        partner,
        certification: cert.id.clone(),
        exam: ex.id.clone(),
        seed: s.seed,
        score: g.score,
        tasks: ex.practical.iter().map(|t| t.id.clone()).collect(),
        release_line: ex.release_line.clone(),
        issued: today,
        valid_until: register::valid_until(today, cert.validity_months),
        renews: renews.clone(),
        renewed_by: None,
        revoked: None,
    };
    let v = cert_json(&c, today);
    if dry_run {
        match output {
            Output::Json => print_json(&json!({"dry_run": true, "certificate": v})),
            Output::Text => {
                println!("DRY RUN: nothing changed — create certificate: would issue {}{}", c.id, renews.as_ref().map(|r| format!(", renewing {r}")).unwrap_or_default());
                println!("{}", cert_line(&c, today));
            }
        }
        return Ok(true);
    }
    if let Some(r) = &renews {
        if let Some(old) = reg.certificates.iter_mut().find(|x| &x.id == r) {
            old.renewed_by = Some(c.id.clone());
        }
    }
    let line = cert_line(&c, today);
    reg.certificates.push(c);
    register::save(reg_dir, &reg)?;
    match output {
        Output::Json => print_json(&v),
        Output::Text => println!("issued {line}{}", renews.map(|r| format!("  (renews {r})")).unwrap_or_default()),
    }
    Ok(true)
}

pub fn revoke_certificate(reg_dir: &Path, id: &str, reason: &str, dry_run: bool, output: Output) -> Result<bool, String> {
    if reason.trim().is_empty() {
        return Err("--reason: why it is revoked is a must".into());
    }
    let _turn = (!dry_run).then(|| turn(reg_dir)).transpose()?;
    let mut reg = register::load(reg_dir)?;
    let today = register::today();
    let c = reg.certificates.iter_mut().find(|c| c.id.eq_ignore_ascii_case(id)).ok_or_else(|| format!("{id}: no such certificate — `aoex acpc list certificates` lists them"))?;
    if c.revoked.is_some() {
        return Err(format!("{}: revoked already", c.id));
    }
    let rev = Revocation { on: today, reason: reason.trim().into() };
    if dry_run {
        match output {
            Output::Json => print_json(&json!({"dry_run": true, "certificate": c.id, "revoked": rev})),
            Output::Text => println!("DRY RUN: nothing changed — revoke certificate: would revoke {} of {} ({})", c.id, c.holder, rev.reason),
        }
        return Ok(true);
    }
    c.revoked = Some(rev);
    let v = cert_json(c, today);
    let line = format!("revoked {} of {}", c.id, c.holder);
    register::save(reg_dir, &reg)?;
    match output {
        Output::Json => print_json(&v),
        Output::Text => println!("{line}"),
    }
    Ok(true)
}

pub fn list_certificates(reg_dir: &Path, holder: Option<&str>, partner: Option<&str>, certification: Option<&str>, state: Option<&str>, output: Output) -> Result<bool, String> {
    let reg = register::load(reg_dir)?;
    let today = register::today();
    let state = state.map(State::parse).transpose()?;
    let rows: Vec<&Certificate> = reg
        .certificates
        .iter()
        .filter(|c| holder.is_none_or(|h| c.holder == h))
        .filter(|c| partner.is_none_or(|p| c.partner.as_deref() == Some(p)))
        .filter(|c| certification.is_none_or(|x| c.certification.eq_ignore_ascii_case(x)))
        .filter(|c| state.is_none_or(|s| c.state(today) == s))
        .collect();
    match output {
        Output::Json => print_json(&Value::Array(rows.iter().map(|c| cert_json(c, today)).collect())),
        Output::Text => {
            for c in &rows {
                println!("{}", cert_line(c, today));
            }
            println!("{} certificate(s)", rows.len());
        }
    }
    Ok(true)
}

pub fn show_certificate(reg_dir: &Path, id: &str, output: Output) -> Result<bool, String> {
    let reg = register::load(reg_dir)?;
    let today = register::today();
    let c = reg.get(id).ok_or_else(|| format!("{id}: no such certificate — `aoex acpc list certificates` lists them"))?;
    match output {
        Output::Json => print_json(&cert_json(c, today)),
        Output::Text => {
            println!("{}  {}", c.id, c.state(today).as_str());
            println!("holder         {}", c.holder);
            println!("partner        {}", c.partner.as_deref().unwrap_or("-"));
            println!("certification  {}", c.certification);
            println!("exam           {} (seed {}, score {} %)", c.exam, c.seed, c.score);
            println!("tasks passed   {}", if c.tasks.is_empty() { "none asked".into() } else { c.tasks.join(", ") });
            println!("release line   {}", c.release_line.as_deref().unwrap_or("-"));
            println!("issued         {}", c.issued);
            println!("valid until    {}", c.valid_until);
            if let Some(r) = &c.renews {
                println!("renews         {r}");
            }
            if let Some(r) = &c.renewed_by {
                println!("renewed by     {r}");
            }
            if let Some(r) = &c.revoked {
                println!("revoked        {} — {}", r.on, r.reason);
            }
        }
    }
    Ok(true)
}

/// Why a certificate is due: expiring, expired, or proven on an older
/// release line than its exam's today.
pub(crate) fn due(cat: &Catalogue, c: &Certificate, today: NaiveDate, within: i64) -> Option<String> {
    let st = c.state(today);
    if matches!(st, State::Revoked | State::Superseded) {
        return None;
    }
    let days = (c.valid_until - today).num_days();
    if st == State::Expired {
        return Some(format!("expired {} day(s) ago", -days));
    }
    if days <= within {
        return Some(format!("expires in {days} day(s)"));
    }
    let now = cat.exam(&c.exam).and_then(|e| e.release_line.clone());
    match (&c.release_line, now) {
        (Some(was), Some(is)) if *was != is => Some(format!("proven on {was}, the exam tests {is}")),
        (None, Some(is)) => Some(format!("proven before release lines were named, the exam tests {is}")),
        _ => None,
    }
}

pub fn list_renewals(cat: &Catalogue, reg_dir: &Path, within: i64, partner: Option<&str>, output: Output) -> Result<bool, String> {
    let reg = register::load(reg_dir)?;
    let today = register::today();
    let rows: Vec<(&Certificate, String)> = reg
        .certificates
        .iter()
        .filter(|c| partner.is_none_or(|p| c.partner.as_deref() == Some(p)))
        .filter_map(|c| due(cat, c, today, within).map(|w| (c, w)))
        .collect();
    match output {
        Output::Json => print_json(&Value::Array(
            rows.iter()
                .map(|(c, w)| {
                    let mut v = cert_json(c, today);
                    v["due"] = json!(w);
                    v["recertification"] = json!(cat.certification(&c.certification).map(|x| x.recertification.trim().to_string()));
                    v
                })
                .collect(),
        )),
        Output::Text => {
            for (c, w) in &rows {
                println!("{}  — {w}", cert_line(c, today));
            }
            println!("{} certificate(s) due for renewal (notice {within} day(s))", rows.len());
        }
    }
    Ok(true)
}

fn standing(cat: &Catalogue, reg: &Register, partner: &str, today: NaiveDate) -> Value {
    let certs = cat.certifications.clone().unwrap_or_default();
    serde_json::to_value(register::tier(partner, reg, &certs, today)).unwrap_or(Value::Null)
}

pub fn list_partners(cat: &Catalogue, reg_dir: &Path, output: Output) -> Result<bool, String> {
    let reg = register::load(reg_dir)?;
    let today = register::today();
    let rows: Vec<Value> = reg.partners().iter().map(|p| standing(cat, &reg, p, today)).collect();
    match output {
        Output::Json => print_json(&Value::Array(rows)),
        Output::Text => {
            for r in &rows {
                let people: usize = r["people"].as_object().map(|m| m.values().filter_map(|v| v.as_array()).map(|a| a.len()).sum()).unwrap_or(0);
                println!("{:<20} tier {:<12} {people:>3} certificate(s) held", r["partner"].as_str().unwrap_or_default(), r["tier"].as_str().unwrap_or("none"));
            }
            println!("{} partner(s)", rows.len());
        }
    }
    Ok(true)
}

pub fn show_partner(cat: &Catalogue, reg_dir: &Path, partner: &str, output: Output) -> Result<bool, String> {
    register::valid_id("partner", partner)?;
    let reg = register::load(reg_dir)?;
    if !reg.partners().contains(partner) {
        return Err(format!("{partner}: no certificate names this partner — `aoex acpc list partners` lists them"));
    }
    let v = standing(cat, &reg, partner, register::today());
    match output {
        Output::Json => print_json(&v),
        Output::Text => {
            println!("{partner}  tier {}", v["tier"].as_str().unwrap_or("none"));
            for (cert, people) in v["people"].as_object().into_iter().flatten() {
                println!("  {cert:<10} {}", people.as_array().map(|a| a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", ")).unwrap_or_default());
            }
            if let Some(n) = v["next"].as_object() {
                let miss: Vec<String> = n["missing"].as_array().into_iter().flatten().map(|m| format!("{} more {}", m["people"], m["certification"].as_str().unwrap_or_default())).collect();
                println!("next tier {}: {}", n["tier"].as_str().unwrap_or_default(), miss.join(", "));
            }
        }
    }
    Ok(true)
}

pub fn export_badge(cat: &Catalogue, reg_dir: &Path, id: &str, key: Option<&str>, issuer: Issuer, out: Option<&Path>) -> Result<bool, String> {
    let reg = register::load(reg_dir)?;
    let today = register::today();
    let c = reg.get(id).ok_or_else(|| format!("{id}: no such certificate — `aoex acpc list certificates` lists them"))?;
    let st = c.state(today);
    if !st.holds() {
        return Err(format!("{}: {} — only a certificate that holds is issued as a badge", c.id, st.as_str()));
    }
    let cert = cat.certification(&c.certification).ok_or_else(|| format!("{}: the certification {} is not in the catalogue", c.id, c.certification))?;
    let vc = badge::credential(c, cert, &issuer);
    let text = match key.filter(|k| !k.is_empty()).map(badge::key_ref).transpose()? {
        None => serde_json::to_string_pretty(&vc).map_err(|e| e.to_string())?,
        Some(KeyRef::OpenBao(k)) => return Err(badge::openbao_not_ready(&k)),
        Some(KeyRef::File(p)) => {
            let pem = std::fs::read_to_string(&p).map_err(|e| format!("--key file:{}: {e}", p.display()))?;
            let kid = format!("{}#{}", issuer.id, p.file_stem().and_then(|s| s.to_str()).unwrap_or("key"));
            badge::sign(&vc, &pem, &kid)?
        }
    };
    match out {
        Some(f) => {
            if let Some(d) = f.parent().filter(|d| !d.as_os_str().is_empty()) {
                std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
            }
            std::fs::write(f, format!("{text}\n")).map_err(|e| format!("{}: {e}", f.display()))?;
            println!("wrote {} ({})", f.display(), if text.starts_with('{') { "unsigned" } else { "VC-JWT" });
        }
        None => println!("{text}"),
    }
    Ok(true)
}

pub fn verify_badge(reg_dir: &Path, file: &Path, public_key: Option<&Path>, output: Output) -> Result<bool, String> {
    let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let pem = public_key.map(|p| std::fs::read_to_string(p).map_err(|e| format!("--public-key {}: {e}", p.display()))).transpose()?;
    let reg = register::load(reg_dir)?;
    let v = badge::verify(&text, pem.as_deref(), Some(&reg), register::today())?;
    match output {
        Output::Json => print_json(&serde_json::to_value(&v).unwrap_or(Value::Null)),
        Output::Text => {
            println!("{}  {}", v.credential, if v.verified { "VERIFIED" } else { "NOT VERIFIED" });
            println!("signed     {}{}", v.signed, v.signature.map(|s| format!(" (signature {})", if s { "holds" } else { "fails" })).unwrap_or_default());
            println!("valid      {} to {}", v.valid_from, v.valid_until);
            println!("register   {}", v.register.as_deref().unwrap_or("-"));
            for p in &v.problems {
                println!("  - {p}");
            }
        }
    }
    Ok(v.verified)
}
