# Local build speed and tiered verification

Many sessions work in parallel, each in its own git worktree with its own
`target/`, so every new worktree builds the workspace from scratch. This
page records what was measured on 2026-11-30, the settings chosen from it
and how much to verify at each stage. AGENTS.md points here.

## Settings

For local builds (Windows):

| Setting | Value | Why |
|---|---|---|
| `CARGO_INCREMENTAL` | unset (Cargo's default: on for dev/test) if the worktrees' volume has room for about 8 GB per worktree, else `0` | a one-file server rebuild drops from 80 s to 29 s |
| `CARGO_BUILD_JOBS` | unset (one job per logical CPU, 16 here) under the same condition, else `2` | a clean build drops from 336 s to 125 s |
| `CARGO_PROFILE_DEV_DEBUG`, `CARGO_PROFILE_TEST_DEBUG` | `0` | no measurement needed them; they kept the target small |
| `CARGO_PROFILE_DEV_OPT_LEVEL` | `1` (what CI already uses) | tests run 2.3 times faster and the live world's ticks stay on time |
| `CARGO_TARGET_DIR` | unset (one `target/` per worktree) | a shared target dir makes parallel sessions wait on its lock |
| sccache | optional, see below | shares third-party crates between worktrees |

Third-party crates are already built at opt-level 2 in dev and test
(`[profile.dev.package."*"]` in Cargo.toml), and rust-lld links on Windows
(.cargo/config.toml). Debug assertions and overflow checks stay on in dev
and test at every opt-level. The port relies on wrapping being explicit, so
never turn them off for speed.

Nothing in the repository forces these values. CI sets its own values
(`.github/workflows/compatibility.yml`: no incremental, no debug info,
opt-level 1) and was not changed.

### Why the old guard existed

AGENTS.md used to require `CARGO_INCREMENTAL=0` and `CARGO_BUILD_JOBS=2`
with debug info off, after full debug symbols filled the system volume.
Debug info stays off. Incremental builds cost disk instead: a worktree's
target grew from 1.8 GB to 6.8–7.6 GB in these measurements. On the
measuring machine that came to about 250 GB for its 33 worktrees, which fit
in the roughly 820 GB free on its worktree volume. Check your own volume:
where the worktrees sit on a system volume or one without room for about
8 GB per worktree, keep `CARGO_INCREMENTAL=0` and `CARGO_BUILD_JOBS=2`,
the guard against filling it. Run `cargo clean` in a worktree whose work
is merged, or remove the worktree. If memory runs short with many sessions
building at once, set `CARGO_BUILD_JOBS=8`.

## sccache (optional)

With incremental builds on, sccache caches only the crates Cargo builds
without incremental, which are the third-party crates. Those are exactly
the crates a new worktree would otherwise rebuild. Workspace crates would
not hit the cache across worktrees anyway, because their paths
(`CARGO_MANIFEST_DIR`) differ per worktree. So incremental plus sccache
combines the fast local rebuild with the shared dependency cache. In a
clean build the third-party crates finish by about 40 s of 201 s and take
356 CPU-seconds, so sccache saves up to about 40 s per new worktree and
most of that CPU when several sessions start at once. The rest of a clean
build is rs09-server itself (48 s) and its merged `all` test binary (115 s).

To set it up (PowerShell, once per machine):

```powershell
winget install Mozilla.sccache
```

```powershell
setx SCCACHE_DIR "<build dir>\sccache"
```

```powershell
setx SCCACHE_CACHE_SIZE 20G
```

Then turn the wrapper on for every rustscape worktree, and only for those,
with a machine-local Cargo config in a folder above them. Cargo reads
`.cargo/config.toml` from every parent of the current directory, so put it
in `<worktrees parent>`, an untracked folder that holds all the worktrees
(for worktrees made by Claude Code, the checkout's `.claude` folder):

```powershell
New-Item -ItemType Directory -Force "<worktrees parent>\.cargo"; Set-Content "<worktrees parent>\.cargo\config.toml" "[build]`nrustc-wrapper = `"sccache`""
```

`<build dir>` is any folder outside the worktrees on a volume with room
for the cache.

Restart the Claude app (or run `sccache --stop-server`) so the server sees
the new variables. `sccache --show-stats` shows hits. Create the file only
after installing: Cargo fails when the wrapper is missing. Nothing in the
repository names sccache, so CI and machines without it build as before.

## Measurements

Machine: 16 logical CPUs, 31 GB RAM, rustc 1.97.0, Windows 11. Other
sessions were building at the same time (10–46% CPU load at step start),
so treat single numbers as ±15%. Each configuration had its own target
directory. All runs used debug info off and third-party opt-level 2.

| Step | A: before (`INCREMENTAL=0`, 2 jobs, opt 0) | B: 16 jobs | C: B + incremental | D: C + opt 1 (chosen) |
|---|---|---|---|---|
| Clean build, `cargo test -p rs09-server --no-run` | 336 s | 125 s | 133 s | 222 s (201 s rerun) |
| Rebuild after one server file edit (`--test all --test live_world --no-run`) | 104 s | 80 s | 29 s | 44 s |
| Rest of the workspace, `cargo test --workspace --no-run` | | | 102 s | 206 s |
| Workspace tests without live_world, `cargo nextest run --workspace` | | | 222 s (1,232 test-seconds) | 70 s (538 test-seconds) |
| One scenario, `RS09_LIVE_SCENARIOS=gather` | 733 s | | 739 s | 755 s |
| Short scenario, `RS09_LIVE_SCENARIOS=run` | | | 39 s | 33 s |
| Full live_world | 1,684 s, failed (timeout) | | | 2,023 s, passed |
| Target dir after these steps | 1.8 GB | 1.8 GB | 6.8 GB | 7.6 GB |

Notes:

- **live_world is bound by the game clock, not by compiling.** The gather
  run is 1,257 ticks of 600 ms (mean tick work 14.7 ms at opt 1, 1.5 s
  boot), so no compiler setting shortens it. Run only the scenarios you
  are working on (`RS09_LIVE_SCENARIOS`) and the full test once before
  handing a PR over.
- **opt-level 1 keeps the live world's ticks on time.** On the short scenario,
  opt 0 booted in 6.4 s with 50 ms mean and 1,237 ms worst tick work (the
  clock slipped to 613 ms a tick); opt 1 booted in 1.3 s with 13 ms mean and
  312 ms worst. The one full run before the change failed on a scenario
  timeout ("timed out waiting for the walk to Zeke") while the termination
  test ran beside it; the run with the chosen settings passed.
- **opt-level 1 costs build time and pays it back in tests.** Rebuilds take
  15 s longer and a clean workspace build about 190 s longer. The heavy replay
  suites run 3–8 times faster (activities 209 s to 63 s, dynamic_regions
  96 s to 36 s, zones 70 s to 21 s, the client's texture and animation
  oracles 37 s to 5 s). Running one heavy suite once wins the
  difference back, and local timing then matches CI.
- The only workspace test failure in C and D was
  `suite::startup::native_startup_against_the_boot_record`, which ran
  against a borrowed `runs/startup-loaders-oracle/template` whose
  `worldprops/default.conf` differs from the pinned one. It passes with the
  pinned template. Most worktrees hold that differing copy.
- CI is unchanged: this change edits only AGENTS.md and this page. PR CI
  took 8–11 minutes before.

## Tiered verification

1. **While developing**: build and run only what the change touches. That
   is the touched crate's relevant suites (`cargo test -p rs09-server
   --test all suite::<suite>::`) and, for live-world work, only the
   scenarios being worked on (`RS09_LIVE_SCENARIOS=a,b cargo test -p
   rs09-server --test live_world live_world_logs_in_walks`).
2. **Before handing a PR over**: run `cargo fmt --check`, `cargo clippy
   --workspace --all-targets -- -D warnings`, the suites and oracles that
   AGENTS.md names for every touched area, the oracles whose inputs changed,
   and the full `cargo test -p rs09-server --test live_world` once if
   live-world code (or a library it installs) changed. For the oracles,
   `python tools/run_oracles.py --markers <build dir>\oracle-markers`
   runs every oracle once and then skips those whose declared inputs and
   environment are unchanged. Its markers are content hashes, so one
   folder can serve every worktree. Use `--no-skip` to force a full run.
   Setting `RS09_ARTIFACT_CACHE` to a folder (and running `python
   tools/oracle_trace/locked_downloads.py --prefetch` once) makes every
   oracle read the jars oracle/*/*.lock.json pin from that one store, with
   retries on HTTP 429, instead of each downloading its own copy; CI does
   this. Pinned downloads go through the generators' own `urlopen` (their
   sources are hashed into the fixtures' provenance), so the store is
   installed by `tools/oracle_trace/sitecustomize.py`, never by editing a
   generator.
3. **Client-only, docs-only and test-only changes** skip the server oracles
   and the full live_world unless they touch them.
4. **A verified milestone** still needs the full rule in AGENTS.md: fmt,
   clippy, `cargo test --workspace` and `cargo xtask oracle --check`.

CI runs the whole workspace and every oracle on each PR either way.
