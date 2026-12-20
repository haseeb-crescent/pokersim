# What the grades depend on

Measured on 18-19 December 2026 (section 4: 20 December) on an Apple M5 Max. Every number is a count over the spots listed at the end. Nothing is extrapolated to other spots.

## Results that contradict the report

1. **The −0.270 bb/hand is not "rake plus value the formula fails to hand back".** Rake alone is 0.365 bb/hand, more than the whole gap. The flop formula hands back 0.104 bb/hand *more* than the solver says the players keep, which hides part of the rake.
2. **One bet size on later streets is not free.** [`docs/SOLVER.md`](../../docs/SOLVER.md) said "one size each is enough", and now gives these figures instead. With the turn and river menus of the re-solves, 11.6% of reach-weighted flop grades change, against 1.4% when the same tree is only solved more tightly. Nearly all move by one category (0.76% move two or more).
3. **About one grade in seven changes with a more precise solve.** Reach-weighted, 14.0% of grades differ, 0.53% by two or more categories. The live grade is the harsher one in 11.7% of grades and the milder one in 2.3%.
4. **The coach graded every action "Best" when the solver never gets there with your hand.** This covers 51,837 of 349,845 hand decisions (14.8%). The solver library returns an EV of 0 for every action of a hand whose own reach is exactly zero, so the EV loss was 0. The grade was then "Best" even for a call the solver would never make. These decisions are not in the agreement figures below. The coach now re-solves the street for them, and returns "Unsolved" where that gives no EV either: see [section 4](#4-what-do-decisions-after-a-deviation-grade-as).

What holds up: the action the live solve ranks best costs 0.5% of the pot or more in only 0.17% of reach-weighted decisions, by the precise solve. Counting every hand and line equally, however rare, it is 9.3%.

## 1. Do postflop grades survive a more precise solve?

80 heads-up flop spots, each solved twice with the live spec: once with the live stopping rule (0.75% of pot or 45 s), once to 0.1% of pot. All 80 precise solves reached 0.1% (worst 0.0999%, slowest 397 s), so the 10-minute cap never applied. The precise solve counts as the truth.

**Weighted by how often the hand reaches the decision** (each spot counts equally):

| Pot type | Spots | Grades | Identical | One off | Two or more off |
|---|---:|---:|---:|---:|---:|
| Single-raised | 32 | 302,824 | 89.6% | 10.2% | 0.22% |
| 3-bet | 24 | 138,952 | 82.9% | 16.7% | 0.42% |
| 4-bet | 12 | 35,528 | 80.7% | 17.9% | 1.38% |
| Limped | 12 | 264,002 | 87.4% | 11.7% | 0.90% |
| **All** | 80 | 741,306 | 86.0% | 13.5% | 0.53% |

**Unweighted** (every hand and action counts once, however rare):

| Pot type | Spots | Grades | Identical | One off | Two or more off |
|---|---:|---:|---:|---:|---:|
| Single-raised | 32 | 302,824 | 85.6% | 11.0% | 3.32% |
| 3-bet | 24 | 138,952 | 81.9% | 14.9% | 3.28% |
| 4-bet | 12 | 35,528 | 79.9% | 14.1% | 6.04% |
| Limped | 12 | 264,002 | 85.8% | 12.0% | 2.17% |
| **All** | 80 | 741,306 | 84.7% | 12.2% | 3.03% |

The same figures are in [`grade_agreement_by_pot_type.csv`](grade_agreement_by_pot_type.csv).

The large disagreements sit on lines the solver almost never takes (unweighted):

| How often the line is taken | Grades | Identical | One off | Two or more off |
|---|---:|---:|---:|---:|
| 10% or more | 290,982 | 87.9% | 11.5% | 0.59% |
| 1% to 10% | 131,340 | 87.7% | 11.6% | 0.68% |
| 0.1% to 1% | 66,118 | 88.3% | 10.5% | 1.19% |
| under 0.1% | 252,866 | 78.6% | 13.9% | 7.55% |

### Does the best action change?

Share of hand decisions where the highest-EV action differs, and where the live pick also costs 0.5% of the pot or more by the precise solve:

| Pot type | Differs (weighted) | Costs ≥ 0.5% (weighted) | Differs (unweighted) | Costs ≥ 0.5% (unweighted) |
|---|---:|---:|---:|---:|
| Single-raised | 19.2% | 0.01% | 21.5% | 13.00% |
| 3-bet | 27.7% | 0.12% | 21.8% | 9.51% |
| 4-bet | 17.1% | 0.69% | 21.3% | 14.70% |
| Limped | 34.5% | 0.25% | 21.9% | 4.18% |
| **All** | 23.5% | 0.17% | 21.7% | 9.31% |

Most differences are between actions of nearly equal EV, where the solver mixes.

### Error in the EV loss

Absolute difference between the live and the precise EV loss, in % of the pot at the decision:

| Weighted | Median | 75th | 90th | 95th | 99th | Max | Mean signed error |
|---|---:|---:|---:|---:|---:|---:|---:|
| Single-raised | 0.10 | 0.31 | 0.63 | 0.97 | 2.53 | 664 | +0.13 |
| 3-bet | 0.16 | 0.50 | 1.00 | 1.51 | 3.52 | 316 | +0.23 |
| 4-bet | 0.23 | 0.78 | 1.65 | 2.65 | 5.37 | 106 | +0.23 |
| Limped | 0.22 | 0.65 | 1.31 | 1.91 | 4.39 | 104 | +0.30 |
| **All** | 0.14 | 0.45 | 0.99 | 1.53 | 3.69 | 664 | +0.19 |

| Unweighted | Median | 75th | 90th | 95th | 99th | Max | Mean signed error |
|---|---:|---:|---:|---:|---:|---:|---:|
| Single-raised | 0.27 | 2.01 | 10.44 | 20.12 | 67.81 | 664 | -1.54 |
| 3-bet | 0.36 | 1.55 | 6.61 | 16.47 | 67.78 | 316 | -0.56 |
| 4-bet | 0.58 | 3.46 | 15.83 | 31.84 | 72.81 | 106 | -1.03 |
| Limped | 0.34 | 1.52 | 5.82 | 14.94 | 52.10 | 104 | -1.17 |
| **All** | 0.32 | 1.72 | 8.36 | 18.54 | 62.94 | 664 | -1.20 |

A positive signed error means the live solve overstates the loss.

### The ten worst disagreements

Ranked by categories apart, then by EV-loss error. Suit variants of one hand are collapsed into one row. Reach is the probability of the line, or of the line with that exact hand, given the spot.

| # | Spot | To act | Hand | Action graded | Pot (bb) | Live | Precise | Live: EV in bb (frequency) | Precise: EV in bb (frequency) | Line reach | Hand reach |
|---:|---|---|---|---|---:|---|---|---|---|---:|---:|
| 1 | SRP-05 8cTdJh, BB vs CO | CO after: Bet 1.8bb | 9h7h (+3 suit variants) | Call | 7.3 | Best, 0.0% | Blunder, 410.3% | Fold +0.00 (0.0%); Call +16.58 (0.5%); Raise to 5.5bb +15.85 (99.5%) | Fold +0.00 (0.0%); Call -30.03 (1.1%); Raise to 5.5bb -19.87 (98.9%) | 2.3e-07 | 8.2e-10 |
| 2 | SRP-05 8cTdJh, BB vs CO | CO after: Bet 1.8bb | QhQd (+4 suit variants) | Call | 7.3 | Best, 0.0% | Blunder, 386.4% | Fold +0.00 (0.0%); Call +3.12 (8.3%); Raise to 5.5bb +2.04 (91.7%) | Fold +0.00 (0.0%); Call -28.29 (8.7%); Raise to 5.5bb -24.77 (91.3%) | 2.3e-07 | 4.9e-10 |
| 3 | SRP-27 3c9c9d, SB vs BB | BB after: Bet 4.5bb | AcQc | Call | 10.5 | Best, 0.0% | Blunder, 361.5% | Fold +0.00 (15.9%); Call +8.00 (9.1%); Raise to 13.5bb +7.26 (75.0%) | Fold +0.00 (15.1%); Call -37.96 (9.3%); Raise to 13.5bb -44.14 (75.5%) | 2.9e-07 | 2.1e-11 |
| 4 | SRP-27 3c9c9d, SB vs BB | BB after: Bet 4.5bb | AcJc | Call | 10.5 | Best, 0.0% | Blunder, 348.1% | Fold +0.00 (14.9%); Call +8.04 (8.3%); Raise to 13.5bb +7.23 (76.8%) | Fold +0.00 (14.5%); Call -36.55 (8.4%); Raise to 13.5bb -46.00 (77.1%) | 2.9e-07 | 4.6e-10 |
| 5 | SRP-27 3c9c9d, SB vs BB | BB after: Bet 4.5bb | 5c4c | Raise to 13.5bb | 10.5 | Best, 0.0% | Blunder, 343.5% | Fold +0.00 (9.0%); Call +3.19 (81.5%); Raise to 13.5bb +6.01 (9.5%) | Fold +0.00 (8.5%); Call -21.25 (81.6%); Raise to 13.5bb -36.06 (9.8%) | 2.9e-07 | 5.1e-10 |
| 6 | SRP-27 3c9c9d, SB vs BB | BB after: Bet 4.5bb | 9s6h (+3 suit variants) | Call | 10.5 | Best, 0.0% | Blunder, 316.6% | Fold +0.00 (0.0%); Call +13.78 (8.2%); Raise to 13.5bb +12.56 (91.8%) | Fold +0.00 (0.0%); Call -33.24 (8.2%); Raise to 13.5bb -41.29 (91.7%) | 2.9e-07 | 5e-10 |
| 7 | SRP-27 3c9c9d, SB vs BB | BB after: Bet 4.5bb | 9h6h (+1 suit variant) | Call | 10.5 | Best, 0.0% | Blunder, 316.6% | Fold +0.00 (0.0%); Call +13.78 (8.2%); Raise to 13.5bb +12.56 (91.8%) | Fold +0.00 (0.0%); Call -33.24 (8.3%); Raise to 13.5bb -41.29 (91.7%) | 2.9e-07 | 5.1e-10 |
| 8 | SRP-27 3c9c9d, SB vs BB | BB after: Bet 4.5bb | Ad9h (+3 suit variants) | Call | 10.5 | Best, 0.0% | Blunder, 297.8% | Fold +0.00 (0.0%); Call +14.13 (7.7%); Raise to 13.5bb +12.43 (92.3%) | Fold +0.00 (0.0%); Call -31.27 (7.8%); Raise to 13.5bb -39.11 (92.2%) | 2.9e-07 | 5.1e-10 |
| 9 | SRP-27 3c9c9d, SB vs BB | BB after: Bet 4.5bb | Ah9h (+1 suit variant) | Call | 10.5 | Best, 0.0% | Blunder, 297.0% | Fold +0.00 (0.0%); Call +13.42 (6.7%); Raise to 13.5bb +11.27 (93.3%) | Fold +0.00 (0.0%); Call -31.19 (6.7%); Raise to 13.5bb -38.56 (93.2%) | 2.9e-07 | 5.1e-10 |
| 10 | SRP-27 3c9c9d, SB vs BB | BB after: Bet 4.5bb | AdQd | Raise to 13.5bb | 10.5 | Best, 0.0% | Blunder, 268.4% | Fold +0.00 (11.9%); Call +3.53 (87.9%); Raise to 13.5bb +4.38 (0.2%) | Fold +0.00 (11.4%); Call -18.93 (88.0%); Raise to 13.5bb -28.18 (0.5%) | 2.9e-07 | 2.1e-11 |

All ten are on lines taken less than once in a million times, so a player following the solver never sees them. A player who makes an unusual bet can.

The ten worst among hands that reach the decision at least once in 10,000 times:

| # | Spot | To act | Hand | Action graded | Pot (bb) | Live | Precise | Live: EV in bb (frequency) | Precise: EV in bb (frequency) | Line reach | Hand reach |
|---:|---|---|---|---|---:|---|---|---|---|---:|---:|
| 1 | Limped-02 3cJdQh, SB vs BB | SB after: Bet 0.7bb, Raise to 2.0bb | AdQd | All-in 99bb | 4.6 | Correct, 3.1% | Blunder, 35.3% | Fold +0.00 (0.0%); Call +3.91 (88.3%); All-in 99bb +3.76 (11.7%) | Fold +0.00 (0.0%); Call +3.71 (100.0%); All-in 99bb +2.07 (0.0%) | 0.025 | 0.0001 |
| 2 | 4BP-07 3c7dQc, HJ vs CO | CO after: Bet 12.9bb | AcKh (+1 suit variant) | Raise to 38.6bb | 51.9 | Mistake, 10.2% | Best, 0.1% | Fold +0.00 (4.3%); Call +0.86 (95.7%); Raise to 38.6bb -4.43 (0.0%); All-in 81.2bb -13.06 (0.0%) | Fold +0.00 (0.0%); Call +1.29 (99.7%); Raise to 38.6bb +1.26 (0.3%); All-in 81.2bb -0.41 (0.0%) | 0.085 | 0.00087 |
| 3 | 4BP-07 3c7dQc, HJ vs CO | HJ after: Bet 12.9bb, All-in 81.2bb | KsKh (+2 suit variants) | Fold | 133.1 | Best, 0.0% | Mistake, 9.6% | Fold +0.00 (1.5%); Call -1.48 (98.5%) | Fold +0.00 (0.0%); Call +12.80 (100.0%) | 0.0027 | 0.00015 |
| 4 | Limped-03 5c9dAh, SB vs BB | SB after: Bet 0.7bb, Raise to 2.0bb | 5s5d | All-in 99bb | 4.6 | Best, 0.0% | Mistake, 9.4% | Fold +0.00 (0.0%); Call +8.12 (93.2%); All-in 99bb +8.15 (6.8%) | Fold +0.00 (0.0%); Call +7.99 (100.0%); All-in 99bb +7.55 (0.0%) | 0.25 | 0.00045 |
| 5 | 3BP-19 TcJdJh, UTG vs HJ | HJ after: Bet 12.4bb | KcJc (+1 suit variant) | Raise to 37.1bb | 28.9 | Mistake, 9.4% | Best, 0.0% | Fold +0.00 (0.0%); Call +31.46 (93.5%); Raise to 37.1bb +28.75 (6.5%) | Fold +0.00 (0.0%); Call +30.07 (98.0%); Raise to 37.1bb +30.24 (2.0%) | 0.013 | 0.00014 |
| 6 | 3BP-02 4c6dQh, BB vs BTN | BTN after: Bet 16.9bb | 8h8d (+1 suit variant) | Raise to 50.6bb | 39.4 | Best, 0.4% | Mistake, 9.1% | Fold +0.00 (0.0%); Call +0.42 (100.0%); Raise to 50.6bb +0.25 (0.0%); All-in 89bb -6.54 (0.0%) | Fold +0.00 (0.0%); Call +0.32 (100.0%); Raise to 50.6bb -3.26 (0.0%); All-in 89bb -8.26 (0.0%) | 0.039 | 0.00019 |
| 7 | SRP-32 9c9dQc, SB vs UTG | SB after: Check, Bet 4.5bb | AhQd (+3 suit variants) | Raise to 13.5bb | 10.5 | Mistake, 7.6% | Best, 0.1% | Fold +0.00 (0.0%); Call +0.98 (100.0%); Raise to 13.5bb +0.18 (0.0%) | Fold +0.00 (0.0%); Call +1.02 (100.0%); Raise to 13.5bb +1.02 (0.0%) | 0.75 | 0.022 |
| 8 | 3BP-17 6c9dAc, HJ vs BTN | HJ after: Check, Bet 12.4bb | 9h9c (+1 suit variant) | Raise to 37.1bb | 28.9 | Mistake, 7.5% | Best, 0.1% | Fold +0.00 (0.0%); Call +40.73 (99.1%); Raise to 37.1bb +38.55 (0.9%) | Fold +0.00 (0.0%); Call +41.97 (99.8%); Raise to 37.1bb +41.94 (0.2%) | 0.078 | 0.00049 |
| 9 | 3BP-19 TcJdJh, UTG vs HJ | HJ after: Bet 12.4bb | QsJs | Raise to 37.1bb | 28.9 | Mistake, 7.1% | Best, 0.0% | Fold +0.00 (0.0%); Call +26.74 (98.6%); Raise to 37.1bb +24.69 (1.4%) | Fold +0.00 (0.0%); Call +26.58 (92.0%); Raise to 37.1bb +26.90 (8.0%) | 0.013 | 0.00016 |
| 10 | 4BP-07 3c7dQc, HJ vs CO | CO after: Bet 12.9bb | 9c8c | All-in 81.2bb | 51.9 | Mistake, 7.6% | Best, 0.5% | Fold +0.00 (0.0%); Call +11.79 (100.0%); Raise to 38.6bb +7.42 (0.0%); All-in 81.2bb +7.87 (0.0%) | Fold +0.00 (0.0%); Call +10.69 (99.7%); Raise to 38.6bb +7.80 (0.0%); All-in 81.2bb +10.44 (0.3%) | 0.085 | 0.00084 |

## 2. Is one bet size on later streets enough for flop grades?

20 of the spots above (10 single-raised, 10 3-bet), solved to 0.1% with the live tree (turn 66%, river 75%) and with a richer one: turn 33/75/125%, river 33/75/150%, with the raise caps of those presets. The flop menu is the same, so flop decisions line up one to one. The richer tree counts as the truth.

**No spot was stopped by memory.** The largest richer tree took 20.3 GB (SRP-02). No tree was shrunk.

The control solves the same 20 spots with the live tree to 0.05% instead of 0.1%. It shows how far grades move from leftover solver error alone.

| Comparison | Pot type | Spots | Grades | Identical | One off | Two or more off | Best action differs | …and costs ≥ 0.5% of pot | Unweighted: identical / one / two or more |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Live tree vs richer tree, both at 0.1% | Single-raised | 10 | 89,196 | 88.8% | 10.5% | 0.70% | 33.3% | 0.25% | 81.1% / 13.0% / 5.91% |
| Live tree vs richer tree, both at 0.1% | 3-bet | 10 | 56,028 | 88.1% | 11.1% | 0.82% | 33.6% | 0.45% | 79.5% / 14.6% / 5.84% |
| Live tree vs richer tree, both at 0.1% | **All** | 20 | 145,224 | 88.4% | 10.8% | 0.76% | 33.5% | 0.35% | 80.5% / 13.6% / 5.88% |
| Control: live tree, 0.1% vs 0.05% | Single-raised | 10 | 93,812 | 99.1% | 0.9% | 0.00% | 18.7% | 0.00% | 93.5% / 4.1% / 2.44% |
| Control: live tree, 0.1% vs 0.05% | 3-bet | 10 | 58,675 | 98.1% | 1.9% | 0.00% | 24.1% | 0.00% | 92.2% / 6.1% / 1.69% |
| Control: live tree, 0.1% vs 0.05% | **All** | 20 | 152,487 | 98.6% | 1.4% | 0.00% | 21.4% | 0.00% | 93.0% / 4.9% / 2.15% |
| What the app serves (0.75%) vs richer tree | Single-raised | 10 | 91,400 | 85.2% | 13.9% | 0.88% | 33.1% | 0.18% | 77.8% / 15.7% / 6.45% |
| What the app serves (0.75%) vs richer tree | 3-bet | 10 | 56,831 | 77.3% | 20.4% | 2.26% | 34.3% | 0.18% | 73.7% / 19.1% / 7.18% |
| What the app serves (0.75%) vs richer tree | **All** | 20 | 148,231 | 81.3% | 17.2% | 1.57% | 33.7% | 0.18% | 76.3% / 17.0% / 6.73% |

All columns are reach-weighted except the last.

So the richer later streets do change flop grades, well beyond solver error, but mostly by one category. The flop action ranked best by the live tree costs 0.5% of the pot or more in 0.35% of weighted decisions.

Absolute EV-loss error, live tree vs richer tree, reach-weighted, in % of pot:

| Pot type | Median | 75th | 90th | 95th | 99th | Max |
|---|---:|---:|---:|---:|---:|---:|
| Single-raised | 0.02 | 0.30 | 1.04 | 1.96 | 4.99 | 407 |
| 3-bet | 0.02 | 0.31 | 1.20 | 2.16 | 5.34 | 252 |
| **All** | 0.02 | 0.31 | 1.12 | 2.06 | 5.21 | 407 |

The ten worst among hands that reach the decision at least once in 10,000 times. Six are first actions by the big blind on SRP-05 (8cTdJh). Both trees check there more than 99.99% of the time, but the live tree rates a bet as good as a check, while the richer tree says it costs 6% to 10% of the pot:

| # | Spot | To act | Hand | Action graded | Pot (bb) | Live tree | Richer tree | Live tree: EV in bb (frequency) | Richer tree: EV in bb (frequency) | Line reach | Hand reach |
|---:|---|---|---|---|---:|---|---|---|---|---:|---:|
| 1 | SRP-09 4c5dTd, BB vs BTN | BTN after: Check, Bet 1.8bb, Raise to 5.5bb | TsTh | All-in 97.5bb | 12.8 | Best, 0.1% | Mistake, 9.8% | Fold +0.00 (0.0%); Call +24.10 (100.0%); All-in 97.5bb +24.09 (0.0%) | Fold +0.00 (0.0%); Call +25.89 (100.0%); All-in 97.5bb +24.63 (0.0%) | 0.057 | 0.00014 |
| 2 | SRP-05 8cTdJh, BB vs CO | BB, first to act | Qc9c (+3 suit variants) | Bet 4.1bb | 5.5 | Best, 0.0% | Mistake, 9.6% | Check +13.83 (100.0%); Bet 1.8bb +13.82 (0.0%); Bet 4.1bb +13.83 (0.0%) | Check +16.30 (100.0%); Bet 1.8bb +15.88 (0.0%); Bet 4.1bb +15.77 (0.0%) | 1 | 0.003 |
| 3 | SRP-05 8cTdJh, BB vs CO | BB, first to act | 9h7h (+2 suit variants) | Bet 4.1bb | 5.5 | Best, 0.1% | Mistake, 8.0% | Check +11.66 (100.0%); Bet 1.8bb +11.63 (0.0%); Bet 4.1bb +11.65 (0.0%) | Check +13.91 (100.0%); Bet 1.8bb +13.57 (0.0%); Bet 4.1bb +13.46 (0.0%) | 1 | 0.0031 |
| 4 | SRP-05 8cTdJh, BB vs CO | BB, first to act | Qc9c (+3 suit variants) | Bet 1.8bb | 5.5 | Best, 0.1% | Mistake, 7.7% | Check +13.83 (100.0%); Bet 1.8bb +13.82 (0.0%); Bet 4.1bb +13.83 (0.0%) | Check +16.30 (100.0%); Bet 1.8bb +15.88 (0.0%); Bet 4.1bb +15.77 (0.0%) | 1 | 0.003 |
| 5 | SRP-18 2cTdJc, BB vs HJ | HJ after: Check, Bet 4.1bb, Raise to 12.4bb | AcJh (+2 suit variants) | Fold | 22.0 | Best, 0.0% | Mistake, 6.7% | Fold +0.00 (3.7%); Call +0.01 (96.3%); All-in 97.5bb -2.88 (0.0%) | Fold +0.00 (0.0%); Call +1.47 (100.0%); All-in 97.5bb -1.00 (0.0%) | 0.052 | 0.0002 |
| 6 | SRP-12 TcJdQc, BB vs BTN | BTN after: Check, Bet 4.1bb, Raise to 12.4bb | 9c8c | All-in 97.5bb | 22.0 | Best, 0.1% | Mistake, 6.6% | Fold +0.00 (0.0%); Call +11.30 (88.5%); All-in 97.5bb +11.28 (11.5%) | Fold +0.00 (0.0%); Call +13.05 (100.0%); All-in 97.5bb +11.60 (0.0%) | 0.039 | 0.00011 |
| 7 | 3BP-14 2c6dQd, SB vs CO | SB after: Bet 6.9bb, Raise to 20.8bb | JdTd | All-in 90bb | 48.7 | Best, 0.0% | Mistake, 6.5% | Fold +0.00 (0.0%); Call +9.99 (77.2%); All-in 90bb +9.97 (22.8%) | Fold +0.00 (0.0%); Call +12.66 (100.0%); All-in 90bb +9.49 (0.0%) | 0.044 | 0.00045 |
| 8 | SRP-05 8cTdJh, BB vs CO | BB, first to act | KhTs (+8 suit variants) | Bet 4.1bb | 5.5 | Best, 0.3% | Mistake, 6.6% | Check +1.04 (100.0%); Bet 1.8bb +1.00 (0.0%); Bet 4.1bb +1.03 (0.0%) | Check +0.86 (100.0%); Bet 1.8bb +0.76 (0.0%); Bet 4.1bb +0.50 (0.0%) | 1 | 0.003 |
| 9 | SRP-05 8cTdJh, BB vs CO | BB, first to act | Js8s (+1 suit variant) | Bet 1.8bb | 5.5 | Best, 0.1% | Mistake, 6.1% | Check +6.67 (100.0%); Bet 1.8bb +6.67 (0.0%); Bet 4.1bb +6.57 (0.0%) | Check +7.68 (100.0%); Bet 1.8bb +7.34 (0.0%); Bet 4.1bb +7.23 (0.0%) | 1 | 0.003 |
| 10 | SRP-05 8cTdJh, BB vs CO | BB, first to act | KsTs | Bet 4.1bb | 5.5 | Best, 0.3% | Mistake, 6.1% | Check +1.00 (100.0%); Bet 1.8bb +0.98 (0.0%); Bet 4.1bb +0.98 (0.0%) | Check +0.82 (100.0%); Bet 1.8bb +0.74 (0.0%); Bet 4.1bb +0.48 (0.0%) | 1 | 0.003 |

The ten worst with no reach limit are in [`q2_coarse_vs_rich.json`](q2_coarse_vs_rich.json).

## 3. Where do the missing 0.270 bb go?

The six seats' EVs in the 100bb abstract preflop game sum to -0.27013 bb/hand in the shipped charts. Recomputing them from the charts gives -0.27013, and every seat matches to 0.00002 bb.

| Where it goes | bb/hand lost | Share of the total |
|---|---:|---:|
| (a) Rake on preflop all-ins (exact) | 0.003 | 1% |
| (b) Expected postflop rake in flop pots | 0.362 (± 0.002) | 134% |
| (c) Value `R × equity × pot` fails to hand back | −0.104 | −39% |
| Leftover: card-removal bookkeeping | 0.010 | 4% |
| Leftover: three-way all-in shares | 0.0001 | 0% |
| **Total** | **0.270** | **100%** |

(c) is negative: the formula pays out more than the solver does. (b) + (c) = 0.258 is exact. Only the line between them rests on the postflop solves.

The card-removal part exists because the preflop solver weights live players' chips by card-compatible hands and folded players' chips by independent ranges, so the two don't quite add up to one pot.

By pot type:

| Flop pots | Share of hands | Average pot (bb) | Rake, % of flop pot | Formula pays out, % of pot | (b) bb/hand | (c) bb/hand |
|---|---:|---:|---:|---:|---:|---:|
| Single-raised, 2 players | 19.19% | 5.8 | 11.8% | 90.6% | 0.1316 | -0.0262 |
| Single-raised, 3 players | 0.75% | 7.9 | 11.8% | 97.9% | 0.0070 | -0.0057 |
| 3-bet, 2 players | 8.99% | 20.2 | 9.3% | 93.8% | 0.1686 | -0.0566 |
| 3-bet, 3 players | 0.01% | 38.8 | 9.3% | 102.9% | 0.0005 | -0.0006 |
| 4-bet, 2 players | 0.94% | 43.7 | 6.7% | 97.3% | 0.0275 | -0.0162 |
| 4-bet, 3 players | 0.0016% | 58.9 | 6.7% | 88.9% | 0.0001 | +0.0000 |
| Limped, 2 players | 10.07% | 2.0 | 13.4% | 86.2% | 0.0269 | +0.0008 |

Rake exceeds 5% of the flop pot because the rake is taken from the final pot, after the later bets.

**What (b) rests on:** 160 solves to 0.5% of pot, 10 calibration spots on 16 flops each, with the calibration tree and the shipped ranges. The rake is the pot minus both players' EVs.

| Calibration spot | Pot (bb) | Flops | Rake, % of pot | Standard error | Min to max | Formula pays out |
|---|---:|---:|---:|---:|---:|---:|
| SRP BTN vs BB | 5.5 | 16 | 11.80% | 0.27 | 10.3 to 13.7 | 86.5% |
| SRP CO vs BB | 5.5 | 16 | 11.66% | 0.24 | 10.1 to 13.3 | 89.7% |
| SRP UTG vs BB | 5.5 | 16 | 11.52% | 0.21 | 9.8 to 12.6 | 94.2% |
| SRP SB vs BB | 6.0 | 16 | 12.32% | 0.32 | 9.6 to 14.3 | 88.3% |
| SRP CO vs BTN | 6.5 | 16 | 12.36% | 0.29 | 9.8 to 13.8 | 93.3% |
| 3BP BTN vs CO | 16.5 | 16 | 9.69% | 0.15 | 8.8 to 11.1 | 91.6% |
| 3BP BB vs BTN | 22.5 | 16 | 9.01% | 0.11 | 8.2 to 9.8 | 92.4% |
| 3BP SB vs BTN | 21.0 | 16 | 9.30% | 0.10 | 8.5 to 10.0 | 91.0% |
| 4BP CO vs BTN | 39.0 | 16 | 6.71% | 0.09 | 5.8 to 7.1 | 97.2% |
| Limped SB vs BB | 2.0 | 16 | 13.36% | 0.27 | 11.6 to 15.6 | 86.2% |

- Limped and 4-bet pots rest on one preflop spot each, 3-bet pots on three and single-raised pots on five. The standard errors cover variation between flops, not between preflop spots.
- Three-way flop pots use the heads-up rake share of their pot type, because the solver is heads-up only. They carry 0.0075 bb/hand of (b).
- **Cross-check:** the rake shares from the 80 precise solves of question 1 (live tree, other spots and flops) give (b) = 0.358 and (c) = −0.101. The conclusion is the same.

## 4. What do decisions after a deviation grade as?

**From real EVs in 12,110 of 13,261 cases (91.3%), and mostly not as "Best".** Before, every action in all of them was "Best". Now 42.4% of the grades are "Blunder", and 93.8% of the decisions have at least one action that is. The other 1,151 decisions (8.7%) still have no EV and come back as "Unsolved".

These are decisions the solver never reaches with that hand, because there is an earlier action on the street that it never takes with it. For them the coach now re-solves the street with a tremble: each earlier decision of the player is locked to the solve's own strategy `s`, moved toward the action taken, `(1 - 0.002) * s + 0.002 * e_taken`, for every hand.

**What it rests on:** the 10 measured spots with the most such decisions: Limped-11, SRP-12, Limped-09, Limped-07, SRP-11, SRP-01, SRP-07, SRP-10, SRP-21 and SRP-08. They hold 13,261 of the 51,837, on 77 lines. Lines that share the player's earlier actions share a solve, so 75 trembled solves cover them. The locks come from the live solves, the ones the 51,837 is counted in. The trembled solves ran to the precise setting, 0.1% of pot.

| | Best | Correct | Inaccuracy | Mistake | Blunder | Total |
|---|---:|---:|---:|---:|---:|---:|
| Grades (one per action) | 12,871 (43.1%) | 616 (2.1%) | 1,157 (3.9%) | 2,573 (8.6%) | 12,677 (42.4%) | 29,894 |
| Decisions, by their worst action | 55 (0.5%) | 95 (0.8%) | 168 (1.4%) | 429 (3.5%) | 11,363 (93.8%) | 12,110 |

Each decision has a best action, which is always "Best". That is 12,110 of the 12,871 "Best" grades, so only 761 other actions got one.

Grades per spot:

| Spot | Players | Flop | Lines | Solves | Decisions | Real EVs | Best | Correct | Inaccuracy | Mistake | Blunder |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Limped-11 | SB vs BB | 8cQdKc | 9 | 8 | 1,853 | 1,449 | 1,548 | 40 | 100 | 95 | 1,626 |
| SRP-12 | BB vs BTN | TcJdQc | 8 | 8 | 1,414 | 1,374 | 1,480 | 77 | 154 | 332 | 1,469 |
| Limped-09 | SB vs BB | 5c9dAc | 6 | 6 | 1,413 | 1,109 | 1,205 | 22 | 13 | 35 | 1,228 |
| Limped-07 | SB vs BB | 3cTdKc | 9 | 8 | 1,388 | 1,097 | 1,176 | 31 | 3 | 58 | 1,179 |
| SRP-11 | BB vs BTN | 7c8cJd | 7 | 7 | 1,278 | 1,192 | 1,274 | 66 | 170 | 232 | 1,355 |
| SRP-01 | BB vs BTN | 2c9dTh | 7 | 7 | 1,222 | 1,222 | 1,277 | 69 | 128 | 382 | 1,294 |
| SRP-07 | BB vs BTN | 2c4dTd | 8 | 8 | 1,206 | 1,206 | 1,259 | 78 | 176 | 367 | 1,149 |
| SRP-10 | BB vs BTN | 5c8cQd | 8 | 8 | 1,196 | 1,170 | 1,266 | 76 | 140 | 410 | 1,150 |
| SRP-21 | SB vs BB | TcQdAh | 7 | 7 | 1,154 | 1,154 | 1,201 | 78 | 113 | 276 | 1,150 |
| SRP-08 | BB vs BTN | 3c4d9c | 8 | 8 | 1,137 | 1,137 | 1,185 | 79 | 160 | 386 | 1,077 |

**The decisions without an EV** are all the decisions on 8 of the 77 lines, each ending in an all-in. The player's hands do reach these points with the tremble, but in the trembled solve the opponent never moves all-in there with any hand, so there is nothing to take an EV against. In a one-off check (not in the JSON), those 8 lines were solved again with the app's own settings, 0.75% of pot or 45 s. That gave real EVs for 353 of the 1,151, so on these lines the app returns "Unsolved" less often than the table suggests.

**Check against the precise solve:** 2,298 of the decisions do have reach and an EV in the precise solve of question 1, which has no tremble. Of their 5,291 grades, 89.7% are identical to the trembled ones, 7.3% are one category off and 3.0% two or more.

**A second gap, not in the 51,837:** in 9,540 more hand decisions over the 80 live solves, the player's hand does reach the decision, but no opponent hand that fits with it does. The library returns 0 for every action there too, so the coach also graded them all "Best". The tremble is on the player's actions only and does not help, so they are now "Unsolved".

Full counts, per line and per solve: [`q4_tremble.json`](q4_tremble.json).

## How it was measured

- **Spots:** a fixed sample of the pre-solve priority order: for each pot type, systematic sampling down the list with probability proportional to line frequency × flop frequency. Taking the top of the list instead would give only low rainbow boards, because ties are broken by card order.
- **4-bet spots:** every 4-bet line is rarer than pre-solve's default cut of 0.002, so they come from the same order with the cut lowered to 0.0005.
- **Pot type** is the number of preflop raises, as the coach counts it. A limp that gets raised is single-raised.
- **Grading** uses the app's own `label_from_ev` with the inputs the coach passes. On one 3-bet spot, all 1,980 grades and EV losses matched the coach's output exactly.
- **What is graded:** every flop decision × every hand with nonzero reach in both solves × every legal action. 8,089 hand decisions had reach in the precise solve but none in the live one. They are left out, because the app graded every action "Best" there when this was measured.
- **Weights:** a hand's reach is its own reach × the opponent's compatible reach in the reference solve. Each spot's weights are divided by its total, so each spot counts equally.
- **Ranges** are the chart ranges, as pre-solve uses. The app adds the hero's hand at a small weight when it is off-range. Those variants were not measured.
- **Live solves** ran one at a time, on all cores, with no other solve running. 11 of 12 limped spots hit the 45 s cap, and 10 of them stopped above 0.75% of pot (up to 2.63%). A slower machine would stop earlier and agree less.
- **Trembled solves** ran on 5 threads (the first 8) or 8 threads (the rest), two or three at a time. The slowest took 504 s and the least exact reached 0.09996% of pot. One had stopped at the 600 s cap at 0.106% on 5 threads, and was solved again on 8.
- **How exact the truth is:** on the 20 spots of the control, tightening 0.1% to 0.05% changes 1.4% of weighted grades and 7.0% of unweighted ones.

To repeat it (finished solves are skipped, so it can be stopped and restarted):

```bash
cargo run --release -p strategy --bin measure_grades -- solve live precise rich tight tremble
cargo run --release -p strategy --bin measure_grades -- report
cargo run --release -p strategy --bin measure_rake -- solve
cargo run --release -p strategy --bin measure_rake -- report
```

## Every spot

Exploitability is in % of the starting pot. Agreement is live vs precise.

| Spot | Players | Preflop | Flop | Live: reached | Live: time | Precise: reached | Precise: time | Grades | Identical (weighted) | Two or more off (weighted) |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| SRP-01 | BB vs BTN | F-F-F-R-F-C | 2c9dTh | 0.74% | 24.1 s | 0.096% | 138 s | 13,720 | 90.9% | 0.10% |
| SRP-02 | BB vs BTN | F-F-F-R-F-C | 4c9dKh | 0.67% | 25.3 s | 0.094% | 122 s | 10,239 | 89.9% | 0.01% |
| SRP-03 | BB vs BTN | F-F-F-R-F-C | 8cTdQh | 0.65% | 26.1 s | 0.095% | 120 s | 11,376 | 95.4% | 0.00% |
| SRP-04 | BB vs CO | F-F-R-F-F-C | 3c9dQh | 0.69% | 21.6 s | 0.096% | 131 s | 8,625 | 86.8% | 0.13% |
| SRP-05 | BB vs CO | F-F-R-F-F-C | 8cTdJh | 0.70% | 19.4 s | 0.098% | 85 s | 8,208 | 94.8% | 0.00% |
| SRP-06 | BB vs HJ | F-R-F-F-F-C | 4cQdKh | 0.72% | 17.9 s | 0.096% | 82 s | 7,159 | 72.6% | 0.01% |
| SRP-07 | BB vs BTN | F-F-F-R-F-C | 2c4dTd | 0.65% | 17.5 s | 0.098% | 126 s | 14,600 | 94.2% | 0.16% |
| SRP-08 | BB vs BTN | F-F-F-R-F-C | 3c4d9c | 0.72% | 15.7 s | 0.100% | 85 s | 14,177 | 91.7% | 0.18% |
| SRP-09 | BB vs BTN | F-F-F-R-F-C | 4c5dTd | 0.74% | 14.0 s | 0.095% | 76 s | 13,701 | 91.6% | 0.01% |
| SRP-10 | BB vs BTN | F-F-F-R-F-C | 5c8cQd | 0.61% | 15.1 s | 0.098% | 63 s | 14,253 | 94.7% | 0.00% |
| SRP-11 | BB vs BTN | F-F-F-R-F-C | 7c8cJd | 0.68% | 15.1 s | 0.099% | 69 s | 11,629 | 90.0% | 0.10% |
| SRP-12 | BB vs BTN | F-F-F-R-F-C | TcJdQc | 0.75% | 12.7 s | 0.097% | 55 s | 13,407 | 95.4% | 0.01% |
| SRP-13 | BB vs UTG | R-F-F-F-F-C | 4cQdKh | 0.72% | 15.9 s | 0.098% | 76 s | 6,120 | 90.0% | 0.03% |
| SRP-14 | BB vs CO | F-F-R-F-F-C | 2c6d9d | 0.64% | 13.9 s | 0.098% | 126 s | 11,601 | 92.9% | 0.03% |
| SRP-15 | BB vs CO | F-F-R-F-F-C | 3cJcAd | 0.67% | 11.8 s | 0.099% | 49 s | 10,632 | 91.2% | 0.00% |
| SRP-16 | BB vs CO | F-F-R-F-F-C | 5c9dQd | 0.64% | 12.1 s | 0.099% | 54 s | 11,085 | 97.1% | 0.00% |
| SRP-17 | BB vs CO | F-F-R-F-F-C | 8cJcAd | 0.68% | 11.1 s | 0.098% | 49 s | 10,263 | 94.1% | 0.00% |
| SRP-18 | BB vs HJ | F-R-F-F-F-C | 2cTdJc | 0.69% | 9.9 s | 0.098% | 50 s | 8,257 | 92.1% | 0.00% |
| SRP-19 | BB vs HJ | F-R-F-F-F-C | 4cQdKc | 0.73% | 9.7 s | 0.096% | 45 s | 6,630 | 85.7% | 0.00% |
| SRP-20 | BB vs HJ | F-R-F-F-F-C | 8cJcAd | 0.66% | 9.7 s | 0.096% | 50 s | 6,727 | 84.0% | 0.00% |
| SRP-21 | SB vs BB | F-F-F-F-C-R-C | TcQdAh | 0.72% | 17.9 s | 0.096% | 90 s | 8,428 | 91.7% | 0.00% |
| SRP-22 | BB vs UTG | R-F-F-F-F-C | 3cQdQh | 0.65% | 11.3 s | 0.097% | 71 s | 7,485 | 90.9% | 0.04% |
| SRP-23 | BB vs UTG | R-F-F-F-F-C | 7c7d9c | 0.75% | 9.8 s | 0.097% | 48 s | 6,153 | 92.0% | 0.04% |
| SRP-24 | SB vs BB | F-F-F-F-R-C | 6c8dTh | 0.68% | 25.5 s | 0.098% | 104 s | 12,870 | 85.5% | 0.44% |
| SRP-25 | SB vs BB | F-F-F-F-C-R-C | 3c5dKc | 0.65% | 13.3 s | 0.097% | 67 s | 8,889 | 93.6% | 0.03% |
| SRP-26 | BB vs CO | F-F-R-F-F-C | 2c4c8c | 0.67% | 9.3 s | 0.095% | 31 s | 8,771 | 84.5% | 0.00% |
| SRP-27 | SB vs BB | F-F-F-F-R-C | 3c9c9d | 0.70% | 16.9 s | 0.095% | 78 s | 10,115 | 79.5% | 0.37% |
| SRP-28 | BB vs HJ | F-R-F-F-F-C | 3c4c6c | 0.67% | 6.8 s | 0.097% | 26 s | 8,461 | 89.2% | 0.00% |
| SRP-29 | CO vs BTN | F-F-R-C-F-F | 3c4dTd | 0.75% | 7.9 s | 0.099% | 46 s | 5,587 | 88.8% | 0.35% |
| SRP-30 | HJ vs BTN | F-R-F-C-F-F | 4c7dKc | 0.70% | 7.9 s | 0.100% | 39 s | 5,346 | 86.8% | 0.08% |
| SRP-31 | UTG vs BTN | R-F-F-C-F-F | 2c7d8c | 0.65% | 6.7 s | 0.094% | 32 s | 4,410 | 91.2% | 0.03% |
| SRP-32 | SB vs UTG | R-F-F-F-C-F | 9c9dQc | 0.74% | 4.9 s | 0.100% | 30 s | 3,900 | 77.1% | 4.41% |
| 3BP-01 | SB vs BTN | F-F-F-R-R-F-C | 4c5dKh | 0.63% | 9.0 s | 0.096% | 84 s | 8,286 | 91.5% | 0.07% |
| 3BP-02 | BB vs BTN | F-F-F-R-F-R-C | 4c6dQh | 0.74% | 7.9 s | 0.096% | 61 s | 7,161 | 87.8% | 0.26% |
| 3BP-03 | CO vs BTN | F-F-R-R-F-F-C | 6c7dKh | 0.56% | 8.9 s | 0.099% | 38 s | 6,792 | 80.1% | 0.44% |
| 3BP-04 | SB vs CO | F-F-R-F-R-F-C | 8c9dTh | 0.46% | 6.0 s | 0.095% | 23 s | 6,247 | 96.9% | 0.00% |
| 3BP-05 | SB vs BTN | F-F-F-R-R-F-C | 2c8dTd | 0.54% | 5.9 s | 0.096% | 25 s | 8,494 | 82.7% | 0.03% |
| 3BP-06 | SB vs BTN | F-F-F-R-R-F-C | 5c7dAc | 0.73% | 6.6 s | 0.094% | 30 s | 8,735 | 72.2% | 0.02% |
| 3BP-07 | HJ vs BTN | F-R-F-R-F-F-C | 2c7dKh | 0.71% | 6.2 s | 0.097% | 26 s | 5,056 | 67.4% | 1.82% |
| 3BP-08 | BB vs BTN | F-F-F-R-F-R-C | 2c4d7d | 0.70% | 3.7 s | 0.078% | 30 s | 7,307 | 91.3% | 0.04% |
| 3BP-09 | BB vs BTN | F-F-F-R-F-R-C | 6c6d8c | 0.60% | 4.3 s | 0.099% | 34 s | 7,606 | 93.7% | 0.01% |
| 3BP-10 | UTG vs BTN | R-F-F-R-F-F-C | 2c5dAh | 0.67% | 5.6 s | 0.094% | 25 s | 4,548 | 84.8% | 0.00% |
| 3BP-11 | CO vs BTN | F-F-R-R-F-F-C | 4c4dJh | 0.72% | 4.1 s | 0.098% | 22 s | 5,161 | 79.1% | 0.28% |
| 3BP-12 | UTG vs CO | R-F-R-F-F-F-C | 2c5d9h | 0.65% | 7.7 s | 0.086% | 34 s | 4,148 | 79.2% | 1.34% |
| 3BP-13 | SB vs BB | F-F-F-F-C-R-R-C | 4cQcQd | 0.60% | 1.9 s | 0.092% | 12 s | 5,464 | 89.6% | 0.00% |
| 3BP-14 | SB vs CO | F-F-R-F-R-F-C | 2c6dQd | 0.74% | 5.7 s | 0.097% | 26 s | 7,252 | 80.3% | 0.10% |
| 3BP-15 | SB vs CO | F-F-R-F-R-F-C | TcTdKh | 0.73% | 3.7 s | 0.099% | 28 s | 4,464 | 88.8% | 0.25% |
| 3BP-16 | HJ vs CO | F-R-R-F-F-F-C | 7c9cJd | 0.70% | 3.2 s | 0.098% | 15 s | 4,353 | 84.6% | 0.00% |
| 3BP-17 | HJ vs BTN | F-R-F-R-F-F-C | 6c9dAc | 0.73% | 3.8 s | 0.099% | 15 s | 4,795 | 82.5% | 0.47% |
| 3BP-18 | BB vs CO | F-F-R-F-F-R-C | 6cAdAh | 0.70% | 4.0 s | 0.093% | 21 s | 4,641 | 76.8% | 0.05% |
| 3BP-19 | UTG vs HJ | R-R-F-F-F-F-C | TcJdJh | 0.70% | 3.9 s | 0.098% | 10 s | 3,832 | 89.6% | 0.02% |
| 3BP-20 | UTG vs CO | R-F-R-F-F-F-C | 2cJcQd | 0.66% | 3.6 s | 0.099% | 36 s | 4,499 | 89.8% | 0.03% |
| 3BP-21 | SB vs BTN | F-F-F-R-R-F-C | 7c8c9c | 0.75% | 3.8 s | 0.090% | 16 s | 7,083 | 73.2% | 0.11% |
| 3BP-22 | BB vs HJ | F-R-F-F-F-R-C | 3cJcAd | 0.63% | 2.8 s | 0.099% | 16 s | 3,162 | 85.9% | 0.04% |
| 3BP-23 | BB vs BTN | F-F-F-R-F-R-C | 2c3c7c | 0.66% | 2.3 s | 0.098% | 8 s | 6,686 | 77.6% | 1.00% |
| 3BP-24 | HJ vs BTN | F-R-F-R-F-F-C | 7cKcAc | 0.64% | 2.2 s | 0.093% | 9 s | 3,180 | 74.6% | 2.56% |
| 4BP-01 | CO vs BTN | F-F-R-R-F-F-R-C | 4c5dQh | 0.69% | 1.5 s | 0.091% | 6 s | 3,423 | 63.5% | 0.25% |
| 4BP-02 | HJ vs CO | F-R-R-F-F-F-R-C | 4c8dJh | 0.51% | 1.6 s | 0.085% | 6 s | 3,097 | 73.6% | 0.88% |
| 4BP-03 | SB vs BTN | F-F-F-R-R-F-R-C | 9cTdAh | 0.64% | 0.9 s | 0.093% | 4 s | 2,226 | 83.8% | 1.13% |
| 4BP-04 | HJ vs BTN | F-R-F-R-F-F-R-C | 5c6dJh | 0.52% | 0.9 s | 0.088% | 4 s | 2,565 | 75.4% | 8.01% |
| 4BP-05 | CO vs BTN | F-F-R-R-F-F-R-C | 3c8dKc | 0.69% | 1.0 s | 0.095% | 5 s | 3,001 | 88.9% | 0.12% |
| 4BP-06 | CO vs BTN | F-F-R-R-F-F-R-C | 7c8c8d | 0.55% | 0.8 s | 0.093% | 2 s | 3,164 | 89.6% | 0.00% |
| 4BP-07 | HJ vs CO | F-R-R-F-F-F-R-C | 3c7dQc | 0.69% | 0.6 s | 0.089% | 3 s | 3,376 | 75.9% | 4.43% |
| 4BP-08 | HJ vs CO | F-R-R-F-F-F-R-C | JcKcKd | 0.63% | 1.5 s | 0.097% | 5 s | 3,307 | 87.1% | 0.00% |
| 4BP-09 | SB vs BTN | F-F-F-R-R-F-R-C | 6c8cJd | 0.52% | 0.4 s | 0.068% | 1 s | 1,830 | 82.4% | 0.18% |
| 4BP-10 | BB vs BTN | F-F-F-R-F-R-R-C | 4c7c7d | 0.62% | 0.7 s | 0.095% | 3 s | 3,282 | 81.8% | 0.41% |
| 4BP-11 | HJ vs BTN | F-R-F-R-F-F-R-C | 3c5cJd | 0.65% | 0.6 s | 0.071% | 3 s | 2,879 | 79.9% | 0.89% |
| 4BP-12 | CO vs BTN | F-F-R-R-F-F-R-C | 6cTcAc | 0.73% | 0.4 s | 0.095% | 1 s | 3,378 | 81.4% | 1.97% |
| Limped-01 | SB vs BB | F-F-F-F-C-K | 2c7d8h | 2.03% | 46.0 s | 0.099% | 300 s | 23,327 | 82.6% | 1.31% |
| Limped-02 | SB vs BB | F-F-F-F-C-K | 3cJdQh | 2.63% | 46.0 s | 0.100% | 252 s | 21,431 | 68.6% | 5.01% |
| Limped-03 | SB vs BB | F-F-F-F-C-K | 5c9dAh | 2.43% | 46.1 s | 0.099% | 267 s | 20,722 | 82.3% | 2.10% |
| Limped-04 | SB vs BB | F-F-F-F-C-K | 9cTdKh | 2.15% | 46.7 s | 0.078% | 397 s | 19,557 | 82.9% | 0.56% |
| Limped-05 | SB vs BB | F-F-F-F-C-K | 2c5dAc | 1.02% | 45.6 s | 0.100% | 143 s | 24,227 | 90.4% | 0.04% |
| Limped-06 | SB vs BB | F-F-F-F-C-K | 3c4c8d | 0.91% | 45.6 s | 0.098% | 153 s | 25,182 | 91.9% | 0.11% |
| Limped-07 | SB vs BB | F-F-F-F-C-K | 3cTdKc | 0.97% | 45.7 s | 0.099% | 137 s | 21,250 | 89.1% | 0.70% |
| Limped-08 | SB vs BB | F-F-F-F-C-K | 4c9d9h | 1.10% | 45.7 s | 0.100% | 289 s | 22,994 | 93.9% | 0.04% |
| Limped-09 | SB vs BB | F-F-F-F-C-K | 5c9dAc | 0.75% | 45.5 s | 0.099% | 137 s | 21,580 | 93.3% | 0.10% |
| Limped-10 | SB vs BB | F-F-F-F-C-K | 6cKdKh | 1.13% | 45.7 s | 0.071% | 311 s | 18,915 | 83.7% | 0.77% |
| Limped-11 | SB vs BB | F-F-F-F-C-K | 8cQdKc | 0.75% | 45.7 s | 0.100% | 152 s | 22,036 | 93.6% | 0.14% |
| Limped-12 | SB vs BB | F-F-F-F-C-K | 3c4c5c | 0.71% | 29.1 s | 0.099% | 74 s | 22,781 | 96.2% | 0.02% |

### Spots with the richer tree

| Spot | Flop | Memory | Reached | Time | Identical (weighted) | Two or more off (weighted) | Control: reached | Control: identical (weighted) |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| SRP-02 | 4c9dKh | 20.3 GB | 0.060% | 4111 s | 89.8% | 0.11% | 0.050% | 99.5% |
| SRP-05 | 8cTdJh | 15.9 GB | 0.051% | 2574 s | 86.1% | 1.94% | 0.049% | 98.5% |
| SRP-09 | 4c5dTd | 12.5 GB | 0.100% | 1333 s | 86.8% | 0.93% | 0.049% | 99.0% |
| SRP-12 | TcJdQc | 12.2 GB | 0.084% | 2127 s | 86.9% | 1.12% | 0.048% | 99.1% |
| SRP-15 | 3cJcAd | 9.3 GB | 0.100% | 1705 s | 84.9% | 0.76% | 0.049% | 98.9% |
| SRP-18 | 2cTdJc | 8.0 GB | 0.098% | 808 s | 86.7% | 0.71% | 0.049% | 99.1% |
| SRP-21 | TcQdAh | 10.9 GB | 0.099% | 1248 s | 92.1% | 0.49% | 0.048% | 99.6% |
| SRP-25 | 3c5dKc | 6.6 GB | 0.099% | 855 s | 94.5% | 0.20% | 0.049% | 99.3% |
| SRP-28 | 3c4c6c | 3.9 GB | 0.100% | 968 s | 90.4% | 0.19% | 0.049% | 99.9% |
| SRP-31 | 2c7d8c | 4.4 GB | 0.100% | 821 s | 92.6% | 0.04% | 0.049% | 98.5% |
| 3BP-02 | 4c6dQh | 1.8 GB | 0.098% | 193 s | 91.1% | 0.52% | 0.049% | 98.9% |
| 3BP-04 | 8c9dTh | 1.7 GB | 0.100% | 180 s | 93.6% | 0.52% | 0.049% | 99.3% |
| 3BP-07 | 2c7dKh | 2.5 GB | 0.098% | 326 s | 78.8% | 2.68% | 0.050% | 95.4% |
| 3BP-09 | 6c6d8c | 1.1 GB | 0.097% | 142 s | 91.9% | 0.09% | 0.049% | 98.6% |
| 3BP-11 | 4c4dJh | 2.0 GB | 0.097% | 185 s | 82.4% | 0.99% | 0.047% | 97.9% |
| 3BP-14 | 2c6dQd | 1.1 GB | 0.097% | 139 s | 94.6% | 0.33% | 0.047% | 98.9% |
| 3BP-16 | 7c9cJd | 1.4 GB | 0.097% | 168 s | 89.4% | 0.91% | 0.050% | 98.8% |
| 3BP-19 | TcJdJh | 1.3 GB | 0.054% | 183 s | 87.8% | 0.30% | 0.050% | 97.0% |
| 3BP-21 | 7c8c9c | 0.7 GB | 0.100% | 79 s | 90.4% | 0.13% | 0.050% | 99.3% |
| 3BP-23 | 2c3c7c | 0.5 GB | 0.100% | 41 s | 86.1% | 0.96% | 0.050% | 98.5% |
