//! The Hunter learns deviations from each decision’s solver baseline and locks a shrunk
//! estimate at the next hero node.
//!
//! Postflop spot types (heads-up, from the hero's point of view):
//! - `fb:<street>:<ip|oop>:<small|big>` facing a bet (fold / call / raise), small <= 55% pot
//! - `opt:<street>:<ip|oop>` first to act or checked to (bet / check)
//! Preflop: `pf:vs3bet` (hero opened and faced a 3-bet), `pf:vsopen` (hero faced an open).

use super::distort::PfChoice;
use super::view::*;
use crate::postflop::hand::{HandSolve, SpotChoice};
use crate::postflop::locked::*;
use crate::postflop::*;
use crate::preflop::charts::ChartNode;
use engine::rules::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const PRIOR_HANDS: u32 = 20;
const FOLD_TO_3BET: f64 = 0.55;
const MIN_LOCK_SHIFT: f64 = 0.02;

/// Use the same range statistic when learning and when applying a lock.
/// A node with no range weight provides no evidence.
fn solver_rate(view: &NodeView, frequencies: &[f32], can_check: bool) -> Option<f64> {
    if !frequencies.iter().any(|&f| f > 0.0) {
        return None;
    }
    let action = if can_check { LineAction::Check } else { LineAction::Fold };
    let i = view.actions.iter().position(|a| a.action == action)?;
    let rate = f64::from(frequencies[i]).clamp(0.0, 1.0);
    Some(if can_check { 1.0 - rate } else { rate })
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SpotCounts {
    pub n: u32,
    pub fold: u32,
    pub call: u32,
    pub raise: u32,
    pub check: u32,
    pub bet: u32,
    /// Bet residual for options, fold residual when facing aggression.
    pub residual_sum: f64,
}

impl SpotCounts {
    pub fn shrunk(&self, baseline: f64) -> f64 {
        (baseline + self.residual_sum / (f64::from(self.n) + f64::from(PRIOR_HANDS))).clamp(0.0, 1.0)
    }

    fn lock_target(&self, baseline: f64) -> Option<f64> {
        let target = self.shrunk(baseline);
        ((target - baseline).abs() + f64::EPSILON >= MIN_LOCK_SHIFT).then_some(target)
    }

    pub fn fold_freq(&self) -> f32 {
        self.fold as f32 / self.n.max(1) as f32
    }
    pub fn bet_freq(&self) -> f32 {
        self.bet as f32 / self.n.max(1) as f32
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ExploitRecord {
    pub hand_no: u64,
    pub spot: String,
    pub observed: f32,
    pub solver: f64,
    pub shrunk: f64,
    pub samples: u32,
    pub note: String,
}

#[derive(Default)]
pub struct HunterModel {
    pub counts: Mutex<BTreeMap<String, SpotCounts>>,
    pub exploits: Mutex<Vec<ExploitRecord>>,
    pub hand_no: Mutex<u64>,
}

/// Spot type of the decision the player at `seat` is facing, if it is tracked.
pub fn spot_key(st: &PublicState, seat: usize) -> Option<String> {
    let legal = st.legal.as_ref()?;
    if st.street == Street::Preflop {
        let my_raises = st.actions.iter().filter(|a| a.street == Street::Preflop && a.seat == seat && matches!(a.kind, ActKind::Raise | ActKind::Bet)).count();
        let raises = st.actions.iter().filter(|a| a.street == Street::Preflop && matches!(a.kind, ActKind::Raise | ActKind::Bet)).count();
        return match (my_raises, raises) {
            (1, 2) => Some("pf:vs3bet".into()),
            (0, 1) => Some("pf:vsopen".into()),
            _ => None,
        };
    }
    let live = st.live_seats();
    if live.len() != 2 {
        return None;
    }
    let opp = *live.iter().find(|&&s| s != seat)?;
    let ip = crate::preflop::game::postflop_rank(st.positions[seat]) > crate::preflop::game::postflop_rank(st.positions[opp]);
    let pos = if ip { "ip" } else { "oop" };
    let street = st.street.name();
    if legal.can_check {
        Some(format!("opt:{street}:{pos}"))
    } else {
        let bet = (legal.current_bet - legal.committed) as f64;
        let pot_before = (st.pot as f64 - bet).max(1.0);
        let size = if bet / pot_before <= 0.55 { "small" } else { "big" };
        Some(format!("fb:{street}:{pos}:{size}"))
    }
}

impl HunterModel {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn observe_preflop(&self, key: &str, act: Act) {
        // vs-open is displayed as counts only and never used for widening.
        self.observe(key, act, false, (key == "pf:vs3bet").then_some(FOLD_TO_3BET));
    }

    pub fn observe_postflop(&self, st: &PublicState, seat: usize, act: Act, view: &NodeView, frequencies: &[f32]) {
        let Some(key) = spot_key(st, seat) else { return };
        let can_check = st.legal.as_ref().unwrap().can_check;
        if let Some(rate) = solver_rate(view, frequencies, can_check) {
            self.observe(&key, act, can_check, Some(rate));
        }
    }

    fn observe(&self, key: &str, act: Act, can_check: bool, baseline: Option<f64>) {
        let mut c = self.counts.lock().unwrap();
        let e = c.entry(key.to_string()).or_default();
        e.n += 1;
        if let Some(rate) = baseline {
            let taken = if can_check { matches!(act, Act::BetTo(_)) } else { act == Act::Fold };
            e.residual_sum += f64::from(taken) - rate;
        }
        match act {
            Act::Fold => e.fold += 1,
            Act::Check => e.check += 1,
            Act::Call => e.call += 1,
            Act::BetTo(_) => {
                if can_check {
                    e.bet += 1
                } else {
                    e.raise += 1
                }
            }
        }
    }

    pub fn counts(&self, key: &str) -> Option<SpotCounts> {
        self.counts.lock().unwrap().get(key).cloned()
    }

    fn record(&self, spot: &str, observed: f32, solver: f64, shrunk: f64, samples: u32, note: String) {
        let hand_no = *self.hand_no.lock().unwrap();
        let mut ex = self.exploits.lock().unwrap();
        ex.push(ExploitRecord { hand_no, spot: spot.to_string(), observed, solver, shrunk, samples, note });
    }

    /// Preflop: if the hero folds to 3-bets much more than a balanced player (about 55% at
    /// these sizes), widen 3-bets with weaker hands, scaled by the excess. Returns a note.
    pub fn adjust_preflop(&self, st: &PublicState, hero: usize, node: &ChartNode, _key: &str, class: usize, strength: &[f64], choices: &mut [(PfChoice, f64)]) -> Option<String> {
        if node.level != 1 {
            return None;
        }
        // only when the hero is the opener
        let opener = st.actions.iter().find(|a| a.street == Street::Preflop && matches!(a.kind, ActKind::Raise | ActKind::Bet))?.seat;
        if opener != hero {
            return None;
        }
        let c = self.counts("pf:vs3bet")?;
        let f = c.shrunk(FOLD_TO_3BET);
        if f <= FOLD_TO_3BET {
            return None;
        }
        let mut sorted: Vec<f64> = strength.to_vec();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let weakish = strength[class] < sorted[sorted.len() * 3 / 4];
        if !weakish {
            return None;
        }
        let boost = 1.0 + 4.0 * (f - FOLD_TO_3BET);
        let fold_i = choices.iter().position(|c| c.0 == PfChoice::Fold)?;
        let raise_i = choices.iter().position(|c| matches!(c.0, PfChoice::Raise(_)))?;
        let extra = (choices[raise_i].1 * (boost - 1.0) + 0.05 * (boost - 1.0)).min(choices[fold_i].1);
        if extra <= 0.0 {
            return None;
        }
        choices[fold_i].1 -= extra;
        choices[raise_i].1 += extra;
        let note = format!("3-bets wider vs your opens (estimated fold rate {:.1}%)", 100.0 * f);
        self.record("pf:vs3bet", c.fold_freq(), FOLD_TO_3BET, f, c.n, note.clone());
        Some(note)
    }

    /// Only pay for a fresh solve if at least one hero response moves by two points.
    pub fn locked_spot(&self, _hs: &HandSolve, st: &PublicState, seat: usize, hero: usize, choice: &SpotChoice, max_wait: Duration) -> Option<(Arc<Spot>, String)> {
        let live = st.live_seats();
        if live.len() != 2 || !live.contains(&hero) {
            return None;
        }
        let base = &choice.spot;
        base.wait_quality(3.0, max_wait);
        let here = base.node(&choice.line, false).ok()?;
        let ip = crate::preflop::game::postflop_rank(st.positions[hero]) > crate::preflop::game::postflop_rank(st.positions[seat]);
        let pos = if ip { "ip" } else { "oop" };
        let street = st.street.name();
        let mut locks = Vec::new();
        let mut notes = Vec::new();
        for a in &here.actions {
            let mut line = choice.line.clone();
            line.push(a.action);
            let Ok(next) = base.node(&line, true) else { continue };
            if next.terminal || next.chance {
                continue;
            }
            let can_check = a.action == LineAction::Check;
            let key = if a.action.is_aggressive() {
                // Match spot_key even on raises: use the amount left to call.
                let bet = next.committed[here.player] - next.committed[next.player];
                let pot_before = next.pot - bet;
                let size = if bet as f64 / pot_before.max(1) as f64 <= 0.55 { "small" } else { "big" };
                format!("fb:{street}:{pos}:{size}")
            } else if can_check {
                format!("opt:{street}:{pos}")
            } else {
                continue;
            };
            let Some(c) = self.counts(&key) else { continue };
            let Some(rate) = solver_rate(&next, &next.range_frequencies(), can_check) else { continue };
            let Some(target) = c.lock_target(rate) else { continue };
            let (lock, raw, action) = if can_check {
                (lock_bet_frequency(&next, &line, target as f32), c.bet_freq(), "bet")
            } else {
                (lock_fold_frequency(&next, &line, target as f32), c.fold_freq(), "fold")
            };
            if let Some(lock) = lock {
                locks.push(lock);
                let note = format!("after {} on the {street}, locks your {action} rate at {:.1}%", a.label, 100.0 * target);
                self.record(&key, raw, rate, target, c.n, note.clone());
                notes.push(note);
            }
        }
        if locks.is_empty() {
            return None;
        }
        let mut spec = base.spec.clone();
        spec.locks = locks;
        let targets = match spec.preset {
            TreePreset::Flop => SolveTargets { target_pct: 2.5, max_secs: 12.0, background: false },
            TreePreset::Turn => SolveTargets { target_pct: 0.6, max_secs: 6.0, background: false },
            _ => SolveTargets { target_pct: 0.3, max_secs: 3.0, background: false },
        };
        let spot = Spot::start(spec, Arc::new(SolveCache::disabled()), targets);
        spot.wait_quality(targets.target_pct, Duration::from_secs_f64(targets.max_secs + 2.0));
        Some((spot, format!("node-locked: {}", notes.join("; "))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centers_each_decision_before_pooling() {
        let model = HunterModel::new();
        model.observe("fb", Act::Fold, false, Some(0.8));
        model.observe("fb", Act::Call, false, Some(0.2));
        let c = model.counts("fb").unwrap();
        assert_eq!(c.fold_freq(), 0.5);
        assert!((c.shrunk(0.1) - 0.1).abs() < 1e-12);
        assert_eq!(c.lock_target(0.1), None);
        model.observe("opt", Act::BetTo(500), true, Some(0.2));
        model.observe("opt", Act::Check, true, Some(0.1));
        let bets = model.counts("opt").unwrap();
        assert!((bets.shrunk(0.6) - (0.6 + 0.7 / 22.0)).abs() < 1e-12);
    }

    #[test]
    fn locks_from_first_sample_and_checks_shift_after_clamping() {
        let mut c = SpotCounts::default();
        assert_eq!(c.shrunk(0.4), 0.4);
        c.n = 1;
        c.residual_sum = 0.6;
        assert_eq!(c.lock_target(0.4), Some(0.4 + 0.6 / 21.0));
        assert_eq!(c.shrunk(0.99), 1.0);
        assert_eq!(c.lock_target(0.99), None);
        c.residual_sum = -0.42;
        assert_eq!(c.lock_target(0.02), Some(0.0));
        assert_eq!(c.shrunk(0.01), 0.0);
        c.residual_sum = -0.419;
        assert_eq!(c.lock_target(0.4), None);
    }

    #[test]
    fn preflop_uses_twenty_hands_at_fifty_five_percent() {
        let model = HunterModel::new();
        model.observe_preflop("pf:vs3bet", Act::Fold);
        let c = model.counts("pf:vs3bet").unwrap();
        assert!((c.shrunk(FOLD_TO_3BET) - 12.0 / 21.0).abs() < 1e-12);
    }
}
