# Placement under the eval wrapper: the live proof of 2026-12-06 (#426)

Decision 0145 admits a nested (via-brokkr) pair only after three proofs are
recorded for its family. Two were recorded on 2026-12-04 and 2026-12-05
(`../driver-proof-2026-12-04/`, `../driver-proof-2026-12-05/`). This is the
third, the same for all three families: a live session launched through the
eval wrapper whose session file lies inside that trial's private HOME.

It is the record of one run, observed from outside. It is not reproducible
bytes, and it admits nothing: `transcript::nested::NESTED_LIVE_PROVED` was
empty for the whole run and is not changed here.

## The run

The operator approved one paid baseline product for this proof on
2026-12-06. A paid wrapper launch runs only under the baseline coordinator's
grant, and this is the smallest product there is.

| Fact | Value |
|---|---|
| Command | `swarmail-evals baseline --tier deliverability --via-brokkr {home}/.local/share/brokkr-0.17.0/brokkr`, with the version-2 selection and `--authorized-product` |
| Product | `baseline-v1-2d5d7727e5afa52d87dd540373153a6dfd408db4eba0c82526f91024ca49bdbc` |
| Harness | `swarmail-evals` 0.1.0, release build of `321f0445a2e3dcc3db62bedb3250be44da599396`, not dirty, executable sha256 `e44b205345a3fdabe1982215d5490946ab63ba6bffaa3aed7b9f746173e036c4` |
| Driver | brokkr 0.17.0, executable sha256 `e54ca62ade259152eeed91e0776ed1e65427fe6a21a977733b0724f62e18a8d6` (the pin) |
| Plan | 1 task (`newsletter-findings`) × 6 declarations × 5 repetitions = 30 paid slots, 2 controls, concurrency 1 |
| When | 2026-12-06, 22:20 to 22:42 (+02:00), one round, no resume |
| Controls | oracle `pass`, null `fail`, as the controls must |
| Paid rows | 30 of 30 scored, all `pass` |
| Transcript leaves | 30, route `via_brokkr`, every component `source_unsupported` (the table was empty) |
| Usage companions | 30, source `via_brokkr_driver`, disposition `completed` |

The six declarations, five trials each:

| Family and CLI | Models | Profile | Contract identity (`cli.sha256`) |
|---|---|---|---|
| Claude Code 2.1.329 | `claude-opus-5-5`, `claude-sonnet-5-5` | `claude_2_1_329_via_brokkr` | `64aa24cca1b587448cdd5432d5a534a3b4ace6b4b140e1025df68b14e7c0b14f` |
| codex-cli 0.172.0 | `gpt-6.1-sol`, `gpt-6-luna` | `codex_0_172_0_via_brokkr` | `f9b1f861565539ceaf75e341460f1a77f49ce37cdd8cf3bbe980c2025e2790c7` |
| dsh 0.2.2-rc.1 | `dashscope/glm-5.3`, `spark-glm/GLM-5.3-Flash-EXL3` | `dsh_0_2_2_rc_1_via_brokkr` | `0e138b53761aa110470ccae7e4b8a64d8df49cc29bcff5b55ef619af5eabdc9b` |

## How it was observed

With the admission table empty the run keeps no record of the session file:
the wrapper is given no transcript switch, no locator is handed over,
nothing is read, and the runner removes the trial's private directory when
the trial ends. So the dispatcher ran an observer beside the run, as the
same user. Once a second it listed the regular files under each live trial's
`home/.claude/projects`, `home/.codex/sessions` and `home/.dsh/sessions`:
path, size and modification time, by `find -printf`. It opened no file and
read no process environment. Credential files lie outside those three
subtrees and were never listed. At each first sighting it also noted every
live `brokkr driver <family>` process and the directory its `cwd` link
names.

```bash
#!/bin/bash
# watch-placement.sh LOG STOPFILE: while the paid baseline runs, record where session files appear
# under a live trial's private HOME. Stats only (find -printf): no file is opened, no environment is read,
# and only the three session subtrees are listed, so credential files never appear.
log=$1; stop=$2
declare -A size mtime
while [ ! -e "$stop" ]; do
  now=$(date -Is)
  declare -A cur=()
  while IFS=$'\t' read -r mt sz path; do
    [ -n "$path" ] || continue
    cur[$path]=1
    if [ -z "${size[$path]:-}" ]; then
      printf '%s\tfirst\t%s\t%s\t%s\n' "$now" "$sz" "$mt" "$path" >> "$log"
      # the nested driver live at that moment: pid, parent, family, and its work directory (a link, not its environment)
      ps -eo pid,ppid,args | awk '$3 ~ /brokkr$/ && $4=="driver" {print $1, $2, $3, $4, $5}' | while read -r pid ppid exe sub fam; do
        printf '%s\tdriver\tpid=%s ppid=%s %s %s %s cwd=%s\n' "$now" "$pid" "$ppid" "$exe" "$sub" "$fam" "$(readlink /proc/$pid/cwd 2>/dev/null)" >> "$log"
      done
    fi
    size[$path]=$sz; mtime[$path]=$mt
  done < <(find /tmp/swarmail-eval-* -type f \( -path '*/home/.claude/projects/*' -o -path '*/home/.codex/sessions/*' -o -path '*/home/.dsh/sessions/*' \) -printf '%T@\t%s\t%p\n' 2>/dev/null)
  for path in "${!size[@]}"; do
    if [ -z "${cur[$path]:-}" ]; then
      printf '%s\tlast\t%s\t%s\t%s\n' "$now" "${size[$path]}" "${mtime[$path]}" "$path" >> "$log"
      unset "size[$path]" "mtime[$path]"
    fi
  done
  unset cur
  sleep 1
done
printf '%s\tstopped\n' "$(date -Is)" >> "$log"
```

[`placement-observations.tsv`](placement-observations.tsv) is its log, with
the host's home directory written as `{home}`. Tab-separated: the time of
the observation, then one of

- `first`, size, modification time, path: a file seen for the first time;
- `driver`, the process (pid, parent, executable, `driver`, family) and its
  work directory, noted at that first sighting;
- `last`, size, modification time, path: the file's last listing before its
  trial directory was removed;
- `stopped`: the observer ended (once after a launch that was refused before
  any spend, see below, and once at the end of the run).

## What was observed

Every one of the 30 trials wrote its session file inside its own private
HOME (`/tmp/swarmail-eval-<random>/agent-0/home`), at the layout the nested
reader expects (`evals/src/transcript/nested.rs`, `file`):

| Family | Trials | Session files | Layout under the trial's `home` |
|---|---|---|---|
| Claude Code 2.1.329 | 10 | 10 | `.claude/projects/<cwd slug>/<session UUID>.jsonl` |
| codex-cli 0.172.0 | 10 | 10 | `.codex/sessions/2026/12/06/rollout-2026-12-06T<hh-mm-ss>-<thread UUID>.jsonl` |
| dsh 0.2.2-rc.1 | 10 | 10 | `.dsh/sessions/brokkr/seat-<token>/<cwd slug>/session-<id>/session.v4.jsonl` |

- **One session file per trial.** No trial showed a second cwd slug, a second
  rollout or a second session directory.
- **The driver was the pinned one, in that trial.** At all 40 first sightings
  a `brokkr driver` of the same family was live, its executable the 0.17.0
  release path, its work directory that trial's `agent-0/work`.
- **dsh writes a lock beside its session file.** Each dsh session directory
  also held `session.lock` (10 files, the other 10 of the 40 sightings). The
  reader opens the fixed leaf `session.v4.jsonl` inside the one
  `session-<id>` directory and does not require that directory to hold a
  single entry, so the lock does not refuse the read.
- **Files grew while the session ran.** A `last` row gives the size at the
  final listing, taken at most about a second before the file was gone with
  its trial directory.

## What it shows, and what it does not

It shows where a paid session's file is written when the session is launched
through the eval wrapper and the 0.17.0 driver: inside the trial's private
HOME, under the family's root, at the reader's layout, for all three
families.

It does not capture the driver's own `transcript` checkpoint. The wrapper
holds that in memory and, unadmitted, passes it nowhere. What the release
names under the wrapper's environment is the offline proof
`the_release_driver_reports_each_familys_home_under_the_wrappers_environment`,
run against the same executable minutes before the paid run
([`offline-home-proof.txt`](offline-home-proof.txt)): it observed a
descriptor for all three families, each at the trial's private HOME plus the
family's root. The two together are the placement proof; neither read a
session file's contents, and no transcript was retained.

## One host fact found on the way

The first launch was refused before any credential was read or anything was
spent: `contract claude: driver_executable_unsafe`. The release had been
installed in a group-writable directory (mode 0775), which the wrapper's
pin check refuses. The directory's mode was corrected to 0755 and the run
started again. An install of the driver for the eval wrapper needs a
directory that neither group nor others can write.
