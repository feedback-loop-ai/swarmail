//! Numbers for the publication suites (`tests/v3_publication.rs`,
//! `tests/v4_publication.rs`): one rounding rule, one median with its
//! spread, one nearest-rank quantile. Each suite combines its own
//! repetitions by its own rules; these are only the arithmetic and the
//! printing they share.
#![allow(dead_code)] // compiled per test binary; not every suite uses every helper

/// Three decimal places, to nearest with ties to even on the exact binary
/// value, applied only here, at the final formatting step.
pub fn f3(x: f64) -> String {
    format!("{x:.3}")
}

/// A whole number prints as an integer; anything else by [`f3`].
pub fn num(x: f64) -> String {
    if x.fract() == 0.0 && x.abs() < 1e15 {
        format!("{}", x as i64)
    } else {
        f3(x)
    }
}

/// Nanoseconds as microseconds, and as milliseconds.
pub fn us(ns: f64) -> f64 {
    ns / 1_000.0
}
pub fn ms(ns: f64) -> f64 {
    ns / 1_000_000.0
}
pub fn mib(bytes: f64) -> f64 {
    bytes / 1_048_576.0
}

/// A median over observations with the minimum and maximum beside it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spread {
    pub med: f64,
    pub min: f64,
    pub max: f64,
    pub n: usize,
}

/// The median of an odd count is its middle value; of an even count, the
/// mean of its two central values.
pub fn spread(mut v: Vec<f64>) -> Option<Spread> {
    if v.is_empty() {
        return None;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = v.len();
    let med = if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    };
    Some(Spread {
        med,
        min: v[0],
        max: v[n - 1],
        n,
    })
}

/// A report's own `{median, min, max, n}`.
pub fn reported(v: &serde_json::Value) -> Option<Spread> {
    Some(Spread {
        med: v["median"].as_f64()?,
        min: v["min"].as_f64()?,
        max: v["max"].as_f64()?,
        n: v["n"].as_u64()? as usize,
    })
}

pub fn scale(s: Option<Spread>, k: impl Fn(f64) -> f64) -> Option<Spread> {
    s.map(|s| Spread {
        med: k(s.med),
        min: k(s.min),
        max: k(s.max),
        n: s.n,
    })
}

/// `median [min, max]`, with `(n of N)` when fewer observations than
/// repetitions contributed.
pub fn show(s: Option<Spread>, of: usize) -> String {
    match s {
        None => "—".into(),
        Some(s) => {
            let mut t = format!("{} [{}, {}]", num(s.med), num(s.min), num(s.max));
            if s.n != of {
                t.push_str(&format!(" (n={} of {of})", s.n));
            }
            t
        }
    }
}

/// Nearest-rank quantile over a sorted sample.
pub fn nearest_rank(sorted: &[f64], q: f64) -> Option<f64> {
    if sorted.is_empty() {
        return None;
    }
    let rank = ((q / 100.0) * sorted.len() as f64).ceil().max(1.0) as usize;
    Some(sorted[rank.min(sorted.len()) - 1])
}

/// A whole number with a comma every three digits.
pub fn thousands(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}
