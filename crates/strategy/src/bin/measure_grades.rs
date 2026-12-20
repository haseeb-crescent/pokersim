//! Measures how much flop grades depend on the solver's shortcuts. Measurement only: nothing
//! here is used by the app.
//!
//! Question 1: each spot is solved twice with the exact live spec, once with the live stopping
//! rule (`SolveTargets::for_preset(Flop)`) and once to 0.1% of pot (at most 10 minutes). Every
//! (hand, action) at every flop decision is graded from both solves, with the same function and
//! inputs as `grade_postflop` in `crates/server/src/coach.rs`.
//!
//! Question 2: a subset is also solved with a richer tree, in which the turn and river get the
//! menus and raise caps of the turn and river re-solves. The flop menu is unchanged, so flop
//! nodes line up one to one. A control solves the same spots with the live tree to 0.05%, which
//! shows how far grades move from leftover solver error alone.
//!
//! Question 4: in the live solve, a hand that took an action the solver never takes with it has
//! zero reach, and so no EVs, for the rest of the flop. On the spots with the most such
//! decisions, each line is re-solved with the coach's tremble (`tremble_locks` on the live
//! solve, to 0.1% of pot), and the decisions are graded from that.
//!
//! Spots are a fixed sample of the pre-solve priority list (`strategy::postflop::library`): per
//! pot type, systematic sampling down the list with probability proportional to line reach x
//! flop frequency. Taking the head of the list instead would give only low rainbow boards, since
//! ties are broken by card order.
//!
//! Solves go to `data/cache/measurements/<kind>` (not committed) and are skipped when present, so
//! the run can be stopped and restarted.
//!
//! usage: measure_grades plan | solve [live|precise|rich|tight|tremble ...] [--mem-gb G] [--only ID,ID] | report | report-tremble
use engine::card::*;
use engine::Range;
use postflop_solver as ps;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use strategy::coach::grade::label_from_ev;
use strategy::postflop::hand::FLOOR;
use strategy::postflop::library::{flops, jobs, lines};
use strategy::postflop::locked::tremble_locks;
use strategy::postflop::*;
use strategy::preflop::charts::Charts;
use strategy::preflop::game::*;

/// (pot type, spots, smallest line reach). 0.002 is presolve's default cut; every 4-bet line
/// is rarer than that, so they come from the same order with a lower `--min-reach`.
const PLAN: [(&str, usize, f64); 4] = [("SRP", 32, 0.002), ("3BP", 24, 0.002), ("4BP", 12, 0.0005), ("Limped", 12, 0.002)];
/// spots per pot type that also get the rich tree and the control
const RICH: [(&str, usize); 2] = [("SRP", 10), ("3BP", 10)];
/// spots re-solved with the tremble: those with the most zero-reach hand decisions
const TREMBLE_SPOTS: usize = 10;
const PRECISE: SolveTargets = SolveTargets { target_pct: 0.1, max_secs: 600.0, background: false };
const RICH_TARGET: SolveTargets = SolveTargets { target_pct: 0.1, max_secs: 4.0 * 3600.0, background: false };
const TIGHT: SolveTargets = SolveTargets { target_pct: 0.05, max_secs: 3600.0, background: false };
const GRADES: [&str; 5] = ["Best", "Correct", "Inaccuracy", "Mistake", "Blunder"];

struct MSpot {
    id: String,
    pot_type: &'static str,
    key: String,
    reach: f64,
    seats: [usize; 2],
    spec: SpotSpec,
    rich: bool,
}

impl MSpot {
    fn name(&self) -> String {
        format!("{} {} {} vs {} {}", self.id, self.pot_type, POS[self.seats[0]], POS[self.seats[1]], cards_to_string(&self.spec.board))
    }
}

/// Pot type as the coach names it: by the number of preflop raises.
fn pot_type_of(key: &str) -> &'static str {
    match key.split('-').filter(|c| *c == "R" || *c == "A").count() {
        0 => "Limped",
        1 => "SRP",
        2 => "3BP",
        _ => "4BP",
    }
}

fn select(charts: &Charts) -> Vec<MSpot> {
    let all = lines(charts, &Tree::build());
    let fl = flops();
    let mut out = Vec::new();
    for (pt, n, min_reach) in PLAN {
        let ls: Vec<_> = all.iter().filter(|l| l.1 >= min_reach && pot_type_of(&l.0) == pt).cloned().collect();
        let js = jobs(&ls, &fl);
        let mass = |j: &(f64, usize, usize)| ls[j.1].1 * fl[j.2].1;
        let total: f64 = js.iter().map(mass).sum();
        let n_rich = RICH.iter().find(|r| r.0 == pt).map_or(0, |r| r.1);
        let rich: Vec<usize> = (0..n_rich).map(|k| ((k as f64 + 0.5) * n as f64 / n_rich as f64) as usize).collect();
        let (mut acc, mut k) = (0.0, 0usize);
        for j in &js {
            acc += mass(j);
            if k < n && acc >= (k as f64 + 0.5) / n as f64 * total {
                let (key, reach, pl, pot, stack) = &ls[j.1];
                let board = fl[j.2].0.to_vec();
                let mut ranges = [Range::from_grid(&charts.range_along(key, pl[0])), Range::from_grid(&charts.range_along(key, pl[1]))];
                ranges[0].remove_dead(mask_of(&board));
                ranges[1].remove_dead(mask_of(&board));
                // the spec live play and presolve use for this spot
                let spec = SpotSpec { board, ranges, pot: *pot, stack: *stack, depth: STACK, preset: TreePreset::Flop, rake_pct: 0.05, rake_cap: 300.0, extra_lines: vec![], locks: vec![], bunching: None };
                out.push(MSpot { id: format!("{pt}-{:02}", k + 1), pot_type: pt, key: key.clone(), reach: *reach, seats: *pl, spec, rich: rich.contains(&k) });
                k += 1;
            }
        }
        assert_eq!(k, n, "{pt}: sampled {k} of {n} spots");
    }
    out
}

/// The live flop tree with the turn and river menus and raise caps of the turn and river
/// re-solves. The menus are read from games built with those presets, not copied.
fn rich_game(spec: &SpotSpec) -> Result<ps::PostFlopGame, String> {
    let live = spec.build_game()?;
    let mut tc = live.tree_config().clone();
    let cards = live.card_config().clone();
    let preset_tree = |n: usize, preset: TreePreset| -> Result<ps::TreeConfig, String> {
        let mut s = spec.clone();
        s.preset = preset;
        for c in 0..52u8 {
            if s.board.len() < n && !s.board.contains(&c) {
                s.board.push(c);
            }
        }
        let dead = mask_of(&s.board);
        s.ranges.iter_mut().for_each(|r| r.remove_dead(dead));
        Ok(s.build_game()?.tree_config().clone())
    };
    let turn = preset_tree(4, TreePreset::Turn)?;
    let river = preset_tree(5, TreePreset::River)?;
    tc.turn_bet_sizes = turn.turn_bet_sizes;
    tc.river_bet_sizes = river.river_bet_sizes;
    tc.max_bets_per_street = [tc.max_bets_per_street[0], turn.max_bets_per_street[1], river.max_bets_per_street[2]];
    ps::PostFlopGame::with_config(cards, ps::ActionTree::new(tc)?)
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs()
}

/// Same loop and stopping rule as `Spot::run`, for the rich tree. Saved under the live spec's
/// key in its own directory, so `Spot::start` reads it back like any other solve.
fn solve_rich(spec: &SpotSpec, cache: &SolveCache, t: SolveTargets, mem_gb: f64) -> Result<SpotStatus, String> {
    let canon = spec.permuted(spec.canonical_perm());
    let t0 = Instant::now();
    let mut game = rich_game(&canon)?;
    let gb = game.memory_usage().1 as f64 / 1e9;
    if gb > mem_gb {
        return Err(format!("rich tree needs {gb:.1} GB, over the {mem_gb:.0} GB limit"));
    }
    game.allocate_memory(true);
    let pot = canon.pot as f32;
    let mut st = SpotStatus { exploitability_pct: f32::MAX, memory_mb: gb * 1000.0, ..Default::default() };
    let mut last = Instant::now();
    loop {
        ps::solve_step(&game, st.iterations);
        st.iterations += 1;
        if st.iterations % 8 == 0 {
            st.exploitability_pct = 100.0 * ps::compute_exploitability(&game) / pot;
            if last.elapsed().as_secs() >= 60 {
                println!("    ... {} it, {:.0}s, {:.3}% pot", st.iterations, t0.elapsed().as_secs_f64(), st.exploitability_pct);
                last = Instant::now();
            }
        }
        if st.exploitability_pct <= t.target_pct || t0.elapsed().as_secs_f64() >= t.max_secs || st.iterations >= 3000 {
            break;
        }
    }
    st.exploitability_pct = 100.0 * ps::compute_exploitability(&game) / pot;
    ps::finalize(&mut game);
    st.finalized = true;
    st.elapsed_ms = t0.elapsed().as_millis() as u64;
    cache.save(&canon.key(), &mut game, ps::BoardState::Flop, &st, &canon)?;
    Ok(st)
}

fn cache_dir(root: &Path, kind: &str) -> PathBuf {
    root.join("data/cache/measurements").join(kind)
}

fn solve(root: &Path, spots: &[MSpot], kinds: &[String], mem_gb: f64) -> anyhow::Result<()> {
    for kind in kinds {
        if kind == "tremble" {
            solve_tremble(root, spots)?;
            continue;
        }
        let cache = Arc::new(SolveCache::new(cache_dir(root, kind)));
        let todo: Vec<&MSpot> = spots.iter().filter(|s| s.rich || kind == "live" || kind == "precise").collect();
        let t0 = Instant::now();
        println!("== {kind}: {} spots (unix {})", todo.len(), now());
        for (i, s) in todo.iter().enumerate() {
            let key = s.spec.permuted(s.spec.canonical_perm()).key();
            if cache.contains(&key) {
                println!("[{kind} {:>2}/{}] {:<32} cached", i + 1, todo.len(), s.name());
                continue;
            }
            let st = match kind.as_str() {
                "rich" => solve_rich(&s.spec, &cache, RICH_TARGET, mem_gb),
                _ => {
                    let targets = match kind.as_str() {
                        "live" => SolveTargets::for_preset(TreePreset::Flop),
                        "precise" => PRECISE,
                        "tight" => TIGHT,
                        _ => anyhow::bail!("unknown kind {kind}"),
                    };
                    let st = Spot::start(s.spec.clone(), cache.clone(), targets).wait_final(Duration::from_secs(8 * 3600));
                    st.error.clone().map_or(Ok(st), Err)
                }
            };
            match st {
                Ok(st) => println!(
                    "[{kind} {:>2}/{}] {:<32} {:>6.1}s {:>4} it {:.3}% pot {:>6.2} GB | {:.2} h elapsed",
                    i + 1, todo.len(), s.name(), st.elapsed_ms as f64 / 1000.0, st.iterations, st.exploitability_pct, st.memory_mb / 1000.0, t0.elapsed().as_secs_f64() / 3600.0
                ),
                Err(e) => {
                    println!("[{kind} {:>2}/{}] {:<32} FAILED: {e}", i + 1, todo.len(), s.name());
                    std::fs::write(cache.dir.join(format!("{key}.failed")), e)?;
                }
            }
        }
    }
    Ok(())
}

type Line = Vec<LineAction>;
/// Hands with no reach at one flop decision, and the line to it.
type ZeroReach = (Line, Vec<(Card, Card)>);

fn line_text(line: &[LineAction]) -> String {
    line.iter().map(|x| x.label()).collect::<Vec<_>>().join(", ")
}

/// Every flop decision of a solve.
fn flop_nodes(spot: &Spot) -> Result<Vec<(Line, NodeView)>, String> {
    let mut out = Vec::new();
    let mut stack: Vec<Line> = vec![vec![]];
    while let Some(line) = stack.pop() {
        let v = spot.node(&line, false)?;
        if v.terminal || v.chance {
            continue;
        }
        stack.extend(v.actions.iter().map(|a| [line.clone(), vec![a.action]].concat()));
        out.push((line, v));
    }
    Ok(out)
}

/// The decisions where hands have own reach exactly zero (opponent present): what question 1
/// counts as `hand_decisions_own_reach_zero_in_app_solve`.
fn zero_reach(live: &Spot) -> Result<Vec<ZeroReach>, String> {
    let mut out = Vec::new();
    for (line, v) in flop_nodes(live)? {
        let hands: Vec<(Card, Card)> = v.hands[v.player].iter().zip(&v.weights[v.player]).filter(|(_, &w)| w == 0.0).map(|(&h, _)| h).collect();
        if !hands.is_empty() && v.weights[v.player ^ 1].iter().any(|&w| w > 0.0) {
            out.push((line, hands));
        }
    }
    Ok(out)
}

/// Hand decisions that do have own reach but still no EV, because no opponent hand that fits
/// with them reaches the node. Question 1 does not count these, and the tremble, which is on the
/// hero's play only, does not help them.
fn no_opponent(live: &Spot) -> Result<usize, String> {
    let count = |v: &NodeView| v.hands[v.player].iter().zip(&v.weights[v.player]).filter(|(&h, &w)| w > 0.0 && !v.has_ev(h)).count();
    Ok(flop_nodes(live)?.iter().map(|(_, v)| count(v)).sum())
}

/// The spots with the most zero-reach hand decisions, most first, with their live solves.
fn tremble_spots<'a>(root: &Path, spots: &'a [MSpot]) -> anyhow::Result<Vec<(&'a MSpot, Arc<Spot>, Vec<ZeroReach>)>> {
    let cache = Arc::new(SolveCache::new(cache_dir(root, "live")));
    let mut v = Vec::new();
    for s in spots {
        anyhow::ensure!(cache.contains(&s.spec.permuted(s.spec.canonical_perm()).key()), "{}: no live solve, run `solve live` first", s.name());
        let live = Spot::start(s.spec.clone(), cache.clone(), PRECISE);
        let zero = zero_reach(&live).map_err(|e| anyhow::anyhow!("{}: {e}", s.name()))?;
        v.push((s, live, zero));
    }
    v.sort_by_key(|x| std::cmp::Reverse(x.2.iter().map(|z| z.1.len()).sum::<usize>()));
    v.truncate(TREMBLE_SPOTS);
    Ok(v)
}

/// The spec the coach re-solves when a hand has zero reach after `line`. Lines on which the
/// player to act took the same earlier actions share one.
fn tremble_spec(live: &Spot, line: &[LineAction]) -> Result<SpotSpec, String> {
    let player = live.node(line, false)?.player;
    Ok(SpotSpec { locks: tremble_locks(live, line, player, FLOOR)?, ..live.spec.clone() })
}

fn solve_tremble(root: &Path, spots: &[MSpot]) -> anyhow::Result<()> {
    let cache = Arc::new(SolveCache::new(cache_dir(root, "tremble")));
    let t0 = Instant::now();
    for (s, live, zero) in tremble_spots(root, spots)? {
        println!("== tremble: {}, {} zero-reach hand decisions on {} lines (unix {})", s.name(), zero.iter().map(|z| z.1.len()).sum::<usize>(), zero.len(), now());
        for (line, hands) in &zero {
            let err = |e: String| anyhow::anyhow!("{} after {}: {e}", s.name(), line_text(line));
            let spot = Spot::start(tremble_spec(&live, line).map_err(err)?, cache.clone(), PRECISE);
            let st = spot.wait_final(Duration::from_secs(8 * 3600));
            if let Some(e) = st.error {
                return Err(err(e));
            }
            let done = if st.from_cache { " (cached)" } else { "" };
            println!("  {:<44} {:>5} hands {:>6.1}s {:>4} it {:.3}% pot{done} | {:.2} h elapsed", line_text(line), hands.len(), st.elapsed_ms as f64 / 1000.0, st.iterations, st.exploitability_pct, t0.elapsed().as_secs_f64() / 3600.0);
        }
    }
    Ok(())
}

/// One hand's grades at a node, computed exactly as `grade_postflop` does for the hero's hand.
struct HandGrades {
    mix: Vec<f32>,
    ev: Vec<f32>,
    best: usize,
    loss_bb: Vec<f64>,
    grade: Vec<usize>,
}

fn grade_hand(view: &NodeView, hand: (Card, Card)) -> HandGrades {
    let mix = view.hand_strategy(hand).expect("hand in solve");
    let ev = view.hand_ev(hand).expect("finalized solve");
    let argmax = |v: &[f32]| (0..v.len()).max_by(|&a, &b| v[a].partial_cmp(&v[b]).unwrap()).unwrap();
    let (top_freq, best) = (argmax(&mix), argmax(&ev));
    let pot_bb = view.pot as f64 / 100.0;
    let loss_bb: Vec<f64> = (0..ev.len()).map(|ci| ((ev[best] - ev[ci]) as f64 / 100.0).max(0.0)).collect();
    let grade = (0..ev.len())
        .map(|ci| {
            let label = label_from_ev(mix[ci] as f64, ci == top_freq, loss_bb[ci], pot_bb);
            GRADES.iter().position(|g| *g == label).unwrap()
        })
        .collect();
    HandGrades { mix, ev, best, loss_bb, grade }
}

/// A (hand, action) at a flop decision, graded from the app's solve `a` and the reference `b`.
struct Cell {
    spot: usize,
    line: Arc<String>,
    labels: Arc<Vec<String>>,
    player: usize,
    hand: (Card, Card),
    action: usize,
    pot_bb: f64,
    /// probability that this hand reaches this node, given the spot (reference solve)
    w: f64,
    /// probability that any hand does: how often the line is taken
    line_reach: f64,
    g: [Arc<HandGrades>; 2],
}

impl Cell {
    fn gap(&self) -> usize {
        self.g[0].grade[self.action].abs_diff(self.g[1].grade[self.action])
    }
    /// EV-loss error of solve `a`, in % of the pot at the node
    fn err(&self) -> f64 {
        100.0 * (self.g[0].loss_bb[self.action] - self.g[1].loss_bb[self.action]) / self.pot_bb
    }
}

#[derive(Default)]
struct Counts {
    nodes: usize,
    /// hand-nodes with nonzero reach in the reference solve but exactly zero in solve `a`
    zero_in_a: usize,
    /// hand-nodes (hand in its starting range, opponent present) with own reach exactly zero in
    /// solve `a`, where postflop-solver reports EV 0 for every action
    dead_in_a: usize,
    /// those where the app's grading therefore calls every action Best
    dead_all_best: usize,
    /// all hand-nodes the same way, whatever the reach
    all_in_a: usize,
}

/// (own reach x compatible opponent reach) per hand of the player to act, and the opponent's
/// total reach, at the node `spot` was last queried at.
fn reach_at(spot: &Spot, player: usize) -> (Vec<f64>, f64) {
    spot.with_game(|g| {
        g.cache_normalized_weights();
        let w = g.normalized_weights(player).iter().map(|&x| x as f64).collect();
        (w, g.weights(player ^ 1).iter().map(|&x| x as f64).sum())
    })
    .unwrap()
}

fn compare(si: usize, a: &Spot, b: &Spot, cells: &mut Vec<Cell>) -> Result<Counts, String> {
    let mut n = Counts::default();
    let root = b.node(&[], false)?;
    let mass: f64 = reach_at(b, root.player).0.iter().sum();
    let mut stack: Vec<Vec<LineAction>> = vec![vec![]];
    while let Some(line) = stack.pop() {
        let va = a.node(&line, false)?;
        if va.terminal || va.chance {
            continue;
        }
        let (wa, opp_a) = reach_at(a, va.player);
        let vb = b.node(&line, false)?;
        let (wb, _) = reach_at(b, vb.player);
        let acts = |v: &NodeView| v.actions.iter().map(|x| x.action).collect::<Vec<_>>();
        if acts(&va) != acts(&vb) || va.hands != vb.hands || va.pot != vb.pot {
            return Err(format!("flop nodes differ at {line:?}"));
        }
        n.nodes += 1;
        let line_reach = wb.iter().sum::<f64>() / mass;
        let text = Arc::new(if line.is_empty() { "(first to act)".to_string() } else { line.iter().map(|x| x.label()).collect::<Vec<_>>().join(", ") });
        let labels = Arc::new(va.actions.iter().map(|x| x.label.clone()).collect::<Vec<_>>());
        for (i, &hand) in va.hands[va.player].iter().enumerate() {
            if opp_a > 0.0 {
                n.all_in_a += 1;
                if va.weights[va.player][i] == 0.0 {
                    n.dead_in_a += 1;
                    n.dead_all_best += grade_hand(&va, hand).grade.iter().all(|&g| g == 0) as usize;
                }
            }
            if wb[i] <= 0.0 {
                continue;
            }
            n.zero_in_a += (wa[i] <= 0.0) as usize;
            let g = [Arc::new(grade_hand(&va, hand)), Arc::new(grade_hand(&vb, hand))];
            if wa[i] <= 0.0 {
                continue;
            }
            for action in 0..labels.len() {
                cells.push(Cell { spot: si, line: text.clone(), labels: labels.clone(), player: va.player, hand, action, pot_bb: va.pot as f64 / 100.0, w: wb[i] / mass, line_reach, g: g.clone() });
            }
        }
        for act in acts(&va) {
            let mut l = line.clone();
            l.push(act);
            stack.push(l);
        }
    }
    Ok(n)
}

fn quantiles(mut v: Vec<(f64, f64)>, qs: &[f64]) -> Vec<f64> {
    v.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let total: f64 = v.iter().map(|x| x.1).sum();
    qs.iter()
        .map(|q| {
            let mut acc = 0.0;
            v.iter().find(|x| { acc += x.1; acc >= q * total }).or(v.last()).map_or(0.0, |x| x.0)
        })
        .collect()
}

/// Shares of the starting pot: the pot minus both players' EVs at the root.
fn expected_rake(spot: &Spot) -> f64 {
    spot.with_game(|g| {
        g.back_to_root();
        g.cache_normalized_weights();
        let ev = |p: usize| {
            let (w, v) = (g.normalized_weights(p), g.expected_values(p));
            let t: f64 = w.iter().map(|&x| x as f64).sum();
            w.iter().zip(&v).map(|(&w, &v)| w as f64 * v as f64).sum::<f64>() / t
        };
        1.0 - (ev(0) + ev(1)) / g.tree_config().starting_pot as f64
    })
    .unwrap()
}

/// Agreement by how often the line is taken in the reference solve.
fn by_line_reach(cells: &[&Cell]) -> Vec<Value> {
    [(0.1, 2.0), (0.01, 0.1), (0.001, 0.01), (0.0, 0.001)]
        .iter()
        .map(|&(lo, hi)| {
            let c: Vec<&Cell> = cells.iter().filter(|c| c.line_reach >= lo && c.line_reach < hi).copied().collect();
            let pct = |f: &dyn Fn(&Cell) -> bool| 100.0 * c.iter().filter(|x| f(x)).count() as f64 / c.len().max(1) as f64;
            json!({"line_reach_from": lo, "line_reach_below": hi, "grades": c.len(), "identical_pct": pct(&|x| x.gap() == 0), "one_off_pct": pct(&|x| x.gap() == 1), "two_plus_off_pct": pct(&|x| x.gap() >= 2)})
        })
        .collect()
}

const QS: [f64; 6] = [0.5, 0.75, 0.9, 0.95, 0.99, 1.0];

fn summarize(cells: &[&Cell]) -> Value {
    let mut spots: Vec<usize> = cells.iter().map(|c| c.spot).collect();
    spots.sort();
    spots.dedup();
    let side = |w: &dyn Fn(&Cell) -> f64| -> Value {
        let total: f64 = cells.iter().map(|c| w(c)).sum();
        let pct = |f: &dyn Fn(&Cell) -> bool| 100.0 * cells.iter().filter(|c| f(c)).map(|c| w(c)).sum::<f64>() / total.max(1e-300);
        // one entry per hand and node for the best-EV action
        let hands: Vec<&&Cell> = cells.iter().filter(|c| c.action == 0).collect();
        let ht: f64 = hands.iter().map(|c| w(c)).sum();
        let hpct = |f: &dyn Fn(&Cell) -> bool| 100.0 * hands.iter().filter(|c| f(c)).map(|c| w(c)).sum::<f64>() / ht.max(1e-300);
        let pick_loss = |c: &Cell| 100.0 * c.g[1].loss_bb[c.g[0].best] / c.pot_bb;
        let mut confusion = vec![vec![0.0; 5]; 5];
        for c in cells {
            confusion[c.g[0].grade[c.action]][c.g[1].grade[c.action]] += 100.0 * w(c) / total;
        }
        json!({
            "identical_pct": pct(&|c| c.gap() == 0),
            "one_off_pct": pct(&|c| c.gap() == 1),
            "two_plus_off_pct": pct(&|c| c.gap() >= 2),
            "harsher_than_reference_pct": pct(&|c| c.g[0].grade[c.action] > c.g[1].grade[c.action]),
            "milder_than_reference_pct": pct(&|c| c.g[0].grade[c.action] < c.g[1].grade[c.action]),
            "best_ev_action_differs_pct": hpct(&|c| c.g[0].best != c.g[1].best),
            "best_ev_action_differs_and_costs_over_half_pct_pot_pct": hpct(&|c| c.g[0].best != c.g[1].best && pick_loss(c) >= 0.5),
            "ev_loss_error_pct_pot": {
                "quantiles": QS,
                "absolute": quantiles(cells.iter().map(|c| (c.err().abs(), w(c))).collect(), &QS),
                "signed_mean": cells.iter().map(|c| c.err() * w(c)).sum::<f64>() / total,
                "signed_p5_p50_p95": quantiles(cells.iter().map(|c| (c.err(), w(c))).collect(), &[0.05, 0.5, 0.95]),
                "share_over_0.5": pct(&|c| c.err().abs() > 0.5),
                "share_over_1": pct(&|c| c.err().abs() > 1.0),
                "share_over_2": pct(&|c| c.err().abs() > 2.0),
            },
            "confusion_pct_rows_app_cols_reference": confusion,
        })
    };
    json!({
        "spots": spots.len(),
        "grades": cells.len(),
        "hand_decisions": cells.iter().filter(|c| c.action == 0).count(),
        "grades_identical": cells.iter().filter(|c| c.gap() == 0).count(),
        "grades_one_off": cells.iter().filter(|c| c.gap() == 1).count(),
        "grades_two_plus_off": cells.iter().filter(|c| c.gap() >= 2).count(),
        "unweighted": side(&|_| 1.0),
        "reach_weighted": side(&|c| c.w),
    })
}

fn worst(cells: &[&Cell], spots: &[MSpot], min_w: f64) -> Vec<Value> {
    let mut v: Vec<&&Cell> = cells.iter().filter(|c| c.gap() > 0 && c.w >= min_w).collect();
    v.sort_by(|a, b| b.gap().cmp(&a.gap()).then(b.err().abs().partial_cmp(&a.err().abs()).unwrap()));
    // one row per hand class: the suit variants of a hand make the same disagreement
    let sig = |c: &Cell| (c.spot, c.line.clone(), c.action, class_of(c.hand.0, c.hand.1), c.gap());
    let mut distinct: Vec<(&Cell, usize)> = Vec::new();
    for c in v {
        match distinct.iter().position(|(d, _)| sig(d) == sig(c)) {
            Some(i) => distinct[i].1 += 1,
            None if distinct.len() < 10 => distinct.push((c, 1)),
            None => {}
        }
        if distinct.len() == 10 && c.gap() < distinct[9].0.gap() {
            break;
        }
    }
    distinct
        .into_iter()
        .map(|(c, same)| {
            let s = &spots[c.spot];
            let side = |k: usize| {
                let g = &c.g[k];
                json!({
                    "grade": GRADES[g.grade[c.action]],
                    "ev_loss_bb": g.loss_bb[c.action],
                    "ev_loss_pct_pot": 100.0 * g.loss_bb[c.action] / c.pot_bb,
                    "best": c.labels[g.best],
                    "mix": g.mix,
                    "ev_bb": g.ev.iter().map(|x| x / 100.0).collect::<Vec<_>>(),
                })
            };
            json!({
                "spot": s.id, "preflop": s.key, "oop": POS[s.seats[0]], "ip": POS[s.seats[1]],
                "board": cards_to_string(&s.spec.board),
                "flop_line": *c.line, "to_act": POS[s.seats[c.player]], "pot_bb": c.pot_bb,
                "hand": format!("{}{}", card_to_string(c.hand.1), card_to_string(c.hand.0)),
                "action": c.labels[c.action], "actions": *c.labels,
                "suit_variants_equally_far_off": same, "line_reach": c.line_reach, "hand_reach": c.w, "categories_off": c.gap(), "ev_loss_error_pct_pot": c.err(),
                "app": side(0), "reference": side(1),
            })
        })
        .collect()
}

fn status_json(st: &SpotStatus) -> Value {
    json!({"exploitability_pct": st.exploitability_pct, "iterations": st.iterations, "seconds": st.elapsed_ms as f64 / 1000.0, "memory_gb": st.memory_mb / 1000.0})
}

/// Compares solves of kind `ka` with reference solves of kind `kb`.
fn comparison(root: &Path, spots: &[MSpot], ka: &str, kb: &str) -> anyhow::Result<Value> {
    let (ca, cb) = (Arc::new(SolveCache::new(cache_dir(root, ka))), Arc::new(SolveCache::new(cache_dir(root, kb))));
    let mut cells: Vec<Cell> = Vec::new();
    let mut per_spot = Vec::new();
    let mut missing = Vec::new();
    for (si, s) in spots.iter().enumerate() {
        let key = s.spec.permuted(s.spec.canonical_perm()).key();
        if !s.rich && (kb == "rich" || kb == "tight") {
            continue;
        }
        if !ca.contains(&key) || !cb.contains(&key) {
            let why = [&ca, &cb].iter().find_map(|c| std::fs::read_to_string(c.dir.join(format!("{key}.failed"))).ok());
            missing.push(json!({"spot": s.id, "reason": why.unwrap_or_else(|| "not solved".into())}));
            continue;
        }
        let load = |c: &Arc<SolveCache>| Spot::start(s.spec.clone(), c.clone(), PRECISE);
        let (a, b) = (load(&ca), load(&cb));
        let from = cells.len();
        let n = compare(si, &a, &b, &mut cells).map_err(|e| anyhow::anyhow!("{}: {e}", s.name()))?;
        let mine: Vec<&Cell> = cells[from..].iter().collect();
        let sum = summarize(&mine);
        per_spot.push(json!({
            "spot": s.id, "pot_type": s.pot_type, "preflop": s.key, "oop": POS[s.seats[0]], "ip": POS[s.seats[1]],
            "board": cards_to_string(&s.spec.board), "line_reach": s.reach, "pot_bb": s.spec.pot as f64 / 100.0, "stack_bb": s.spec.stack as f64 / 100.0,
            "app_solve": status_json(&a.status()), "reference_solve": status_json(&b.status()),
            "flop_decision_nodes": n.nodes, "grades": mine.len(),
            "hand_decisions_zero_reach_in_app_solve_only": n.zero_in_a,
            "expected_rake_pct_pot": 100.0 * expected_rake(&b),
            "hand_decisions_own_reach_zero_in_app_solve": n.dead_in_a, "of_those_every_action_graded_best": n.dead_all_best, "hand_decisions_any_reach": n.all_in_a,
            "identical_pct": sum["unweighted"]["identical_pct"], "identical_pct_reach_weighted": sum["reach_weighted"]["identical_pct"],
            "two_plus_off_pct": sum["unweighted"]["two_plus_off_pct"], "two_plus_off_pct_reach_weighted": sum["reach_weighted"]["two_plus_off_pct"],
        }));
    }
    let all: Vec<&Cell> = cells.iter().collect();
    let mut by: BTreeMap<&str, Value> = BTreeMap::new();
    for (pt, _, _) in PLAN {
        let c: Vec<&Cell> = cells.iter().filter(|c| spots[c.spot].pot_type == pt).collect();
        if !c.is_empty() {
            by.insert(pt, summarize(&c));
        }
    }
    Ok(json!({
        "app_solve": ka, "reference_solve": kb,
        "overall": summarize(&all), "by_pot_type": by, "by_line_reach": by_line_reach(&all),
        "ten_worst": worst(&all, spots, 0.0),
        "ten_worst_hand_reach_at_least_0.0001": worst(&all, spots, 1e-4),
        "spots": per_spot, "spots_not_compared": missing,
    }))
}

/// Grades of zero-reach decisions from the trembled solves. A hand decision has one grade per
/// legal action; without the tremble each of them is Best.
#[derive(Default)]
struct Trembled {
    decisions: usize,
    with_ev: usize,
    /// decisions still without EVs although the tremble gives the hand reach: in the trembled
    /// solve no opponent hand that fits with it gets here
    no_opponent: usize,
    grades: [usize; 5],
    /// decisions by the grade of their worst action
    worst: [usize; 5],
    /// decisions that do have reach in the precise solve of question 1, and how their grades
    /// there compare: identical, one category off, two or more off
    in_precise: usize,
    vs_precise: [usize; 3],
}

impl Trembled {
    fn add(&mut self, o: &Trembled) {
        self.decisions += o.decisions;
        self.with_ev += o.with_ev;
        self.no_opponent += o.no_opponent;
        self.in_precise += o.in_precise;
        for k in 0..5 {
            self.grades[k] += o.grades[k];
            self.worst[k] += o.worst[k];
        }
        for k in 0..3 {
            self.vs_precise[k] += o.vs_precise[k];
        }
    }

    fn json(&self) -> Value {
        let by = |c: &[usize; 5]| Value::Object(GRADES.iter().zip(c).map(|(g, n)| (g.to_string(), json!(n))).collect());
        json!({
            "zero_reach_hand_decisions": self.decisions, "with_real_evs": self.with_ev,
            "without_ev_for_lack_of_opponent_reach": self.no_opponent,
            "grades_by_category": by(&self.grades), "decisions_by_grade_of_worst_action": by(&self.worst),
            "check_against_precise_solve": {"hand_decisions_it_reaches": self.in_precise, "grades_identical": self.vs_precise[0], "grades_one_off": self.vs_precise[1], "grades_two_plus_off": self.vs_precise[2]},
        })
    }
}

fn tremble_report(root: &Path, spots: &[MSpot]) -> anyhow::Result<Value> {
    let load = |kind: &str, spec: SpotSpec, what: &str| -> anyhow::Result<Arc<Spot>> {
        let cache = Arc::new(SolveCache::new(cache_dir(root, kind)));
        anyhow::ensure!(cache.contains(&spec.permuted(spec.canonical_perm()).key()), "{what}: not solved, run `solve {kind}` first");
        Ok(Spot::start(spec, cache, PRECISE))
    };
    let mut without_opponent = 0;
    for s in spots {
        without_opponent += no_opponent(&*load("live", s.spec.clone(), &s.name())?).map_err(|e| anyhow::anyhow!("{}: {e}", s.name()))?;
    }
    let mut all = Trembled::default();
    let mut per_spot = Vec::new();
    for (s, live, zero) in tremble_spots(root, spots)? {
        let precise = load("precise", s.spec.clone(), &s.name())?;
        let mut sum = Trembled::default();
        let mut solves = serde_json::Map::new();
        let mut per_line = Vec::new();
        for (line, hands) in &zero {
            let what = format!("{} after {}", s.name(), line_text(line));
            let err = |e: String| anyhow::anyhow!("{what}: {e}");
            let spot = load("tremble", tremble_spec(&live, line).map_err(err)?, &what)?;
            solves.insert(spot.key.clone(), status_json(&spot.status()));
            let (v, p) = (spot.node(line, false).map_err(err)?, precise.node(line, false).map_err(err)?);
            let has_reach = |h: (Card, Card)| v.hand_index(v.player, h).is_some_and(|i| v.weights[v.player][i] > 0.0);
            let no_opponent = hands.iter().filter(|&&h| !v.has_ev(h) && has_reach(h)).count();
            let mut t = Trembled { decisions: hands.len(), no_opponent, ..Default::default() };
            for &h in hands.iter().filter(|&&h| v.has_ev(h)) {
                let g = grade_hand(&v, h).grade;
                t.with_ev += 1;
                g.iter().for_each(|&k| t.grades[k] += 1);
                t.worst[*g.iter().max().unwrap()] += 1;
                if p.has_ev(h) {
                    t.in_precise += 1;
                    g.iter().zip(grade_hand(&p, h).grade).for_each(|(&a, b)| t.vs_precise[a.abs_diff(b).min(2)] += 1);
                }
            }
            sum.add(&t);
            per_line.push(json!({"flop_line": line_text(line), "to_act": POS[s.seats[v.player]], "solve": spot.key, "result": t.json()}));
        }
        all.add(&sum);
        per_spot.push(json!({
            "spot": s.id, "oop": POS[s.seats[0]], "ip": POS[s.seats[1]], "preflop": s.key, "board": cards_to_string(&s.spec.board),
            "result": sum.json(), "lines": per_line, "solves": solves,
        }));
    }
    Ok(json!({"tremble_on": "live", "epsilon": FLOOR, "target_pct": PRECISE.target_pct, "overall": all.json(), "spots": per_spot,
        "hand_decisions_without_ev_for_lack_of_opponent_reach": {"measured_spots": spots.len(), "hand_decisions": without_opponent}}))
}

fn save_tremble(root: &Path, spots: &[MSpot]) -> anyhow::Result<Value> {
    let v = tremble_report(root, spots)?;
    std::fs::write(root.join("data/measurements/q4_tremble.json"), serde_json::to_string_pretty(&v)? + "\n")?;
    Ok(v)
}

fn report(root: &Path, spots: &[MSpot]) -> anyhow::Result<()> {
    let out = root.join("data/measurements");
    std::fs::create_dir_all(&out)?;
    let save = |name: &str, v: &Value| std::fs::write(out.join(name), serde_json::to_string_pretty(v).unwrap() + "\n");
    let q1 = comparison(root, spots, "live", "precise")?;
    save("q1_live_vs_precise.json", &q1)?;
    let mut csv = String::from("pot_type,weighting,spots,grades,identical_pct,one_off_pct,two_plus_off_pct\n");
    let mut row = |name: &str, v: &Value| {
        for w in ["unweighted", "reach_weighted"] {
            let g = |k: &str| v[w][k].as_f64().unwrap();
            csv += &format!("{name},{w},{},{},{:.3},{:.3},{:.3}\n", v["spots"], v["grades"], g("identical_pct"), g("one_off_pct"), g("two_plus_off_pct"));
        }
    };
    for (pt, _, _) in PLAN {
        if !q1["by_pot_type"][pt].is_null() {
            row(pt, &q1["by_pot_type"][pt]);
        }
    }
    row("All", &q1["overall"]);
    std::fs::write(out.join("grade_agreement_by_pot_type.csv"), csv)?;
    save("q2_coarse_vs_rich.json", &comparison(root, spots, "precise", "rich")?)?;
    save("q2_control_precise_vs_tight.json", &comparison(root, spots, "precise", "tight")?)?;
    save("q2_live_vs_rich.json", &comparison(root, spots, "live", "rich")?)?;
    save_tremble(root, spots)?;
    println!("wrote {}", out.display());
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize()?;
    let charts = Charts::load(&root.join("data/preflop/charts.json"))?;
    let mut spots = select(&charts);
    if let Some(i) = args.iter().position(|a| a == "--only") {
        let ids: Vec<&str> = args[i + 1].split(',').collect();
        spots.retain(|s| ids.contains(&s.id.as_str()));
    }
    match args.first().map(|s| s.as_str()) {
        Some("plan") => {
            for s in &spots {
                let mem = |g: ps::PostFlopGame| g.memory_usage().1 as f64 / 1e9;
                let rich = if s.rich { format!("rich {:>5.1} GB", mem(rich_game(&s.spec).unwrap())) } else { String::new() };
                println!("{:<36} {:<20} reach {:.4}  live {:>4.2} GB  {rich}", s.name(), s.key, s.reach, mem(s.spec.build_game().unwrap()));
            }
            println!("{} spots", spots.len());
            Ok(())
        }
        Some("solve") => {
            let mem_gb = args.iter().position(|a| a == "--mem-gb").map_or(40.0, |i| args[i + 1].parse().unwrap());
            let kinds: Vec<String> = args[1..].iter().take_while(|a| !a.starts_with("--")).cloned().collect();
            let kinds = if kinds.is_empty() { ["live", "precise", "rich", "tight", "tremble"].map(String::from).to_vec() } else { kinds };
            solve(&root, &spots, &kinds, mem_gb)
        }
        Some("report") => report(&root, &spots),
        Some("report-tremble") => {
            println!("{:#}", save_tremble(&root, &spots)?["overall"]);
            Ok(())
        }
        _ => anyhow::bail!("usage: measure_grades plan | solve [live|precise|rich|tight|tremble ...] [--mem-gb G] [--only ID,ID] | report | report-tremble"),
    }
}
