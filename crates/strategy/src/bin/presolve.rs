//! Overnight pre-solve: fills the solve cache with the most common heads-up flop spots.
//!
//! Every heads-up flop line of the preflop chart tree is weighted by how often it happens
//! under the charts, every one of the 1,755 strategically distinct flops by how often it is
//! dealt; spots are solved in order of (line frequency x flop frequency) with the same specs
//! as live play, so each one becomes an instant cache hit at the table. Resumable: cached
//! spots are skipped.
//!
//! Spots are ordered by expected cache hits per CPU-second: (line frequency x flop frequency)
//! divided by the typical solve time of the pot type (wide limped pots are slow, 3-bet pots
//! fast).
//!
//! `--migrate-v1` re-keys an existing cache from the old key format (quantized ranges, no
//! depth bucket) to the current one for every library spot, then exits.
//!
//! usage: presolve [--hours H] [--max N] [--min-reach R] [--max-secs S] [--list] [--migrate-v1]
use engine::card::*;
use engine::Range;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use strategy::postflop::library::{flops, jobs, lines};
use strategy::postflop::*;
use strategy::preflop::charts::Charts;
use strategy::preflop::game::*;

fn arg<T: std::str::FromStr>(args: &[String], name: &str) -> Option<T> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).and_then(|v| v.parse().ok())
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let hours: f64 = arg(&args, "--hours").unwrap_or(8.0);
    let max: usize = arg(&args, "--max").unwrap_or(usize::MAX);
    let min_reach: f64 = arg(&args, "--min-reach").unwrap_or(0.002);
    let max_secs: f64 = arg(&args, "--max-secs").unwrap_or(150.0);
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let charts = Charts::load(&root.join("data/preflop/charts.json"))?;
    let cache = Arc::new(SolveCache::new(root.join("data/cache/solves")));
    let tree = Tree::build();
    let all_lines = lines(&charts, &tree);
    let flops = flops();
    if args.iter().any(|a| a == "--migrate-v1") {
        let (mut checked, mut moved) = (0usize, 0usize);
        for (key, _, pl, pot, stack) in &all_lines {
            let base = [Range::from_grid(&charts.range_along(key, pl[0])), Range::from_grid(&charts.range_along(key, pl[1]))];
            for (f, _) in &flops {
                let board = f.to_vec();
                let mut ranges = base.clone();
                ranges[0].remove_dead(mask_of(&board));
                ranges[1].remove_dead(mask_of(&board));
                let spec = SpotSpec { board, ranges, pot: *pot, stack: *stack, depth: STACK, preset: TreePreset::Flop, rake_pct: 0.05, rake_cap: 300.0, extra_lines: vec![], locks: vec![], bunching: None };
                let canon = spec.permuted(spec.canonical_perm());
                checked += 1;
                if cache.rename(&canon.legacy_key_v1(), &canon.key()) {
                    moved += 1;
                }
            }
        }
        let (n, _) = cache.stats();
        println!("checked {checked} library spots, re-keyed {moved} cached solves; {n} solves in the cache");
        return Ok(());
    }
    let lines: Vec<_> = all_lines.into_iter().filter(|l| l.1 >= min_reach).collect();
    println!("{} heads-up flop lines with reach >= {min_reach}, {} canonical flops", lines.len(), flops.len());
    for (k, p, pl, pot, stack) in lines.iter().take(15) {
        println!("  {:<22} {:>6.2}%  {} vs {}  pot {}bb  stack {}bb", k, 100.0 * p, POS[pl[0]], POS[pl[1]], *pot as f64 / 100.0, *stack as f64 / 100.0);
    }
    if args.iter().any(|a| a == "--list") {
        return Ok(());
    }
    // ordered by line reach x flop frequency, per second of typical solve time
    let jobs = jobs(&lines, &flops);
    let total_mass: f64 = jobs.iter().map(|j| lines[j.1].1 * flops[j.2].1).sum();
    let t0 = Instant::now();
    let deadline = t0 + Duration::from_secs_f64(hours * 3600.0);
    let (mut solved, mut skipped, mut covered) = (0usize, 0usize, 0.0f64);
    let mut grids: HashMap<usize, [Range; 2]> = HashMap::new();
    for (_, li, fi) in jobs {
        let mass = lines[li].1 * flops[fi].1;
        if Instant::now() > deadline || solved >= max {
            break;
        }
        let (key, _, pl, pot, stack) = &lines[li];
        let board = flops[fi].0.to_vec();
        let base = grids.entry(li).or_insert_with(|| {
            [Range::from_grid(&charts.range_along(key, pl[0])), Range::from_grid(&charts.range_along(key, pl[1]))]
        });
        let mut ranges = base.clone();
        ranges[0].remove_dead(mask_of(&board));
        ranges[1].remove_dead(mask_of(&board));
        let spec = SpotSpec { board: board.clone(), ranges, pot: *pot, stack: *stack, depth: STACK, preset: TreePreset::Flop, rake_pct: 0.05, rake_cap: 300.0, extra_lines: vec![], locks: vec![], bunching: None };
        let k = spec.permuted(spec.canonical_perm()).key();
        covered += mass;
        if cache.contains(&k) {
            skipped += 1;
            continue;
        }
        let ts = Instant::now();
        let mut targets = SolveTargets::for_preset(TreePreset::Flop);
        targets.max_secs = max_secs;
        let spot = Spot::start(spec, cache.clone(), targets);
        let st = spot.wait_final(Duration::from_secs(600));
        solved += 1;
        let elapsed = t0.elapsed().as_secs_f64();
        println!(
            "[{solved:>5}] {:<20} {}  {:>5.1}s  {:.2}% pot  {} it  | coverage {:.2}% of HU flop play  ({:.1} solves/h, {skipped} cached)",
            key,
            cards_to_string(&board),
            ts.elapsed().as_secs_f64(),
            st.exploitability_pct,
            st.iterations,
            100.0 * covered / total_mass,
            solved as f64 / elapsed * 3600.0
        );
    }
    println!("done: {solved} solved, {skipped} already cached, coverage {:.2}% of heads-up flop situations", 100.0 * covered / total_mass);
    Ok(())
}
