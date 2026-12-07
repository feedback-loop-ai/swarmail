//! The run's output and scratch, prepared in one order (issues #437, #441):
//! the existing-output refusal, then the size refusal of a whole-run
//! collection, then a chunk's host preparation and the exclusive scratch
//! directory. The driver's `prepare_for` calls this one function, and the
//! test crate includes this file by path and drives the same function, so
//! the order a gate proves is the order the driver runs.

use crate::protocol::{Protocol, TargetKind};
use crate::{records, resources, runner, targets};
use std::collections::BTreeMap;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The single value of `--name`, refused by name when absent.
pub fn one<'a>(f: &'a BTreeMap<String, Vec<String>>, name: &str) -> Result<&'a str, String> {
    f.get(name)
        .and_then(|v| v.first())
        .map(String::as_str)
        .ok_or_else(|| format!("--{name} is required"))
}

/// What [`output_and_scratch`] made and decided.
pub struct Prepared {
    /// `--output`, which does not exist.
    pub output: PathBuf,
    /// `--scratch`, created here as a new mode-0700 directory.
    pub scratch: PathBuf,
    /// A whole-run collection's plan, already held to the artifact bound;
    /// `None` for a chunk and for a smoke run.
    pub whole: Option<Vec<records::Planned>>,
    /// A chunk's prepared host scope, adopted by every spec.
    pub scope: Option<Arc<resources::Scope>>,
}

/// Look up and refuse an existing `--output`, look up `--scratch`, refuse a
/// whole-run collection (no chunk) whose conforming size cannot fit the
/// artifact bound, prepare a chunk's host through `prepare_host` (the
/// driver passes [`resources::prepare_host`]), and only then create the
/// scratch directory. Every refusal leaves both paths as they were: a
/// refused run makes neither, and nothing has launched.
pub fn output_and_scratch(
    f: &BTreeMap<String, Vec<String>>,
    p: &Protocol,
    mode: &str,
    chunk: Option<&runner::Chunk>,
    specs: &mut BTreeMap<TargetKind, targets::LaunchSpec>,
    prepare_host: impl FnOnce(&Path) -> Result<resources::Scope, String>,
) -> Result<Prepared, String> {
    let output = PathBuf::from(one(f, "output")?);
    if output.exists() {
        return Err("--output already exists; runs are never overwritten or resumed".into());
    }
    let scratch = PathBuf::from(one(f, "scratch")?);
    // A whole-run collection (no chunk) whose conforming size cannot fit the
    // artifact bound could never be sealed: refused here, before scratch is
    // created and before any launch (issue #437). A chunk never reaches it.
    let whole = match (chunk, mode) {
        (None, "collect") => {
            let planned = runner::plan(p);
            records::conforming_plan_fits(&planned, records::MAX_ARTIFACT_BYTES)?;
            Some(planned)
        }
        _ => None,
    };
    // Protocol 4: delegation, the scratch's backing and the CPU layout are
    // checked, the driver pinned to the client CPUs and the scope adopted,
    // all before the runtime exists and before anything is created. There is
    // no unenforced fallback, in collect or in smoke.
    let scope = match chunk {
        Some(_) => {
            let parent = scratch
                .parent()
                .filter(|d| !d.as_os_str().is_empty())
                .unwrap_or(Path::new("."));
            Some(Arc::new(prepare_host(parent)?))
        }
        None => None,
    };
    if let Some(scope) = &scope {
        for spec in specs.values_mut() {
            spec.extra.scope = Some(scope.clone());
        }
    }
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&scratch)
        .map_err(|e| format!("--scratch must be a new directory: {e}"))?;
    Ok(Prepared {
        output,
        scratch,
        whole,
        scope,
    })
}
