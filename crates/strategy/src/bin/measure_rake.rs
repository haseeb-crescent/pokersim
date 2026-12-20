//! Splits the bb/hand that the six seats' EVs lose in the 100bb abstract preflop game.
//! Measurement only: nothing here is used by the app.
//!
//! Walks the tree with the shipped charts and the same terminal formulas as `Solver::terminal`
//! (`crates/strategy/src/preflop/cfr.rs`), and books every chip at every terminal:
//!
//! - (a) rake on preflop all-ins: probability x rake, exact.
//! - (b) expected postflop rake in flop pots: probability x pot x rake share. The share of the
//!   starting pot is measured per pot type, from postflop-solver solves of the calibration
//!   spots, as the pot minus both players' EVs.
//! - (c) the flop formula's shortfall: probability x (pot - rake) minus what `R x equity x pot`
//!   hands the players. (b) + (c) is exact; only the line between them rests on the solves.
//! - leftover: (d) card removal, since live players' chips are weighted by card-compatible hand
//!   pairs while folded players' chips are weighted by independent ranges, and (e) three-way
//!   all-in shares that do not add up to exactly one pot.
//!
//! usage: measure_rake solve [--only SPOT_INDEX,..] | report
use engine::card::*;
use engine::Range;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use strategy::postflop::*;
use strategy::preflop::calibrate::{find_terminal, CAL_FLOPS, CAL_SPOTS};
use strategy::preflop::cfr::{Realization, Role};
use strategy::preflop::charts::Charts;
use strategy::preflop::equity_table::EquityTable;
use strategy::preflop::game::*;

const H: usize = NUM_CLASSES;
type Reach = [[f64; H]; NP];
const RAKE_PCT: f64 = 0.05;
const RAKE_CAP: f64 = 300.0;
const TARGET: SolveTargets = SolveTargets { target_pct: 0.5, max_secs: 600.0, background: false };

/// What happens to the chips at one terminal, in chips per hand dealt.
struct Term {
    key: String,
    kind: TermKind,
    pot_type: PotType,
    live: usize,
    /// probability with card removal between the live players (mean over players three-way)
    prob: f64,
    pot: f64,
    /// what the players are charged, and what the formula hands back
    paid_in: f64,
    paid_out: f64,
    allin_rake: f64,
}

impl Term {
    /// prob x pot: the pot the live players play for
    fn pot_mass(&self) -> f64 {
        self.prob * self.pot
    }
    /// (d) that pot minus the chips charged for it
    fn removal(&self) -> f64 {
        self.pot_mass() - self.paid_in
    }
    /// prob x pot minus rake on all-ins minus what is handed back
    fn shortfall(&self) -> f64 {
        self.pot_mass() - self.allin_rake - self.paid_out
    }
}

struct Walk<'a> {
    tree: &'a Tree,
    charts: &'a Charts,
    real: &'a Realization,
    w: [f64; H],
    ek: Vec<f64>,
    kk: Vec<f64>,
    seat_ev: [f64; NP],
    terms: Vec<Term>,
}

fn matvec(m: &[f64], v: &[f64; H]) -> [f64; H] {
    let mut out = [0.0; H];
    for a in 0..H {
        out[a] = (0..H).map(|b| m[a * H + b] * v[b]).sum();
    }
    out
}

impl Walk<'_> {
    fn mass(&self, r: &[f64; H]) -> f64 {
        (0..H).map(|h| self.w[h] * r[h]).sum()
    }

    fn go(&mut self, id: usize, reach: &Reach) {
        let tree = self.tree;
        match &tree.nodes[id] {
            Node::Terminal { kind, contrib, live, level, key } => self.terminal(key, *kind, contrib, live, *level, reach),
            Node::Decision { player, children, key, .. } => {
                let charts = self.charts;
                let n = &charts.nodes[key];
                for (i, &c) in children.iter().enumerate() {
                    let mut r = Box::new(*reach);
                    for h in 0..H {
                        // chart frequencies are rounded to 3 decimals: renormalise
                        let s: f64 = n.freq.iter().map(|f| f[h] as f64).sum();
                        r[*player][h] *= n.freq[i][h] as f64 / s;
                    }
                    self.go(c, &r);
                }
            }
        }
    }

    /// The formulas of `Solver::terminal`, summed over each player's hands.
    fn terminal(&mut self, key: &str, kind: TermKind, contrib: &[i32; NP], live: &[usize], level: u8, reach: &Reach) {
        let pot: f64 = contrib.iter().map(|&c| c as f64).sum();
        let m: Vec<f64> = (0..NP).map(|j| self.mass(&reach[j])).collect();
        let all: f64 = m.iter().product();
        let folded: f64 = (0..NP).filter(|j| !live.contains(j)).map(|j| m[j]).product();
        let mut paid_in = 0.0;
        for i in (0..NP).filter(|i| !live.contains(i)) {
            self.seat_ev[i] -= contrib[i] as f64 * all;
            paid_in += contrib[i] as f64 * all;
        }
        let rake = (RAKE_PCT * pot).min(RAKE_CAP);
        let (mut paid_out, mut probs) = (0.0, Vec::new());
        // (seat, card-compatible mass per hand, gross winnings per hand incl. that mass)
        let mut book = |s: &mut Self, x: usize, mass: &[f64; H], gross: &[f64; H]| {
            let wr = |h: usize| s.w[h] * reach[x][h] * folded;
            let p: f64 = (0..H).map(|h| wr(h) * mass[h]).sum();
            let g: f64 = (0..H).map(|h| wr(h) * gross[h]).sum();
            let c = contrib[x] as f64;
            s.seat_ev[x] += g - c * p;
            paid_in += c * p;
            paid_out += g;
            probs.push(p);
        };
        match kind {
            TermKind::Fold => {
                let w = live[0];
                let (c, g) = (contrib[w] as f64 * all, pot * all);
                self.seat_ev[w] += g - c;
                paid_in += c;
                paid_out += g;
                probs.push(all);
            }
            _ if live.len() == 2 => {
                for (x, y) in [(live[0], live[1]), (live[1], live[0])] {
                    let s1 = matvec(&self.ek, &reach[y]);
                    let s0 = matvec(&self.kk, &reach[y]);
                    let mut gross = [0.0; H];
                    let role = Role { pot: pot_type(level), ip: postflop_rank(x) > postflop_rank(y) };
                    for h in 0..H {
                        gross[h] = if kind == TermKind::AllIn { s1[h] * (pot - rake) } else { self.real.get(role)[h] * s1[h] * pot };
                    }
                    book(self, x, &s0, &gross);
                }
            }
            _ => {
                let mut q: Vec<[f64; H]> = Vec::new();
                let mut mm: Vec<[f64; H]> = Vec::new();
                for &x in live {
                    let (mut qx, mut mx) = ([1.0; H], [1.0; H]);
                    for &y in live.iter().filter(|&&y| y != x) {
                        let s1 = matvec(&self.ek, &reach[y]);
                        let s0 = matvec(&self.kk, &reach[y]);
                        for h in 0..H {
                            qx[h] *= if s0[h] > 0.0 { s1[h] / s0[h] } else { 0.5 };
                            mx[h] *= s0[h];
                        }
                    }
                    q.push(qx);
                    mm.push(mx);
                }
                let z: f64 = live
                    .iter()
                    .enumerate()
                    .map(|(k, &x)| (0..H).map(|h| self.w[h] * reach[x][h] * q[k][h]).sum::<f64>() / self.mass(&reach[x]).max(1e-12))
                    .sum::<f64>()
                    .max(1e-9);
                let mut order = live.to_vec();
                order.sort_by_key(|&x| postflop_rank(x));
                for (k, &x) in live.iter().enumerate() {
                    let seat = [0.90, 0.97, 1.05][order.iter().position(|&y| y == x).unwrap().min(2)];
                    let r = self.real.get(Role { pot: pot_type(level), ip: true });
                    let mean = r.iter().sum::<f64>() / H as f64;
                    let mut gross = [0.0; H];
                    for h in 0..H {
                        let share = q[k][h] / z;
                        gross[h] = mm[k][h] * if kind == TermKind::AllIn { share * (pot - rake) } else { seat * (r[h] / mean) * 0.95 * share * pot };
                    }
                    book(self, x, &mm[k], &gross);
                }
            }
        }
        let prob = probs.iter().sum::<f64>() / probs.len() as f64;
        let allin_rake = if kind == TermKind::AllIn { prob * rake } else { 0.0 };
        self.terms.push(Term { key: key.to_string(), kind, pot_type: pot_type(level), live: live.len(), prob, pot, paid_in, paid_out, allin_rake });
    }
}

fn walk<'a>(tree: &'a Tree, charts: &'a Charts, real: &'a Realization, eq: &EquityTable) -> Walk<'a> {
    let mut w = [0.0; H];
    let (mut ek, mut kk) = (vec![0.0; H * H], vec![0.0; H * H]);
    for a in 0..H {
        w[a] = class_combo_count(a) as f64 / 1326.0;
        for b in 0..H {
            kk[a * H + b] = eq.k(a, b) as f64 / 1225.0;
            ek[a * H + b] = kk[a * H + b] * eq.eq(a, b) as f64;
        }
    }
    let mut s = Walk { tree, charts, real, w, ek, kk, seat_ev: [0.0; NP], terms: Vec::new() };
    s.go(0, &Box::new([[1.0; H]; NP]));
    s
}

struct Cal {
    name: &'static str,
    key: &'static str,
    pot_type: PotType,
    pot: i32,
    specs: Vec<SpotSpec>,
}

/// The calibration spots and flops with the shipped charts' ranges and the calibration tree.
fn calibration_spots(tree: &Tree, charts: &Charts) -> Vec<Cal> {
    CAL_SPOTS
        .iter()
        .map(|s| {
            let Node::Terminal { contrib, live, level, .. } = &tree.nodes[find_terminal(tree, s.key).unwrap()] else { unreachable!() };
            let mut pl = live.clone();
            pl.sort_by_key(|&p| postflop_rank(p));
            let pot = contrib.iter().sum();
            let stack = tree.stack - contrib[pl[0]].max(contrib[pl[1]]);
            let specs = CAL_FLOPS
                .iter()
                .map(|f| {
                    let board = cards_from_str(f).unwrap();
                    let mut ranges = [Range::from_grid(&charts.range_along(s.key, pl[0])), Range::from_grid(&charts.range_along(s.key, pl[1]))];
                    ranges.iter_mut().for_each(|r| r.remove_dead(mask_of(&board)));
                    SpotSpec { board, ranges, pot, stack, depth: tree.stack, preset: TreePreset::Calibration, rake_pct: RAKE_PCT, rake_cap: RAKE_CAP, extra_lines: vec![], locks: vec![], bunching: None }
                })
                .collect();
            Cal { name: s.name, key: s.key, pot_type: pot_type(*level), pot, specs }
        })
        .collect()
}

fn mean_se(v: &[f64]) -> (f64, f64) {
    let n = v.len() as f64;
    let m = v.iter().sum::<f64>() / n;
    let var = v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0).max(1.0);
    (m, (var / n).sqrt())
}

fn bb(chips: f64) -> f64 {
    chips / 100.0
}

/// (b) and (c) given a rake share per pot type, per group of flop terminals.
fn split(terms: &[Term], share: &BTreeMap<String, f64>) -> (f64, f64, Vec<Value>) {
    let mut groups: BTreeMap<(String, usize), Vec<&Term>> = BTreeMap::new();
    for t in terms.iter().filter(|t| t.kind == TermKind::Flop) {
        groups.entry((format!("{:?}", t.pot_type), t.live)).or_default().push(t);
    }
    let (mut b, mut c, mut rows) = (0.0, 0.0, Vec::new());
    for ((pt, live), ts) in &groups {
        let sum = |f: &dyn Fn(&Term) -> f64| ts.iter().map(|t| f(t)).sum::<f64>();
        let (prob, mass, short) = (sum(&|t| t.prob), sum(&|t| t.pot_mass()), sum(&|t| t.shortfall()));
        let rake = mass * share[pt];
        b += rake;
        c += short - rake;
        rows.push(json!({
            "pot_type": pt, "players": live, "lines": ts.len(), "share_of_hands_pct": 100.0 * prob, "average_pot_bb": bb(mass / prob),
            "formula_pays_out_pct_of_pot": 100.0 * (1.0 - short / mass), "total_shortfall_bb_per_hand": bb(short),
            "rake_share_pct_of_pot": 100.0 * share[pt], "b_expected_rake_bb_per_hand": bb(rake), "c_unreturned_bb_per_hand": bb(short - rake),
        }));
    }
    (bb(b), bb(c), rows)
}

fn report(root: &Path, tree: &Tree, charts: &Charts, cals: &[Cal], cache: &Arc<SolveCache>) -> anyhow::Result<()> {
    let data = root.join("data/preflop");
    let real: Realization = serde_json::from_str(&std::fs::read_to_string(data.join("realization.json"))?)?;
    let eq = EquityTable::load(&data.join("equity169.bin"))?;
    let w = walk(tree, charts, &real, &eq);
    let total_prob: f64 = w.terms.iter().map(|t| t.prob).sum();
    println!("seat EVs (bb/hand): recomputed {:.5?}, shipped {:.5?}", w.seat_ev.map(bb), charts.meta.ev_bb);

    // the rake share of each calibration spot
    let (mut spots, mut missing) = (Vec::new(), Vec::new());
    let mut by_type: BTreeMap<String, Vec<(f64, f64, f64, usize)>> = BTreeMap::new();
    for c in cals {
        let (mut shares, mut expl) = (Vec::new(), Vec::new());
        for (spec, flop) in c.specs.iter().zip(CAL_FLOPS) {
            if !cache.contains(&spec.permuted(spec.canonical_perm()).key()) {
                missing.push(format!("{} {flop}", c.name));
                continue;
            }
            let s = Spot::start(spec.clone(), cache.clone(), TARGET);
            shares.push(root_rake_share(&s, c.pot));
            expl.push(s.status().exploitability_pct as f64);
        }
        let t = w.terms.iter().find(|t| t.key == c.key).unwrap();
        if shares.is_empty() {
            continue;
        }
        let (m, se) = mean_se(&shares);
        by_type.entry(format!("{:?}", c.pot_type)).or_default().push((t.pot_mass(), m, se, shares.len()));
        spots.push(json!({
            "spot": c.name, "preflop": c.key, "pot_type": format!("{:?}", c.pot_type), "pot_bb": bb(c.pot as f64), "share_of_hands_pct": 100.0 * t.prob,
            "flops_solved": shares.len(), "rake_share_pct_of_pot": 100.0 * m, "standard_error": 100.0 * se,
            "min": 100.0 * shares.iter().cloned().fold(f64::MAX, f64::min), "max": 100.0 * shares.iter().cloned().fold(0.0, f64::max),
            "formula_pays_out_pct_of_pot": 100.0 * t.paid_out / t.pot_mass(), "solver_pays_out_pct_of_pot": 100.0 * (1.0 - m),
            "worst_exploitability_pct": expl.iter().cloned().fold(0.0, f64::max),
        }));
    }
    // per pot type: spots weighted by how many chips reach them
    let mut share = BTreeMap::new();
    let mut types = BTreeMap::new();
    for (pt, v) in &by_type {
        let t: f64 = v.iter().map(|x| x.0).sum();
        let m = v.iter().map(|x| x.0 * x.1).sum::<f64>() / t;
        let se = v.iter().map(|x| (x.0 / t * x.2).powi(2)).sum::<f64>().sqrt();
        let plain = v.iter().map(|x| x.1).sum::<f64>() / v.len() as f64;
        share.insert(pt.clone(), m);
        types.insert(pt.clone(), json!({"spots": v.len(), "solves": v.iter().map(|x| x.3).sum::<usize>(), "rake_share_pct_of_pot": 100.0 * m, "standard_error": 100.0 * se, "unweighted_mean": 100.0 * plain}));
    }
    anyhow::ensure!(share.len() == 4, "need solves for every pot type; missing {missing:?}");
    let (b, c, rows) = split(&w.terms, &share);
    let sum = |f: &dyn Fn(&Term) -> bool, g: &dyn Fn(&Term) -> f64| bb(w.terms.iter().filter(|t| f(t)).map(g).sum());
    let a = sum(&|_| true, &|t| t.allin_rake);
    let d = sum(&|_| true, &|t| t.removal());
    let e = sum(&|t| t.kind == TermKind::AllIn, &|t| t.shortfall());
    let ev: f64 = w.seat_ev.iter().map(|x| bb(*x)).sum();
    let shipped: f64 = charts.meta.ev_bb.iter().sum();
    let allins: Vec<Value> = [2usize, 3]
        .iter()
        .map(|&n| {
            let f = |t: &Term| t.kind == TermKind::AllIn && t.live == n;
            let p: f64 = w.terms.iter().filter(|t| f(t)).map(|t| t.prob).sum();
            json!({"players": n, "share_of_hands_pct": 100.0 * p, "average_pot_bb": sum(&f, &|t| t.pot_mass()) / p, "rake_bb_per_hand": sum(&f, &|t| t.allin_rake)})
        })
        .collect();
    // the same split with the rake shares of the question 1 reference solves (live flop tree)
    let alt = std::fs::read_to_string(root.join("data/measurements/q1_live_vs_precise.json")).ok().and_then(|s| {
        let q1: Value = serde_json::from_str(&s).ok()?;
        let mut v: BTreeMap<String, Vec<f64>> = BTreeMap::new();
        for s in q1["spots"].as_array()? {
            let pt = match s["pot_type"].as_str()? { "Limped" => "Limped", "SRP" => "Single", "3BP" => "ThreeBet", _ => "FourBet" };
            v.entry(pt.into()).or_default().push(s["expected_rake_pct_pot"].as_f64()? / 100.0);
        }
        let share: BTreeMap<String, f64> = v.iter().map(|(k, x)| (k.clone(), mean_se(x).0)).collect();
        if share.len() < 4 { return None; }
        let (b, c, _) = split(&w.terms, &share);
        Some(json!({"spots": v.iter().map(|(k, x)| (k.clone(), x.len())).collect::<BTreeMap<_, _>>(), "rake_share_pct_of_pot": share.iter().map(|(k, x)| (k.clone(), 100.0 * x)).collect::<BTreeMap<_, _>>(), "b_expected_postflop_rake": b, "c_formula_shortfall": c}))
    });
    let out = json!({
        "units": "bb per hand, summed over the six seats; losses are positive except where signed",
        "seat_ev_sum_shipped_meta": shipped, "seat_ev_sum_recomputed_from_charts": ev,
        "seat_ev_shipped_meta": charts.meta.ev_bb, "seat_ev_recomputed_from_charts": w.seat_ev.map(bb),
        "loss": {
            "a_rake_on_preflop_allins": a, "b_expected_postflop_rake": b, "c_formula_shortfall": c,
            "d_card_removal_bookkeeping": -d, "e_three_way_allin_shares": e,
            "sum": a + b + c - d + e, "minus_seat_ev_sum": -ev, "difference": a + b + c - d + e + ev,
            "b_plus_c_exact": b + c, "b_standard_error": rows_se(&w.terms, &by_type),
        },
        "terminal_probability_sum": total_prob,
        "allins": allins, "flop_pots": rows, "rake_share_by_pot_type": types, "calibration_spots": spots, "calibration_solves_missing": missing,
        "alternative_with_question1_rake_shares": alt,
    });
    let dir = root.join("data/measurements");
    std::fs::create_dir_all(&dir)?;
    std::fs::write(dir.join("q3_rake_split.json"), serde_json::to_string_pretty(&out)? + "\n")?;
    println!("{}", serde_json::to_string_pretty(&out)?);
    Ok(())
}

/// Standard error of (b) from the flop-to-flop spread of the measured shares.
fn rows_se(terms: &[Term], by_type: &BTreeMap<String, Vec<(f64, f64, f64, usize)>>) -> f64 {
    let mut var = 0.0;
    for (pt, v) in by_type {
        let t: f64 = v.iter().map(|x| x.0).sum();
        let se = v.iter().map(|x| (x.0 / t * x.2).powi(2)).sum::<f64>().sqrt();
        let mass: f64 = terms.iter().filter(|x| x.kind == TermKind::Flop && format!("{:?}", x.pot_type) == *pt).map(|x| x.pot_mass()).sum();
        var += (bb(mass) * se).powi(2);
    }
    var.sqrt()
}

/// Expected rake as a share of the starting pot: the pot minus both players' EVs at the root.
fn root_rake_share(s: &Spot, pot: i32) -> f64 {
    s.with_game(|g| {
        g.back_to_root();
        g.cache_normalized_weights();
        let ev = |p: usize| {
            let (w, v) = (g.normalized_weights(p), g.expected_values(p));
            let t: f64 = w.iter().map(|&x| x as f64).sum();
            w.iter().zip(&v).map(|(&w, &v)| w as f64 * v as f64).sum::<f64>() / t
        };
        1.0 - (ev(0) + ev(1)) / pot as f64
    })
    .unwrap()
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize()?;
    let charts = Charts::load(&root.join("data/preflop/charts.json"))?;
    let tree = Tree::build();
    let cals = calibration_spots(&tree, &charts);
    let cache = Arc::new(SolveCache::new(root.join("data/cache/measurements/calibration")));
    match args.first().map(|s| s.as_str()) {
        Some("solve") => {
            let only: Option<Vec<usize>> = args.iter().position(|a| a == "--only").map(|i| args[i + 1].split(',').map(|x| x.parse().unwrap()).collect());
            for (i, c) in cals.iter().enumerate().filter(|(i, _)| only.as_ref().map_or(true, |o| o.contains(i))) {
                for (spec, flop) in c.specs.iter().zip(CAL_FLOPS) {
                    if cache.contains(&spec.permuted(spec.canonical_perm()).key()) {
                        continue;
                    }
                    let s = Spot::start(spec.clone(), cache.clone(), TARGET);
                    let st = s.wait_final(Duration::from_secs(3600));
                    anyhow::ensure!(st.error.is_none(), "{} {flop}: {:?}", c.name, st.error);
                    println!("[{i}] {:<16} {flop} {:>6.1}s {:>4} it {:.3}% pot  rake {:.2}% of pot", c.name, st.elapsed_ms as f64 / 1000.0, st.iterations, st.exploitability_pct, 100.0 * root_rake_share(&s, c.pot));
                }
            }
            Ok(())
        }
        Some("report") => report(&root, &tree, &charts, &cals, &cache),
        _ => anyhow::bail!("usage: measure_rake solve [--only SPOT_INDEX,..] | report"),
    }
}
