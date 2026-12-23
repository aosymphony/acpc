//! ITEM STATISTICS — how the exam's questions behave, from the answer
//! sheets graded against them (`aoex acpc report items`).
//!
//! Every sheet of the exam in a directory (`*.yaml`, `*.yml`, `*.json`) is
//! graded against the paper its seed draws (`acds_lib::exam::grade`); per
//! question: how often it was drawn, its DIFFICULTY (the share answered
//! right, p), its DISCRIMINATION (the upper-lower index: p among the best
//! 27 % of sheets by score minus p among the weakest 27 %) and the flags an
//! item review acts on — too easy (p > 0.90), too hard (p < 0.20), not
//! discriminating (D < 0.10, at 10 sheets or more), never drawn; per pool:
//! the questions, how often they were drawn, the mean difficulty (the pool
//! balance). Nothing is written.

use std::collections::BTreeMap;
use std::path::Path;

use acds_lib::exam::{self, Sheet};
use acds_lib::render::{print_json, Output};
use acds_lib::Catalogue;
use serde::Serialize;
use serde_json::json;

#[derive(Debug, Clone, Serialize)]
pub struct Item {
    pub question: String,
    pub pool: String,
    pub drawn: usize,
    pub right: usize,
    /// right / drawn; None = never drawn.
    pub difficulty: Option<f64>,
    /// p(upper 27 %) − p(lower 27 %); None = too few sheets drew it.
    pub discrimination: Option<f64>,
    pub flags: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PoolStat {
    pub pool: String,
    pub questions: usize,
    pub drawn: usize,
    pub mean_difficulty: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub exam: String,
    pub sheets: usize,
    pub passed: usize,
    pub mean_score: Option<f64>,
    pub skipped: Vec<String>,
    pub items: Vec<Item>,
    pub pools: Vec<PoolStat>,
}

fn round(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

/// The statistics of `exam_id` over the sheets in `dir`.
pub fn analyse(cat: &Catalogue, exam_id: &str, dir: &Path) -> Result<Report, String> {
    let ex = cat.exam(exam_id).ok_or_else(|| format!("{exam_id}: no such exam — `aoex acpc list certifications` names each certification's exam"))?;
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .map_err(|e| format!("--sheets {}: {e}", dir.display()))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|x| x.to_str()).is_some_and(|x| matches!(x, "yaml" | "yml" | "json")))
        .collect();
    files.sort();
    // per sheet: its score and, per question drawn, right or not
    let mut graded: Vec<(u32, BTreeMap<String, bool>)> = Vec::new();
    let mut skipped = Vec::new();
    let mut passed = 0;
    for f in &files {
        let name = f.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_string();
        let Ok(text) = std::fs::read_to_string(f) else {
            skipped.push(format!("{name}: unreadable"));
            continue;
        };
        let sheet: Sheet = match serde_yaml::from_str(&text) {
            Ok(s) => s,
            Err(_) => {
                skipped.push(format!("{name}: not an answer sheet"));
                continue;
            }
        };
        if !sheet.exam.eq_ignore_ascii_case(&ex.id) {
            skipped.push(format!("{name}: answers {}", sheet.exam));
            continue;
        }
        let g = exam::grade(ex, &sheet)?;
        let paper = exam::draw(ex, sheet.seed)?;
        let per: BTreeMap<String, bool> = paper.questions.iter().map(|q| (q.id.clone(), !g.wrong.contains(&q.id) && !g.unanswered.contains(&q.id))).collect();
        if g.passed {
            passed += 1;
        }
        graded.push((g.score, per));
    }
    let n = graded.len();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(graded[i].0));
    let k = ((n as f64) * 0.27).round() as usize;
    let (upper, lower): (Vec<usize>, Vec<usize>) = if k == 0 { (vec![], vec![]) } else { (order[..k].to_vec(), order[n - k..].to_vec()) };
    let p_in = |group: &[usize], q: &str| -> Option<f64> {
        let drew: Vec<bool> = group.iter().filter_map(|&i| graded[i].1.get(q).copied()).collect();
        if drew.is_empty() {
            None
        } else {
            Some(drew.iter().filter(|r| **r).count() as f64 / drew.len() as f64)
        }
    };
    let mut items = Vec::new();
    let mut pools = Vec::new();
    for pool in &ex.pools {
        let mut ps = Vec::new();
        let mut pool_drawn = 0;
        for q in &pool.questions {
            let drew: Vec<bool> = graded.iter().filter_map(|(_, m)| m.get(&q.id).copied()).collect();
            let right = drew.iter().filter(|r| **r).count();
            let difficulty = if drew.is_empty() { None } else { Some(round(right as f64 / drew.len() as f64)) };
            let discrimination = match (p_in(&upper, &q.id), p_in(&lower, &q.id)) {
                (Some(u), Some(l)) => Some(round(u - l)),
                _ => None,
            };
            let mut flags = Vec::new();
            match difficulty {
                None => flags.push("never drawn".to_string()),
                Some(p) if p > 0.90 => flags.push("too easy".into()),
                Some(p) if p < 0.20 => flags.push("too hard".into()),
                _ => {}
            }
            if n >= 10 && discrimination.is_some_and(|d| d < 0.10) {
                flags.push("not discriminating".into());
            }
            if let Some(p) = difficulty {
                ps.push(p);
            }
            pool_drawn += drew.len();
            items.push(Item { question: q.id.clone(), pool: pool.id.clone(), drawn: drew.len(), right, difficulty, discrimination, flags });
        }
        pools.push(PoolStat {
            pool: pool.id.clone(),
            questions: pool.questions.len(),
            drawn: pool_drawn,
            mean_difficulty: if ps.is_empty() { None } else { Some(round(ps.iter().sum::<f64>() / ps.len() as f64)) },
        });
    }
    let mean_score = if n == 0 { None } else { Some(round(graded.iter().map(|(s, _)| *s as f64).sum::<f64>() / n as f64)) };
    Ok(Report { exam: ex.id.clone(), sheets: n, passed, mean_score, skipped, items, pools })
}

pub fn report_items(cat: &Catalogue, exam_id: &str, dir: &Path, output: Output) -> Result<bool, String> {
    let r = analyse(cat, exam_id, dir)?;
    match output {
        Output::Json => print_json(&json!(r)),
        Output::Text => {
            let f = |x: Option<f64>| x.map(|v| format!("{v:.2}")).unwrap_or_else(|| "-".into());
            println!("{}  {} sheet(s), {} passed, mean score {}", r.exam, r.sheets, r.passed, r.mean_score.map(|m| format!("{m:.1} %")).unwrap_or_else(|| "-".into()));
            for i in &r.items {
                println!("{:<28} {:<14} drawn {:>4}  p {:>5}  D {:>5}  {}", i.question, i.pool, i.drawn, f(i.difficulty), f(i.discrimination), i.flags.join(", "));
            }
            for p in &r.pools {
                println!("pool {:<14} {:>3} question(s)  drawn {:>5}  mean p {}", p.pool, p.questions, p.drawn, f(p.mean_difficulty));
            }
            for s in &r.skipped {
                println!("skipped {s}");
            }
        }
    }
    Ok(true)
}
