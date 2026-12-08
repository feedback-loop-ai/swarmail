//! Tokens per success under accepted 0136, computed here from the session
//! facts alone: per field, the checked sum over a trial's sessions, then the
//! checked sum over the group's scored trials; the token total is input plus
//! output, divided once by the passes. Each column stands on its own
//! availability, with the harness's group reasons
//! (`missing_required_count`, `sum_overflow`, `no_passes`). The harness's
//! own accounting is checked against these figures separately
//! (`evals/tests/report.rs`, `token_reference_*`).

use crate::evidence::{Fact, LIMIT, Session, Trial};

/// A group figure: a count, a dollar sum, or why there is none.
#[derive(Debug, Clone, PartialEq)]
pub enum Figure {
    Count(u64),
    Usd(f64),
    Gap(&'static str),
}

/// Tokens per success: the exact ratio, or why there is none.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PerSuccess {
    Ratio { total: u64, passes: u64 },
    Gap(&'static str),
}

/// One group's figures.
#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    pub scored: u64,
    pub passes: u64,
    pub per_success: PerSuccess,
    pub total: Figure,
    pub input: Figure,
    pub output: Figure,
    pub cache_read: Figure,
    pub cache_write: Figure,
    pub turns: Figure,
    pub cost: Figure,
}

/// A trial's count for one field: the checked sum over its sessions, or
/// `None` when a session lacks it or the sum leaves the exact range.
pub fn trial_count(sessions: &[Session], field: usize) -> Option<u64> {
    let mut sum = 0u64;
    for s in sessions {
        match s.facts[field] {
            Fact::Count(v) => sum = sum.checked_add(v).filter(|n| *n <= LIMIT)?,
            _ => return None,
        }
    }
    Some(sum)
}

/// A trial's cost: the sessions' dollars added in order, or `None`.
pub fn trial_cost(sessions: &[Session]) -> Option<f64> {
    let mut usd = 0f64;
    for s in sessions {
        match s.facts[5] {
            Fact::Usd(v) => usd += v,
            _ => return None,
        }
    }
    usd.is_finite().then_some(usd)
}

fn sum(trials: &[&Trial], field: usize) -> Result<u64, &'static str> {
    let mut total = 0u64;
    for t in trials {
        let v = trial_count(&t.sessions, field).ok_or("missing_required_count")?;
        total = total.checked_add(v).ok_or("sum_overflow")?;
    }
    if total > LIMIT {
        return Err("sum_overflow");
    }
    Ok(total)
}

fn figure(r: Result<u64, &'static str>) -> Figure {
    match r {
        Ok(v) => Figure::Count(v),
        Err(reason) => Figure::Gap(reason),
    }
}

/// The group's figures over its scored trials, in the order given.
pub fn group(trials: &[&Trial]) -> Group {
    let passes = trials.iter().filter(|t| t.pass).count() as u64;
    let input = sum(trials, 0);
    let output = sum(trials, 1);
    let total = input.and_then(|i| {
        output.and_then(|o| {
            i.checked_add(o)
                .filter(|t| *t <= LIMIT)
                .ok_or("sum_overflow")
        })
    });
    let per_success = match (total, passes) {
        (Err(reason), _) => PerSuccess::Gap(reason),
        (Ok(_), 0) => PerSuccess::Gap("no_passes"),
        (Ok(total), passes) => PerSuccess::Ratio { total, passes },
    };
    let mut cost = Ok(0f64);
    for t in trials {
        cost = cost.and_then(|usd| {
            trial_cost(&t.sessions)
                .map(|v| usd + v)
                .ok_or("missing_required_count")
        });
    }
    Group {
        scored: trials.len() as u64,
        passes,
        per_success,
        total: figure(total),
        input: figure(input),
        output: figure(output),
        cache_read: figure(sum(trials, 2)),
        cache_write: figure(sum(trials, 3)),
        turns: figure(sum(trials, 4)),
        cost: match cost {
            Ok(v) if v.is_finite() => Figure::Usd(v),
            Ok(_) => Figure::Gap("sum_overflow"),
            Err(reason) => Figure::Gap(reason),
        },
    }
}

/// The ratio to four decimal places, rounded half up on the exact quotient,
/// and whether the four places are exact.
pub fn ratio4(total: u64, passes: u64) -> (String, bool) {
    let scaled = total as u128 * 10_000;
    let p = passes as u128;
    let (q, rem) = (scaled / p, scaled % p);
    let q = if rem * 2 >= p { q + 1 } else { q };
    let whole = (q / 10_000) as u64;
    (
        format!("{}.{:04}", crate::numbers::thousands(whole), q % 10_000),
        rem == 0,
    )
}

/// A figure as the page prints it: counts with thousands separators,
/// dollars to six decimals, a gap as its reason.
pub fn show(f: &Figure) -> String {
    match f {
        Figure::Count(n) => crate::numbers::thousands(*n),
        Figure::Usd(v) => format!("{v:.6}"),
        Figure::Gap(reason) => format!("unavailable: `{reason}`"),
    }
}

pub fn show_per_success(p: &PerSuccess) -> String {
    match p {
        PerSuccess::Ratio { total, passes } => ratio4(*total, *passes).0,
        PerSuccess::Gap(reason) => format!("unavailable: `{reason}`"),
    }
}
