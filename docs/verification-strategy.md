# Verification and baseline strategy (F04)

Status: proposed strategy for review. This document defines how RustKore will measure correctness and performance. It contains **no measurements**, no numeric performance targets and no approved thresholds. Those require the decisions referenced below (D23, D29, D61) and a reviewed qualification run.

Scope baseline: RK-MVP-2026-12-15-r1.2 (`docs/architecture.md`, "Operations and automation" and "Engineering and evidence" sections). Feature references use IDs from `docs/feature-roadmap.json`.

## Upstream reference

- Repository: https://github.com/OpenKore/openkore, branch `master` (moving reference, not a pin).
- Revision recorded in the catalog: `a440c7fc842767f7e413b258f63acbd34425b000`, reviewed 2026-11-26 (`docs/feature-roadmap.json`, `source.reviewedMasterRevision`).
- Observation for this document: this strategy was written on 2027-01-02 from the repository's own documents. **The upstream master was not re-inspected for this task**, so no upstream source path or symbol is claimed here. Any future workload that mirrors upstream behaviour must record the SHA it actually inspected on the day it inspects it.

## Principles

1. Fix the qualification conditions before measuring: workload, hardware, OS, compiler and profile, scenario, tolerances, time limits and independent evidence (`docs/architecture.md`, "Engineering and evidence").
2. Correctness gates come before performance. A fast run that changes the final state, drops a critical fact or sends a command from a stale plan is a FAIL, not a result.
3. Compare only equivalent workloads. A number is meaningful only alongside the workload that produced it.
4. Performance claims require reproducible evidence (RK-RNF-09). Language choice alone is not evidence of speed.
5. No fabricated data. Fixtures come from synthetic generation or from authorized, sanitized captures with recorded provenance. Missing data is reported as NOT_RUN or BLOCKED, never estimated.

## Verdict vocabulary

Every run is reported with exactly one verdict:

| Verdict | Meaning |
| --- | --- |
| PASS | All correctness assertions held and every metric was collected under the fixed conditions. Performance tolerances apply only once approved. |
| FAIL | A correctness assertion failed, or a metric broke an approved tolerance. |
| BLOCKED | A prerequisite is missing (decision, authorization, fixture, environment). |
| INVALID | The run did not satisfy its own conditions, for example a changed profile, a dirty tree, an unrecorded toolchain or a workload mismatch. |
| NOT_RUN | Planned but not executed. |

## Workloads

Each workload is deterministic where the algorithm allows it, uses a controlled clock and records its seed. Workloads are listed by the catalog area they exercise.

| ID | Workload | Exercises | Source of input | Correctness assertions |
| --- | --- | --- | --- | --- |
| W1 | Navigation: fixed set of reachable and unreachable destinations on a fixed map geometry | Local navigation, arrival confirmation (RK-RF-15, AC-03) | Synthetic map geometry; authorized map data only after provenance review (D37) | Confirmed arrival or bounded explicit failure; no command from a cancelled or stale plan (AC-04) |
| W2 | Event processing: frame streams with fragmented, coalesced and malformed input | Codec boundaries and ordered state updates (RK-RF-04, AC-02) | Byte-stream fixtures generated from a known frame table | Exact ordered packet boundaries; unknown length or truncation rejected without consuming later valid bytes |
| W3 | AI loop: a fixed sequence of observed facts fed to policies and tasks | Decision evaluation, arbitration, interruption (RK-RF-06, RK-RF-07, AC-09) | Synthetic scenarios with a fake clock | Same decision sequence for the same input; conflicts carry a traceable reason |
| W4 | Two isolated sessions, one with injected load or failure | Isolation and fairness (RK-RNF-01, AC-10) | Two synthetic sessions against local fixtures | No cross-session state change; failure boundary documented |
| W5 | Telemetry saturation: slow diagnostic consumer and a saturated critical queue | Non-blocking diagnostics, bounded queues (RK-RF-10, RK-RNF-03, AC-11) | Synthetic event generator | Decisions continue; critical facts never dropped silently; any degradation is explicit and recovers |
| W6 | Reconnect and uncertain outcome | Stale-generation rejection, no blind replay (RK-RF-03, RK-RF-08, AC-13) | Fault-injected fake transport | One terminal event per disconnect cause; no duplicate recovery action |

W1–W3 are the first candidates for the baseline, because they need no live server. W4–W6 need the session runtime and are defined now so the runtime is built to be measurable.

Authorized-server workloads (login, character selection, map entry, combat against live actors) are out of scope for F04. They belong to the qualification tasks and require authorization (`AGENTS.md`).

## Metrics

Collected for each workload unless marked otherwise:

- **Correctness**: assertion pass count, failure list, and the exact fixture identifiers used.
- **Useful work**: items processed per second (events, frames, decisions), not only wall time.
- **Latency**: p50, p95 and p99 of the chosen interval (event-to-decision, event-to-send, navigation step), with the sample count. Maximum is reported separately.
- **CPU**: process CPU time per run, and per useful-work unit.
- **Memory**: peak resident set size, and bytes allocated by bounded queues at their capacity.
- **Queues**: configured capacity, peak depth, and count of degradations or rejected items. Critical-fact drops must be zero or the run is FAIL.
- **Variance**: at least the minimum repeat count defined in the run record below, with min, median and max. A single run is not a baseline.

Where a metric requires a tool not yet chosen (for example a benchmark harness or a profiler), the tool is a dependency under D30 and is not selected by this document.

## Run record (required for every run)

Each run records, before the first measurement:

- Commit SHA of the code under test, and a statement that the working tree was clean.
- Workload ID, fixture identifiers and their provenance (origin, generator or sanitized capture, hash, licence status under D21/D37).
- Hardware (CPU model, core count, memory), OS and version, rustc version, Cargo profile, and feature flags.
- Seed, clock source, and repeat count.
- Tolerances and time limits in force (or "none approved").
- Verdict from the vocabulary above, and the reason for any non-PASS verdict.
- Raw output path. Summaries must cite it.

Logs are not evidence of effects on their own. Privileged server commands are not a substitute for the operation under test (`docs/architecture.md`).

## Fixture provenance

- Synthetic fixtures are generated by a committed generator or written by hand. The generator or file is the source. No fixture is copied from a third-party capture without authorization.
- Authorized captures are sanitized. Credentials, account identifiers, personal data and session tokens are removed before storage. Redaction is checked by a test, not by inspection alone.
- Each fixture has a header naming its origin, creation date, the command or commit that produced it, and its hash.
- Game data (tables, fields, control files) is stored with its provenance and redistribution status. Fixtures whose redistribution right is uncertain stay outside the repository and are referenced by identifier only.

## Tests that gate every change

These run in every pull request, as already required by `AGENTS.md`:

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`

Workloads W1–W6 are correctness tests first. They join the test suite as deterministic tests with small fixed inputs. Their full-size versions run as a separate, non-gating job until tolerances are approved.

## Decisions required before any numeric result is accepted

| Decision | What it blocks |
| --- | --- |
| D23 | Acceptance criteria for correctness and release gates |
| D29 | Performance budgets; without it, no run can be PASS on performance |
| D61 | Performance and acceptance evidence for releases |
| D30 | Choice of benchmark, profiling or test-support dependencies |
| D37 | Use of any game data or map geometry beyond synthetic fixtures |
| D21 | Licensing of any imported or adapted upstream material |

Until these are approved, the workloads above can be built and run, and their results reported with the verdict vocabulary, but no performance tolerance is enforced.

## Limitations

- This strategy has not been exercised. No workload has run, so no baseline exists.
- Platform coverage depends on F06 (workspace and CI on Linux, Windows and macOS) and on the decisions above.
- The workloads assume the session runtime exposes a fake clock and injectable transport. If the architecture contract (F05) does not provide these, W3–W6 need an interface change, which requires technical review.
- Live-server behaviour is not measured here.

## Next steps

1. Review this strategy with the F05 contract owners, so that the clock, queue and transport interfaces it assumes are in the ADR.
2. Build the deterministic versions of W1–W3 once F06 provides the workspace.
3. Record the first baseline with a run record, and mark it PASS, FAIL, INVALID or BLOCKED according to the table above.
