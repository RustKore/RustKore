# RustKore architecture and product scope

Candidate baseline RK-MVP-2026-12-15-r1.2, specification v0.8.0. Source specification SHA-256 `8e97ab8b96b647cc4c853f951c537cf8088c85f59cfd489eab5fad8fb844b7aa`. Scope and proposed contracts are distinct from implementation and technical approval.

## Product and boundaries

RustKore is an independent Rust client for automation in authorized Ragnarok Online environments. The specific open-source license remains subject to D21. The goal is progressive functional capability comparable to or better than OpenKore, using an independent architecture. Common automation users are primary, advanced users secondary. Prepare, automate and supervise are the agreed workflows. Correctness, safety, integrity and reliability are gates. Measure performance, resource usage, simplicity, maintainability, testability and portability among suitable options. Private reference material requires authorization and provenance review. No performance superiority is established.

The coordinator, MCP, D1 and Discord are external to the client runtime. An authorized external lab may provide independent evidence. The MVP is headless/CLI on Windows, Linux and macOS. D11 and D28 qualify the initial server profile and platform matrix. Two isolated sessions must be validated without fixing a process topology or scale target.

## Milestones

Prototype requires login, character selection, map entry, world interpretation, local navigation, target selection and approach, normal combat, an offensive skill, observed effects and autonomous repetition. Login and movement are intermediate deliveries. Alpha demonstrates a local hunt, collection, inventory, recovery, equipment, configuration, interruption and resumption. MVP adds inter-map navigation, NPC dialogue, storage, buying, selling, resupply and return to hunting. Manual, automatic, pause and stop modes, diagnostics and safety are required. Death requires a safe stop. Automatic respawn and return remain D43. One qualified path per need suffices.

Direct legacy compatibility, a converter, programmable macros, external plugins, GUI, proxy, hot reload, party/guild/trade, complex quests, broad protocol support and high fixed scale are outside MVP. Evasion of protections and memory reading are excluded from the MVP. Existing OpenKore control/, tables/ and fields/ formats remain compatibility research targets; native gameplay configuration is YAML. Do not silently reinterpret legacy options. A future converter produces native YAML with a preview and loss diagnostics, without executing legacy code or silently overwriting preferences. Native optional macros are separate from plugins. YAML policies and internal task composition belong to MVP. No speculative interpreter, ABI, DSL or public extension API is required. Progression and death details require decisions before their corresponding features.

## Logical architecture

C1 comprises operator, client, authorized server and optional external lab. C2 describes a candidate headless application. Physical process, thread and crate choices remain D08/D09/D17. C3 responsibilities include Application API, Supervisor, Session Runtime, Transport, Protocol/Profile/Codec, Domain/State, Policies/Objectives, Tasks/Arbitration, Gameplay/Operations, Navigation, Configuration, Resources and Diagnostics. Map these responsibilities to existing C4 elements. Future native macros and external plugins are separate. Prefer simple modules and direct calls until evidence warrants separation. Domain code has no dependency on I/O, binary parsing, CLI or scripting. Presentation and automation use the same semantic operations. Static compatible resources may be shared read-only. Dynamic session state is private. Configuration and resource revisions are validated before publication.

The following diagram describes logical responsibilities. Arrows show information flow and do not prescribe process or crate boundaries.

```mermaid
flowchart LR
  Operator --> CLI
  CLI --> API[Application API]
  API --> Runtime[Session Runtime]
  Runtime --> State[Domain State]
  State --> Policy[Policies and Objectives]
  Policy --> Tasks[Tasks and Arbitration]
  Tasks --> Operations[Gameplay Operations]
  Operations --> Codec[Protocol Codec]
  Codec --> Transport
  Transport <--> Server[Authorized Server]
  Transport --> Codec
  Codec --> State
  Configuration --> Policy
  Resources --> Operations
  Runtime --> Diagnostics
```

The conceptual flow is CLI/Application API to Session Runtime, Domain State, Policies/Tasks/Arbitration, Gameplay Operations, Protocol Codec and Transport to the authorized server. Incoming transport feeds the codec and domain state. Prepared configuration feeds policies and immutable resources feed operations. Diagnostics observe runtime. This flow does not prescribe imports or processes. Telemetry has no operational authority.

## Runtime and protocol

A logical session has one mutable state owner. Character, session generation, connection and map entry are distinct identities. Returning to the same map invalidates old references. Lifecycle, control mode and operation readiness are distinct. Unknown, inferred and stale facts remain distinct from confirmed facts. Protect local identity against ID reuse. Revalidate actual dependencies of delayed work. Isolate credentials and mutable state without promising native fault containment in a shared process.

Bound memory, queues, work and retries. Never silently drop critical facts. Degrade and reconcile on overload. Concurrency, timers and topology require experiments. No Tokio, Arc, fixed 100 ms loop or physical process topology is mandatory. Blocking I/O must not stall decisions. Heavy work is bounded and cancellable. Reconnect invalidates stale data and distinguishes transient from permanent failures. Stop prevents new gameplay actions and accounts for already committed sends.

TCP framing is incremental by phase and direction. The buffer belongs to the connection. A login connection transfer does not by itself create a new logical session. Returning to the same map invalidates old map-entry references. Validate lengths before allocation and preserve ordering across fragmented and coalesced frames and phase changes. Unknown messages may only be skipped with a trustworthy length and safe policy. Invalidate affected facts when required. Without a known length, fail or degrade explicitly without searching arbitrarily for an opcode. Decode typed semantic events and encode validated operations. D11/D46/D59 require a profile matrix covering phases, sources, fields, limits, failures and fixtures. Partial writes and disconnects do not prove rejection.

## Operations and automation

Policy identifies a desire, admission validates authority and conflicts, tasks retain objectives and progress, executors perform operations, and evidence determines outcomes. These need not be separate engines. D02/D03/D04/D60 remain open. Compare typed tasks and state machines with plausible alternatives using interruption, fairness, cancellation, limits and cost. Preserve objectives only while valid. Terminal cleanup occurs at most once. Late responses cannot finish a successor or revive cancelled work.

Each operation defines inputs, preconditions, authority, evidence, correlation, deadlines, cancellation, retries, reconciliation and unknown outcomes. Separate intent, local acceptance, send commitment, write, observation and completion. Local IDs do not imply wire correlation. Restrict ambiguous concurrent operations where necessary. A committed send cannot be assumed reversible. Never blindly repeat an uncertain non-idempotent transaction. D05/D57 define domain-specific evidence and boundaries.

Movement distinguishes planned path, observed position and arrival. Attack disappearance alone does not prove death. Skills distinguish cast, effect, consumption and cooldown. Collection requires inventory evidence. Equipment and item changes account for instance and slot where needed. NPC and commerce operations track dialogue identity, stage and item or currency postconditions. Map transitions invalidate previous local references.

## Gameplay and configuration

Separate static geometry from dynamic navigation state and planning from execution. Reuse compatible geometry without sharing mutable obstacles. Navigation requests carry destination, context, constraints, validity, progress and outcome. Global navigation uses only necessary transitions with valid destination knowledge. Handle inaccessible, blocked, obsolete and forced movement. Combat reuses navigation, revalidates targets and resources, and observes outcomes. Offensive and recovery skills share execution with distinct policies. Recovery composes qualified item, skill or rest operations and handles death and missing resources. Logistics composes navigation, dialogue, inventory and commerce with explicit item needs. D06/D07/D27 and D38/D41–D44/D51/D52 gate the corresponding contracts. Logistics accounts for item reservations and needs. Party, guild and cooperation are later work under D45.

Native YAML is approved under D14. Configuration is modular, useful by default and customizable. Schema, parser, vocabulary, defaults, precedence and composition remain under D49–D54/D62. Prepare typed values on load. Duplicate-key rejection is a candidate guarantee. Use explicit versions, deterministic composition and diagnosable conflicts without requiring complex inheritance. Unknown game facts are distinct from false or zero. The proposed division into server, account, combat, monsters, skills, items, recovery, navigation, storage, commerce and safety files remains subject to schema review. Validate syntax, structure and semantics. Distinguish invalid files from temporarily unknown game facts. Diagnose file, field and reason. Preserve user preferences and avoid silent overrides. Offer examples only for delivered capabilities. D56 requires user tests for a complete routine, recovery, conflicts and diagnostics. Reload and visual editing are later work.

The proposed [Desktop subsystem](desktop.md) is post-MVP. It shares the semantic Application API with CLI and automation. Its read-only projections cannot become authoritative session state. Capture the intended target and relevant preconditions at interaction time, then revalidate them in the Core. A selection change cannot redirect an earlier command. Visual consumers may lose replaceable telemetry with an explicit gap and resynchronization, while essential results remain recoverable under the approved retention policy. Rendering and diagnostic cadence must not drive gameplay progress. Desktop layout preferences stay separate from gameplay YAML.

CLI and automation share semantic operations. Manual, auto, pause and stop are separate from connection state. Pause does not imply logout or reversal. Stop prevents new actions and exposes outcomes. D17/D18/D47/D50 govern interfaces and mode behavior.

## Engineering and evidence

Engineering changes to shared contracts, security, significant dependencies or scope require the appropriate review. Reversible local implementation choices remain with the implementer. Qualification fixes environment, profile, configuration, preconditions, stimulus, independent evidence, tolerances, deadline and failure criteria in advance. Logs alone cannot prove effects, and privileged server commands cannot substitute for the operation under test. D21 governs license and attribution. D37 requires provenance and versioning for data and assets. Separate gameplay data from visuals. D25/D36 govern persistence, secrets and least authority. D26 requires bounded correlated diagnostics without secrets or operational feedback through logs. D28 governs platform qualification. D30 governs cohesive modules, minimal dependencies and explicit exceptions to restrictions on unsafe code and global mutable state. Relevant shared contracts and dependencies require review.

Use deterministic fixtures, integration tests, fault injection and authorized qualification. Fix workload, hardware, compiler, profile, scenario, tolerances, time limits and independent evidence before measurement. Measure useful work, correctness, CPU, memory, p50/p95/p99, errors and variance. Compare only equivalent authorized workloads. No numeric performance target is approved. Distinguish PASS, FAIL, BLOCKED, INVALID and NOT_RUN. D23/D29/D61 govern acceptance and performance criteria.

## Traceability and release gates

The functional catalog retains its six milestone IDs and existing feature IDs. Historical M0–M10 are traceability labels. F01 inventories upstream, F02 covers licensing and provenance, F03 reconciles the catalog, F04 defines tests and metrics, F05 reviews initial contracts and F06 prepares workspace and CI. M1–M3 cover Prototype, M4–M6 the local Alpha cycle. Historical M8 inter-map and NPC work plus logistics and integrated acceptance precede MVP. M7 is cross-cutting performance and failure work. M9 and M10 concern later programmable automation, extensions and desktop work. D22 has not approved the Beta/MVP mapping. D34 gates public distribution.

An approved direction does not approve its remaining contract units. Decision approval, evidence, scoped contract closure and implementation are distinct. Require only the units consumed by a task. Independent investigations do not depend on their own conclusions. Reopening an incompatible contract blocks new dependent claims and requires review of active work. D1 is authoritative for operational state after reconciliation. Discord discussions do not approve decisions. D24, D33, D35, D39 and D40 are retired and must not be reused. Pending preferences include D11, D22, D28, D43, D47, D50, D52 and D53. D21 remains a human license decision.

## Functional requirements

| ID | Direction | Priority or phase | Expected evidence |
| --- | --- | --- | --- |
| RK-RF-01 | Create a session profile and authorized target | Fundamental | Validation identifies missing or invalid fields |
| RK-RF-02 | Start, stop and inspect a session through Application API/CLI | Fundamental | Observable operations and explicit errors |
| RK-RF-03 | Isolate mutable session state and reject old generations | Fundamental | Isolation and stale-message tests |
| RK-RF-04 | Decode frames by protocol phase into typed events | Fundamental | Valid, fragmented, coalesced and malformed fixtures |
| RK-RF-05 | Update state from observed facts and represent uncertainty | Fundamental | Ambiguous responses never imply success |
| RK-RF-06 | Evaluate a deterministic gameplay strategy in Rust | Fundamental | Repeatable decisions with a controlled clock |
| RK-RF-07 | Validate and arbitrate commands by session and semantic resources | Fundamental | Conflicts have traceable reasons |
| RK-RF-08 | Send actions and observe confirmation, timeout, rejection or unknown outcome | Fundamental | Correlated results |
| RK-RF-09 | Reuse compatible immutable resources without fixing topology | Important | Explicit identity and validity |
| RK-RF-10 | Emit correlated diagnostics without blocking decisions | Important | Measured saturation behavior |
| RK-RF-11 | Reload validated configuration when supported | Post-MVP D19 | Failure preserves active version; post-MVP D19 |
| RK-RF-12 | Provide optional native programmable automation and distinct external extensions | Post-MVP | Post-MVP; independent modules |
| RK-RF-13 | Run on Linux, Windows and macOS | Agreed direction | CI and qualification on each platform |
| RK-RF-14 | Authenticate, select a character and enter the world | Prototype | Independent observation of map entry |
| RK-RF-15 | Navigate locally and confirm progress and arrival | Prototype | Handle valid routes, blockage and context changes |
| RK-RF-16 | Perform basic combat and use at least one skill | Prototype | Observe effects and distinguish target disappearance from death |
| RK-RF-17 | Represent inventory, collect and recover resources | MVP | Verify changes without blind retries |
| RK-RF-18 | Compose objectives and resume after interruption | MVP | Revalidate preconditions and reject stale actions |
| RK-RF-19 | Inspect progress and request or cancel objectives through the Application API | MVP | CLI and integration tests share the execution path |
| RK-RF-20 | Provide documented useful configuration templates by responsibility | MVP | Clean installation supports a common cycle without code |
| RK-RF-21 | Validate and inspect effective configuration by area | MVP | Errors identify file, field, reason and correction |
| RK-RF-22 | Customize settings without duplication or overwriting preferences | MVP | Preserve preferences and diagnose conflicts |
| RK-RF-23 | Explain execution, blocking and ineligibility of configured policies | Proposed incrementally | Show condition, observed or unknown value and arbitration reason |
| RK-RF-24 | Navigate between maps through qualified means and return to hunting | MVP | Observe transitions, readiness, failures and return |
| RK-RF-25 | Interact with NPCs, equip and unequip, store, withdraw, buy and sell | MVP | Observe specific effects and handle partial or uncertain outcomes |
| RK-RF-26 | Compose hunting, resupply, logistics and return without microcommands | MVP | Verify repeated cycles, interruption and resumption |

## Non-functional requirements

| ID | Requirement | Evaluation |
| --- | --- | --- |
| RK-RNF-01 | Unambiguous mutable ownership per session | Type and flow review; isolation tests |
| RK-RNF-02 | Typed pipeline without raw bytes in gameplay | Boundary and architecture tests |
| RK-RNF-03 | Bounded queues, documented backpressure and fairness | Measure saturation without silently dropping critical facts |
| RK-RNF-04 | Immutable shared compatible resources with explicit revisions | Revision and provenance tests |
| RK-RNF-05 | Separate confirmed, inferred, stale and unknown state | Disconnect and ambiguous acknowledgement cases |
| RK-RNF-06 | Describe failure isolation and its limits | Fault injection and boundary documentation |
| RK-RNF-07 | Portability from foundation | CI and execution on three platforms |
| RK-RNF-08 | Explicit policy for secrets, logs, persistence and game data | Redaction and retention tests |
| RK-RNF-09 | Performance claims require reproducible benchmarks | Workloads, percentiles, CPU, memory, queues and correctness |
| RK-RNF-10 | Replay and differential tests verify invariants | Legal fixtures and relevant event/state comparisons |
| RK-RNF-11 | Idle cost and reaction latency avoid unnecessary evaluations | Measure event-to-send latency and evaluation rate |
| RK-RNF-12 | Slow consumers and heavy work do not silently corrupt or stall state | Mixed load, saturation and stale results |
| RK-RNF-13 | Operations and policies expose reasons for acceptance, blocking and completion | Correlated traces and failure tests |
| RK-RNF-14 | Text configuration usability with progressive complexity and consistent vocabulary | Measure task completion, errors, documentation lookups and time |
| RK-RNF-15 | One semantic configuration source preserving user data and validation | Compare effective configuration and test file preservation |

## Acceptance scenarios

| ID | Scenario | Expected result |
| --- | --- | --- |
| AC-01 | Authorized connection and selection | Correct phase, character and map observed before gameplay |
| AC-02 | Fragment and coalesce frames; change phase | Same ordered facts as reference; controlled invalid input errors |
| AC-03 | Move to reachable and unreachable destinations | Confirmed arrival or bounded explicit failure |
| AC-04 | Cancel or change maps during computation | No stale plan sends commands |
| AC-05 | Attack and use a skill; separately remove the target | Demonstrated effect; disappearance alone is not death |
| AC-06 | Collect, use an item and simulate ambiguous response | Observed inventory or explicit uncertainty without unsafe retry |
| AC-07 | Recovery interrupts navigation or combat | Compatible resources, preserved progress and revalidated resumption or terminal reason |
| AC-08 | Manual, pause and stop during an action | Respect authority and do not assume reversal of in-flight effects |
| AC-09 | Repeat an autonomous cycle | Maintain the objective with collection and recovery within limits |
| AC-10 | Two sessions, one under load or failure | No cross-session corruption; measure fairness and document failure boundaries |
| AC-11 | Slow log consumer and saturated critical queue | Telemetry does not block; preserve integrity or explicitly degrade and recover |
| AC-12 | Fresh install, area edit, error and effective configuration query | Useful templates, localized errors, no unsolicited start or lost preferences |
| AC-13 | Disconnect during uncertain operation | New generation and reconstruction without blind replay |
| AC-14 | Invalid and valid reload with concurrent change | Preserve old revision on failure; revalidate when implemented after MVP |
| AC-15 | Inter-map navigation and NPC dialogue | Confirm destination, coherent dialogue and context loss handling |
| AC-16 | Equip, unequip, store, withdraw, buy, sell and resupply | Independent effect evidence; handle partial and uncertain outcomes |
| AC-17 | Repeat hunt, logistics, return and hunt | Resume objective with sufficient supplies and weight without duplicate transactions |
| AC-18 | Death, missing supplies and platform qualification | Safe stop, defined behavior, three OSes and two isolated sessions |

## Research entry points

The [Desktop investigation reference](desktop.md#upstream-research-reference) records the OpenKore master revision observed on 2026-12-15. For other investigations, fetch and record the actual current revision and inspect the relevant paths and symbols again.

Useful historical entry points include `src/AI.pm`, `src/AI/CoreLogic.pm`, `src/Task/Route.pm`, `src/Task/MapRoute.pm`, `src/Task/CalcMapRoute.pm`, `src/Utils/PathFinding.pm`, `src/auto/XSTools/`, `src/Field.pm`, `src/Network/Receive.pm`, `src/Network/PacketParser.pm` and `src/FileParsers.pm`. Inspect `control/`, `tables/` and `fields/` for compatibility inventory. These paths are research leads and require current verification and licensing review before reuse.
