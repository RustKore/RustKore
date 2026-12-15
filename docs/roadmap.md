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
| F01 | Upstream architecture inventory | S0 | Map entry points, AI/task lifecycle, networking, fields, routing, config, plugins and native XS routines; identify cross-module dependencies and source paths. Distinguish facts from proposed changes. |
| F02 | License and attribution inventory | S0 | Document upstream GPL v2 and third-party terms; propose compatible project license and attribution policy before adapting code. Flag data/assets with uncertain redistribution rights. |
| F03 | Compatibility inventory | S0 | List control/table/field formats, commands, protocol variants and plugin expectations; categorize required, later, unsupported and unknown behavior. Identify representative legal fixtures. |
| F04 | Baseline and verification strategy | S0 | Define repeatable workload and metrics for navigation, event processing, AI loop, CPU, memory and latency; include correctness and fixture provenance, with no fabricated measurements. |
| F05 | Architecture contract | F01, F02, F03, F04, I01, I02, I03 | Reviewed ADR defining state ownership, event ordering, task lifecycle, data boundaries, public APIs, error handling, dependency strategy and milestones. Include interfaces needed for parallel work. |
| F06 | Minimal Rust workspace and CI | F05 | Buildable workspace and headless binary with version/help; formatting, Clippy and tests in CI on Linux, Windows and macOS; no placeholder gameplay claims. |

### Planning dependencies

S0 is the administrative reconciliation gate. Record its authorized evidence in the coordinator without inventing a software integration. The keys below describe planning packages, not automatically claimable task IDs. Split them into reviewed slices after confirming actual existing work, contract units and ownership.

| Key | Scope | Prerequisites |
| --- | --- | --- |
| S0 | Reconcile product and platform | — |
| I01 | Isolated stack and runtime study | S0 |
| I02 | Security, credentials and resources study | S0 |
| I03 | Authorized profile and initial protocol study | S0 |
| I04 | State, identity and application contracts | S0 |
| I05 | Initial native YAML configuration contracts | S0 |
| P01 | Transport, codec and initial connection | F06, I03, I04, I05 |
| I06 | Operations, local navigation and data study | S0 |
| P02 | State, entities and local movement | P01, I06 |
| I07 | Automation and arbitration study | S0 |
| I08 | Combat contracts and Prototype acceptance | I03 |
| P03 | Automation and autonomous combat | P02, I07, I08 |
| V01 | Prototype qualification | P03 |
| I09 | Inventory, recovery and local acceptance study | I03 |
| A01 | Inventory, collection, equipment and recovery | V01, I09 |
| A02 | Configurable local cycle | A01 |
| V02 | Alpha qualification | A02 |
| I10 | Inter-map, NPC, logistics and MVP acceptance study | I03, I06 |
| B01 | Global navigation and NPC interaction | V02, I10 |
| B02 | Storage, buying, selling and resupply | B01 |
| I11 | Usability, performance and platform qualification study | B02 |
| V03 | Integrated MVP qualification | B02, I11 |

F01–F06 are described in the preceding table. Research may produce evidence for a contract without requiring its own approval. The actual task release requires the relevant reviewed closure units and integrated dependencies. D22 remains open for the Beta/MVP mapping.

### Delivery milestones

The [architecture specification](architecture.md) is the scope authority. The [functional catalog](feature-roadmap.json) tracks feature IDs and release criteria. Historical M0–M10 labels are retained for traceability and do not impose a numerical execution order.

| Stage | Evidence |
| --- | --- |
| Foundation | F01 inventory, F02 license and provenance, F03 catalog, F04 verification strategy, F05 reviewed contracts and F06 workspace and CI |
| Prototype | M1–M3 connection, world interpretation, local navigation, combat and offensive skill with autonomous repetition |
| Alpha | M4–M6 local hunting, inventory, recovery, equipment, interruption and resumption |
| MVP | Inter-map navigation, NPC dialogue, storage, buying, selling, resupply and return to hunting; integrated safety and portability qualification |
| Later | M9 programmable automation and advanced configuration, M10 external extensions and optional Desktop work |

M7 covers cross-cutting performance and failure validation. The historical M8 covers inter-map and NPC work. D22 still requires approval of the proposed Beta/MVP mapping. D34 gates public distribution. Each feature requires documented useful configuration and evidence appropriate to its scope.

## Release constraints

D21 governs licensing and D37 governs data provenance. A production slice requires its own approved contract units and integrated prerequisites. An independent investigation can produce evidence before its decision is approved. F05 consolidates reviewed contracts following investigations and must not depend on its own approval. Verify existing task integration and evidence before creating follow-up tasks.

The MVP requires a safe stop after death. Automatic respawn and return remain subject to D43. Validate two isolated sessions and the three operating systems without assuming process topology or a fixed scale target. D11 and D28 remain subject to qualification.

The task registry and operational evidence reside in the coordinator. A planned milestone or approved design does not establish implementation or integration.


## Desktop development track

The [Desktop subsystem specification](desktop.md) defines UI-00–UI-02 as separately authorized, isolated research. UI-03–UI-05 follow MVP qualification and scoped contract approval. UI-E1–UI-E4 are independent optional evolutions. These references are planning keys, not D1 task IDs or additional release milestones.

The [functional catalog](feature-roadmap.json) retains existing IDs. Desktop-only entries are optional post-MVP work. Their placement in the existing release grouping does not make them a dependency of the headless client. Map actual tasks to reviewed decision units and existing task dependencies before release. Desktop investigations must not depend on their own conclusions or block Foundation, Prototype, Alpha or MVP.
