//! cargo run --release -p strategy --example hunter_report
use strategy::bots::hunter::SpotCounts;

// Start at P(X=0) and enumerate the binomial PMF by successive ratios.
fn binomial(n: u32, p: f64) -> impl Iterator<Item = (u32, f64)> {
    let mut mass = (1.0 - p).powi(n as i32);
    (0..=n).map(move |x| {
        let current = mass;
        mass *= f64::from(n - x) / f64::from(x + 1) * p / (1.0 - p);
        (x, current)
    })
}

fn main() {
    for n in [12, 30, 100] {
        let estimate = |x: u32| {
            SpotCounts {
                n,
                residual_sum: f64::from(x) - 0.4 * f64::from(n),
                ..Default::default()
            }
            .shrunk(0.4)
        };
        let mut bins = [0.0; 4];
        let mut mean_gap = 0.0;
        println!("n={n}  balanced |F-40%| (pp), probability");
        // At 40%, absolute gaps coincide when the counts straddle an integer mean.
        let mut distribution = std::collections::BTreeMap::new();
        for (x, mass) in binomial(n, 0.4) {
            let gap = (estimate(x) - 0.4).abs() * 100.0;
            let bin = [2.0, 6.0, 10.0].iter().filter(|&&t| gap + 1e-12 >= t).count();
            bins[bin] += mass;
            mean_gap += gap * mass;
            let entry = distribution.entry((5 * x).abs_diff(2 * n)).or_insert((gap, 0.0));
            entry.1 += mass;
        }
        for (gap, mass) in distribution.values() {
            println!("{gap:.8}, {mass:.12e}");
        }
        let mean: f64 = binomial(n, 0.68).map(|(x, mass)| mass * estimate(x)).sum();
        assert!((bins.iter().sum::<f64>() - 1.0).abs() < 1e-12);
        println!("n={n} bins [0,2), [2,6), [6,10), >=10 pp: {bins:.8?}, mean gap {mean_gap:.6} pp, E[F | p=68%] {:.6}%", mean * 100.0);
    }
}
