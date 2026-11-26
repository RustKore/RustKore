# Initial roadmap (proposed)

## Architectural direction

The target is a standalone Rust implementation, not a line-by-line Perl translation. Compatibility means observable behavior, data formats and explicit user-facing contracts. The proposed flow is:

```text
Transport -> packet codec -> typed server events -> world state
                                            |         |
                                            v         v
                                      task scheduler / AI
                                            |
                                      validated intents
                                            |
                                      command encoder -> transport

Configuration / tables / fields -> typed data
Navigation / spatial queries -> reusable pure algorithms
Console / future UI -> commands and bounded snapshots
```

Start with a headless, single-session client. Avoid a crate for every concept; choose boundaries after auditing upstream dependencies. Use an explicit session owner, not a global state bag. A separate transport may perform I/O, but game-state transitions must be ordered and testable. This direction is provisional until the first audit and architecture review.

## Phase 0: foundational work

The following are task definitions, not claims of existing code. Each item must be reviewed before dependent work starts. IDs below are stable human-readable keys; the coordinator may assign its own IDs.

| Key | Task | Depends on | Deliverable / acceptance |
| --- | --- | --- | --- |
| F01 | Upstream architecture inventory | — | Map entry points, AI/task lifecycle, networking, fields, routing, config, plugins and native XS routines; identify cross-module dependencies and source paths. Distinguish facts from proposed changes. |
| F02 | License and attribution inventory | — | Document upstream GPL v2 and third-party terms; propose compatible project license and attribution policy before adapting code. Flag data/assets with uncertain redistribution rights. |
| F03 | Compatibility inventory | — | List control/table/field formats, commands, protocol variants and plugin expectations; categorize required, later, unsupported and unknown behavior. Identify representative legal fixtures. |
| F04 | Baseline and verification strategy | — | Define repeatable workload and metrics for navigation, event processing, AI loop, CPU, memory and latency; include correctness and fixture provenance, with no fabricated measurements. |
| F05 | Architecture contract | F01, F02, F03, F04 | Reviewed ADR defining state ownership, event ordering, task lifecycle, data boundaries, public APIs, error handling, dependency strategy and milestones. Include interfaces needed for parallel work. |
| F06 | Minimal Rust workspace and CI | F05 | Buildable workspace and headless binary with version/help; formatting, Clippy and tests in CI on Linux, Windows and macOS; no placeholder gameplay claims. |

## Phase 1: first vertical slice (refine after F05)

- Implement validated field loading and coordinate/grid semantics from the compatibility inventory.
- Implement deterministic pathfinding and compare results with the upstream native engine, including corner constraints, unreachable cells, movement cost and limits.
- Implement typed session events, actor/world state and command intents; distinguish confirmed position from pending destination.
- Implement a deterministic task scheduler, cancellation, timeout handling and movement state machine using synthetic events.
- Integrate the components in a headless scenario that loads a field, computes a route, consumes simulated movement acknowledgements and reports arrival only when confirmed.

Acceptance: reproducible tests and baseline results, with malformed inputs and failure cases; no reliance on a real server for the test suite.

## Later phases (not ready for assignment)

Packet framing, versioned protocol adapters, authorized login/character/map-session integration; config and table compatibility; combat, skills, inventory, NPC interaction and inter-map routing; then broader parity, extensions and user interface. Defer detailed task decomposition until the foundational contracts and initial slice have been reviewed.

## Upstream starting points

- src/AI.pm and src/AI/CoreLogic.pm: AI sequence and main iteration.
- src/Task/Route.pm, src/Task/MapRoute.pm, src/Task/CalcMapRoute.pm: movement execution and planning.
- src/Utils/PathFinding.pm and src/auto/XSTools/: existing native pathfinding integration (verify exact implementation paths).
- src/Field.pm: field model.
- src/Network/Receive.pm and src/Network/PacketParser.pm: protocol decoding and dispatch.
- src/FileParsers.pm, control/, tables/, fields/: data compatibility.

These are starting references, not a completed architecture audit.
