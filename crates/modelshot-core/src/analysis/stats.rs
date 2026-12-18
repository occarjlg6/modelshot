//! Small-sample analyses with explicit units. See docs/METHODOLOGY.md.

use super::Interval;

/// Two-sided exact binomial test conditional on the number of discordant
/// binary pairs. The suite size bound (52 per track) keeps arithmetic small.
pub(super) fn mcnemar(lost: usize, gained: usize) -> f64 {
    let n = lost + gained;
    let mut term = 0.5_f64.powi(n as i32);
    let mut sum = term;
    for k in 1..=lost.min(gained) {
        term *= (n + 1 - k) as f64 / k as f64;
        sum += term;
    }
    (sum * 2.0).min(1.0)
}

pub(super) fn holm(values: &[f64]) -> Vec<f64> {
    let mut order: Vec<_> = (0..values.len()).collect();
    order.sort_by(|&a, &b| values[a].total_cmp(&values[b]));
    let mut previous = 0.0_f64;
    let mut adjusted = vec![0.0; values.len()];
    for (i, &j) in order.iter().enumerate() {
        previous = previous.max(values[j] * (values.len() - i) as f64).min(1.0);
        adjusted[j] = previous;
    }
    adjusted
}

/// Deterministic SplitMix64 for resampling with replacement. Independent
/// of challenge generation. Index reduction uses multiplication-high.
struct Draws(u64);
impl Draws {
    fn pick(&mut self, values: &[f64]) -> f64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
        x ^= x >> 31;
        values[((u128::from(x) * values.len() as u128) >> 64) as usize]
    }
    fn mean(&mut self, values: &[f64]) -> f64 {
        (0..values.len()).map(|_| self.pick(values)).sum::<f64>() / values.len() as f64
    }
}

fn bootstrap(mut draw: impl FnMut(&mut Draws) -> f64) -> Option<Interval> {
    let mut rng = Draws(0x6d6f64656c73686f);
    let mut trials: Vec<f64> = (0..4000).map(|_| draw(&mut rng)).collect();
    trials.sort_by(f64::total_cmp);
    let (lo, hi) = (trials[99], trials[3899]);
    // A constant bootstrap distribution is uninformative in a small suite.
    (hi - lo > 1e-12).then_some(Interval { low: lo, high: hi })
}

pub(super) fn paired(differences: &[f64]) -> Option<Interval> {
    if differences.len() < 8 {
        return None;
    }
    bootstrap(|rng| rng.mean(differences))
}

pub(super) struct Group {
    pub old: Vec<f64>,
    pub new: Vec<f64>,
    pub weight: usize,
}

pub(super) fn independent(strata: &[Group]) -> Option<Interval> {
    let n = strata.iter().map(|g| g.weight).sum::<usize>();
    if n < 8 || strata.iter().any(|g| g.old.len() < 2 || g.new.len() < 2) {
        return None;
    }
    bootstrap(|rng| {
        strata
            .iter()
            .map(|g| (rng.mean(&g.new) - rng.mean(&g.old)) * g.weight as f64)
            .sum::<f64>()
            / n as f64
    })
}

/// Exact power for an unadjusted two-sided 5% McNemar test, assuming
/// independent binary pairs and user-specified discordance and effect sizes.
pub fn power(pairs: usize, discordance: f64, effect: f64) -> Option<f64> {
    if !(1..=256).contains(&pairs)
        || !(0.0..=1.0).contains(&discordance)
        || discordance == 0.0
        || !(0.0..=discordance).contains(&effect.abs())
    {
        return None;
    }
    let directional = (1.0 + effect.abs() / discordance) / 2.0;
    let binomial = |n: usize, k: usize, p: f64| {
        let mut choose = 1.0;
        for i in 1..=k.min(n - k) {
            choose *= (n + 1 - i) as f64 / i as f64;
        }
        choose * p.powi(k as i32) * (1.0 - p).powi((n - k) as i32)
    };
    let mut result = 0.0;
    for n in 1..=pairs {
        let prob = binomial(pairs, n, discordance);
        for k in 0..=n {
            if mcnemar(k, n - k) <= 0.05 {
                result += prob * binomial(n, k, directional);
            }
        }
    }
    Some(result.min(1.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_tails_and_adjustment() {
        assert_eq!(mcnemar(0, 0), 1.);
        assert_eq!(mcnemar(6, 0), 0.03125);
        assert_eq!(mcnemar(1, 7), 18.0 / 256.0);
        assert_eq!(mcnemar(3, 3), 1.);
        assert_eq!(holm(&[0.04, 0.01, 0.02]), [0.04, 0.03, 0.04]);
    }
    #[test]
    fn exact_power_limits() {
        assert_eq!(power(5, 1.0, 1.0), Some(0.0));
        assert_eq!(power(6, 1.0, 1.0), Some(1.0));
        assert_eq!(power(7, 0.1, 0.3), None);
        assert!(power(50, 0.25, 0.).unwrap() <= 0.05);
    }
    #[test]
    fn paired_intervals_resample_differences() {
        assert!(paired(&[1.; 20]).is_none());
        let xs = [-1., -1., 0., 0., 0., 0., 1., 1.];
        assert_eq!(paired(&xs), paired(&xs));
        let ci = paired(&xs).unwrap();
        assert!(ci.low < 0. && ci.high > 0.);
    }
}
