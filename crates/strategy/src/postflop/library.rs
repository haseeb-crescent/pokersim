//! The pre-solve library: every heads-up flop line of the preflop charts, every canonical flop,
//! and the order `presolve` solves them in. The measurement binaries sample their spots from the
//! same list, so "a pre-solve spot" means the same thing in both.

use super::spot::SuitPerm;
use crate::preflop::charts::Charts;
use crate::preflop::game::*;
use engine::card::*;
use std::collections::HashMap;

/// Probability of each heads-up flop terminal under the charts (independent ranges).
pub fn lines(charts: &Charts, tree: &Tree) -> Vec<(String, f64, [usize; 2], i32, i32)> {
    let mut out = Vec::new();
    for n in &tree.nodes {
        let Node::Terminal { kind: TermKind::Flop, contrib, live, key, .. } = n else { continue };
        if live.len() != 2 {
            continue;
        }
        let codes: Vec<&str> = key.split('-').collect();
        let mut prob = 1.0f64;
        let mut prefix: Vec<&str> = Vec::new();
        for c in &codes {
            let pk = prefix.join("-");
            if let Some(cn) = charts.nodes.get(&pk) {
                let r = charts.range_along(&pk, cn.player);
                let ai = cn.actions.iter().position(|a| a == c).unwrap();
                let (mut num, mut den) = (0.0, 0.0);
                for h in 0..NUM_CLASSES {
                    let w = class_combo_count(h) as f64 * r[h] as f64;
                    num += w * cn.freq[ai][h] as f64;
                    den += w;
                }
                prob *= if den > 0.0 { num / den } else { 0.0 };
            }
            prefix.push(c);
        }
        let mut pl = live.clone();
        pl.sort_by_key(|&p| postflop_rank(p));
        let pot: i32 = contrib.iter().sum();
        let stack = STACK - contrib[pl[0]].max(contrib[pl[1]]);
        out.push((key.clone(), prob, [pl[0], pl[1]], pot, stack));
    }
    out.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    out
}

/// The 1,755 canonical flops with their share of all 22,100 flops.
pub fn flops() -> Vec<([Card; 3], f64)> {
    let mut map: HashMap<Vec<Card>, ([Card; 3], u32)> = HashMap::new();
    for a in 0..52u8 {
        for b in a + 1..52 {
            for c in b + 1..52 {
                let mut best: Option<Vec<Card>> = None;
                for p in SuitPerm::all() {
                    let mut f = vec![p.card(a), p.card(b), p.card(c)];
                    f.sort();
                    if best.as_ref().map_or(true, |x| f < *x) {
                        best = Some(f);
                    }
                }
                let k = best.unwrap();
                map.entry(k.clone()).or_insert(([k[0], k[1], k[2]], 0)).1 += 1;
            }
        }
    }
    let mut v: Vec<([Card; 3], f64)> = map.into_values().map(|(f, n)| (f, n as f64 / 22100.0)).collect();
    v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
    v
}

/// Typical solve time (s) by starting pot: limped, single-raised, 3-bet, 4-bet.
pub fn typical_cost(pot: i32) -> f64 {
    match pot {
        p if p <= 300 => 100.0,
        p if p <= 900 => 30.0,
        p if p <= 3000 => 7.0,
        _ => 3.0,
    }
}

/// Jobs (priority, line index, flop index), ordered by (line reach x flop frequency) divided by
/// the typical solve time.
pub fn jobs(lines: &[(String, f64, [usize; 2], i32, i32)], flops: &[([Card; 3], f64)]) -> Vec<(f64, usize, usize)> {
    let mut jobs: Vec<(f64, usize, usize)> = Vec::new();
    for (li, l) in lines.iter().enumerate() {
        for (fi, f) in flops.iter().enumerate() {
            jobs.push((l.1 * f.1 / typical_cost(l.3), li, fi));
        }
    }
    jobs.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    jobs
}
