# RustKore Desktop

**Subsystem specification · candidate 0.2 · post-MVP**

Source proposal v0.2 has SHA-256 `82d7b0d3f381c56551aef3610b5efe08ced90143be4bb888f94dc89a41c17472`. This document records the proposed Desktop direction for review. [The general architecture](architecture.md) governs product scope and shared contracts. The MVP remains headless and independent of Desktop delivery. The proposal is reconciled against RK-MVP-2026-12-15-r1.2 and its candidate architecture v0.8.0. Update this reference when the canonical revision is published. Operational decisions, evidence and task states belong to the coordinator.

## Purpose and scope

Desktop is a local, modular, customizable, multiplatform interface for preparing, operating and supervising RustKore. It shares the Application API with CLI and automation. It owns presentation state only. It requires no coordinator, Discord, MCP or graphical dependency in headless mode.

The proposed first Desktop release follows MVP qualification. It includes session selection and lifecycle controls, character status, a lightweight tactical map, inventory and skill inspection, automation explanations, supported semantic actions, events and console, effective configuration inspection, diagnostics and saved workspaces. Chat is conditional on supported Core capabilities. Show unavailable data and actions explicitly. Avoid inventing protocol or gameplay support for a panel.

Correctness, safety and state integrity are mandatory. Compare usability, accessibility, resource cost, portability and maintainability among conforming alternatives. Visual World, a visual configuration editor, external addons, advanced windows and bulk operations are independent later evolutions. They do not gate MVP or the first Desktop release.

## Logical boundaries

```mermaid
flowchart TB
  CLI --> API[Application API]
  Automation --> API
  Shell[Desktop shell] --> API
  Modules[Internal modules and workspaces] --> Shell
  Map[Tactical map] --> Modules
  API --> Core[Session runtime and domain]
  Core --> Operations[Gameplay operations]
  Core --> Network[Protocol and transport]
  World[Optional Visual World] -.-> Shell
  Assets[Authorized asset provider] -.-> World
```

| Responsibility | Owns | Boundary |
| --- | --- | --- |
| Application API | Semantic commands, queries, capabilities, results and events | Core validates context and authority; no toolkit dependency |
| Desktop shell | Window lifecycle, selection, navigation, module registry and accessibility | No sockets, protocol decoding or gameplay arbitration |
| Presentation adapter | Read-only projections, event presentation, command correlation and bounded visual work | No authoritative world state |
| Internal modules | Visual state and user intentions | Submit through shared semantic operations |
| Layout storage | Module instances, bindings, presets and visual preferences | Excludes secrets, observed world data and pending commands |
| Visual World | Optional rendering of semantic projections with authorized assets | Separate from tactical map; no gameplay authority |

The diagram describes logical responsibilities. D09, D17, D30 and D36 govern physical topology and shared contracts. Direct calls and simple types are candidates. Separate processes or IPC require evidence and explicit review. Process separation alone does not guarantee sandboxing or survival of failures.

## Session and command contracts

D13/D58 govern identity and readiness. Use Core session identity, connection or session generation, map generation and entity identity where applicable. A projection revision identifies an observation and does not prove every fact is current. The names are illustrative until the Core contracts are approved.

Capture the destination and command-specific preconditions at interaction time. The Core revalidates authority, mode, identity and context at admission. A switch from session A to B must never redirect an action to B. Map transitions, reconnects, character changes and reused entity IDs invalidate incompatible selections and actions. Historical data may be shown with an explicit stale label. Connection, readiness, automation mode and command outcome are separate dimensions.

D05/D57/D47 govern admission and outcomes. Display local rejection, admission, pending work and confirmed, failed or unknown results faithfully. Correlate late responses with the original operation. Never retry an uncertain non-idempotent action blindly. Pause does not imply logout. Stop does not reverse committed remote effects. Global commands have no implicit session target. Future batch actions need explicit scope and per-session results.

## Projections and resource limits

Use simple read-only projections first. Session summaries should not materialize every world. Query inventory and skills on demand, with completeness and validity. Reuse compatible immutable geometry. Update actors and routes only for visible contexts. Batch events and logs with bounded cursors and loss indicators.

Rendering cadence is independent of network and decision cadence. Minimized, hidden or closed views should release unnecessary work. Bound queues, caches, retained projections, history and work per update. A slow visual consumer may discard replaceable telemetry with a gap indicator and resynchronization. Essential command results and Core facts must remain recoverable under the approved retention policy. Reject saturated commands explicitly. Consider deltas or shared caches only after measuring cost and defining gap recovery.

## Modules and workspaces

A module is an internal compiled presentation capability. An instance has its own stable identity, binding and visual preferences. Module descriptors can describe supported bindings and settings schema revisions. These are conceptual contracts, not final Rust types or a plugin ABI.

| Binding | Behavior |
| --- | --- |
| Selected | Follows current selection and clears incompatible local selections |
| Pinned | Retains the explicit session identity when unavailable and shows a placeholder until the user chooses another |
| Global | Shows application or multi-session information without an implicit command target |

| Module | Natural binding | Prerequisite |
| --- | --- | --- |
| Sessions | Global | Session lifecycle and queries |
| Status | Selected, Pinned | State and readiness |
| Tactical map | Selected, Pinned | Navigation and world projections |
| Inventory | Selected, Pinned | D42 and inventory readiness |
| Skills | Selected, Pinned | D41 and semantic skill catalog |
| Automation | Selected, Pinned | D02/D03/D04/D60 and diagnostics |
| Control | Selected, Pinned | D17/D47/D05/D57 |
| Events | Selected, Pinned, Global | D26 and retention |
| Console | Explicit scope | D17 shared commands |
| Diagnostics | Selected, Pinned, Global | D26/D29 |
| Configuration | Explicit profile | D14/D49–D54/D62, D55 for visual editing |
| Chat | Selected, Pinned | Supported communication capability |

Start with sessions, status, map, control and events/console. Group modules according to observed workflows. Each row does not imply a crate or service.

Candidate workspace presets are Operation, Automation, Team and Diagnostics. Operation combines sessions, status, map, controls and activity. Automation emphasizes objective, conditions and blockers. Team compares session summaries and pinned views without rendering every map. Diagnostics offers console, events and metrics. Operation and Diagnostics are initial candidates. Users can rename, rearrange, save and restore layouts. The default should work without setup.

```text
RustKore       Workspace: Operation      Session: selected
Sessions       Tactical map               Status / objective
               Observed position / route  Pause / stop
Activity       Console     Inventory      Skills
```

Keep the active session, connection, objective and stop control discoverable. Use consistent typography, spacing, semantic status labels and visible keyboard focus. Provide text alongside color and accessible names for controls. Evaluate keyboard flow, scaling, localization and long labels at representative notebook and desktop sizes. No palette or toolkit is approved.

## Layout and configuration

Version and bound layout data. Support tabs, splits, resizing, multiple instances, saving and restoration. Preserve an invalid original and explain fallback. Missing modules retain recoverable placeholders. Evaluate consistent file replacement and recovery on each platform under D25/D28. Native detached windows and multi-monitor recovery require separate validation.

Visual preferences are separate from native gameplay YAML. Never persist credentials, observed inventory, pending commands or sensitive logs in layouts. A future D55 editor uses the canonical schema, validation and precedence. Detect concurrent revisions, preserve unknown fields and comments when possible, or show an explicit patch and request confirmation. Editing does not imply hot reload under D19.

## Technology investigation

Compare plausible options with the same simulated workflow. egui/eframe is an initial candidate because the Playground uses it. Compare a suitable declarative alternative such as Iced or Slint if requirements justify it. Evaluate licenses, maintenance, native accessibility, keyboard behavior, rendering and distribution. For egui, compare egui_dock and egui_tiles for the required layout behavior and persistence. Recheck versions and compatibility before any spike. No toolkit, docking library, IPC, WebAssembly, dynamic library or external addon architecture is approved.

Compare map-first, session-summary-first and diagnostics-first layouts using the same tasks. Map-first prioritizes movement, session summaries prioritize supervision, and diagnostics-first favors investigation at the cost of ordinary operation. The candidate default is Operation with progressive disclosure of diagnostics. Validate it with users before selecting a final direction.

## Optional evolution

Visual World is a separate optional renderer of the same semantic world. Camera, interpolation and animation cannot change authoritative positions or action eligibility. Use a separate authorized asset provider with provenance and bounded decoding. Synthetic or independently licensed assets suffice for testing. D21/D37 govern use and distribution. Disabling the renderer releases its resources. A separate process and IPC are candidates if measured containment or resource benefits justify their cost.

External addons are distinct from internal modules, native macros and rendering. D16/D36/D30 govern any future extension design. Evaluate concrete needs, identity, version compatibility, capabilities, input validation, resource bounds, isolation, updates and revocation. No arbitrary third-party code is loaded by the first Desktop version.

## Decision traceability

| Existing decision | Proposed Desktop application | Remaining gate |
| --- | --- | --- |
| D18 | Local modular Desktop and workspaces | Product scope and layout priority remain subject to review |
| D17, D13, D58 | Shared semantic API, contextual identity and read-only state | Core contract units before UI-03 |
| D05, D57, D47 | Correlated outcomes, modes and manual authority | Operation and mode units before real controls |
| D10, D26 | Bounded visual consumers and diagnostics | Validate limits and retention |
| D09, D30 | Logical boundaries and implementation contracts | Physical topology remains open |
| D25, D28, D34 | Layout persistence, platform qualification and distribution | UI-05 and applicable release approval |
| D55, D19 | Visual editor and reload | UI-E2 only |
| D21, D37 | Dependency and asset provenance | UI-01 and UI-E3 as applicable |
| D16, D36 | External extension authority and security | UI-E4 only |
| D29, D56, D61 | Performance, usability and acceptance evidence | Set budgets before qualification |

This table proposes links to existing decisions. It does not change their operational states or approve closure units. No Desktop-only gate may block Foundation, Prototype, Alpha or MVP.

## Development sequence

UI identifiers are planning references. They are not D1 task IDs, decision IDs or new release milestones.

| Reference | Scope | Prerequisites | Exit evidence |
| --- | --- | --- | --- |
| UI-00 | Reconcile scope and audit Playground | Responsible authorization, independent of S0 | Compatibility matrix, gaps and reviewed alternatives |
| UI-01 | Isolated toolkit and layout proof | UI-00, license and test environment | Simulated workflow, keyboard, persistence, CPU, RAM, latency and reviewed recommendation |
| UI-02 | Optional modularity proof | UI-01 and experimental direction | Independent instances, bindings, recovery and simulated projections |
| UI-03 | Real Core integration | MVP qualified, D13/D17/D47/D58 units, explicit start approval | Sessions, status, map, controls and activity through the shared API; headless regressions |
| UI-04 | Operational coverage | UI-03 and available data/contracts | Inventory, skills, automation, effective configuration, workspaces and diagnostics |
| UI-05 | Desktop qualification | UI-04, D28/D34 and licenses | Usability, security, performance, recovery and platform evidence |
| UI-E1 | Advanced layout and native windows | Demonstrated need and platform study | Focus, DPI, monitor and recovery tests |
| UI-E2 | Visual configuration editor | D55 and approved schema/persistence | Round-trip or explicit patch, conflicts and no silent loss |
| UI-E3 | Visual World | Projection contract and D21/D37 | Authorized assets, bounded rendering and fallback |
| UI-E4 | External addons | Concrete use cases and D16/D36/D30 | Versioned authority, security and containment tests |

UI-00 through UI-02 are optional authorized research. They may proceed in isolation without changing MVP contracts. UI-03 through UI-05 require post-MVP authorization. Optional evolutions have independent gates. Review existing tasks before creating any production work. Record each actual blocker with affected work, decision unit or dependency, evidence needed, owner role and current state. Investigations never depend on their own conclusion.

## Upstream research reference

On 2026-12-15, the inspected OpenKore reference was [OpenKore master](https://github.com/OpenKore/openkore/tree/61e4ecceb7face187c84c1ffa2dc7ee2d786bb17). The inspection covered `src/Interface/Wx.pm` (`createInterface`, `createSplitterContent`, `iterate`), `src/Interface/Wx/Dock.pm` (`attach`, `detach`, `Fit`) and `src/Interface/Wx/ConfigEditor.pm` (`setConfig`, `onChange`, `revert`). These provide examples of presentation, docking and editing responsibilities. They do not define RustKore's API or establish parity. The catalog's historical source references retain their original observation revision. No upstream code was imported.

## Playground audit

The inspected experimental branch is `claude/project-thread-ofbuet` at `e19d8379dc16b3c6760be2296f61f7219418a7e9`, observed on 2026-12-15. It is separate from the production scope.

| Area | Observed evidence | Proposed disposition |
| --- | --- | --- |
| Data source | `crates/ui-playground/src/source.rs` exposes borrowed model collections and command submission | Adapt against D17; do not promote its trait to the Core API |
| Simulator | `sim.rs` has seeded state, fixed steps, pending commands and bounded logs | Retain as experimental fixtures where useful |
| Identity | `model.rs` includes map generation in entity IDs and separate connection/automation states | Compare with Core session, readiness and correlation contracts |
| Map | `world.rs` draws terrain, entities, route and picking | Adapt projection and selection semantics; no authoritative position |
| Layout | `app.rs` saves panel visibility and layers with eframe storage | Fixed panels are insufficient for arbitrary instances, bindings or recovery |
| Theme | `theme.rs` centralizes colors, spacing and text roles | Candidate visual tokens, subject to accessibility review |
| Tests | `sim_tests.rs` covers determinism, stale IDs, movement and command outcomes | Preserve relevant scenarios as research evidence; add real adapter and UI tests later |
| Dependencies | Workspace is UNLICENSED; eframe/egui 0.38 and serde are declared | Review actual locked dependency licenses and distribution before reuse |

The Playground uses a concrete simulator in the app and steps it from the UI frame loop. Its data source exposes a single current map and borrowed collections. These are experimental constraints to revisit for independent Core progress and multiple session projections. At the inspected revision, `cargo fmt --all -- --check`, `cargo test --workspace --locked` (13 tests) and `cargo clippy --workspace --all-targets --locked -- -D warnings` passed on the local macOS environment. No benchmark was run. Screenshots show the experimental interface only. Real runtime integration, visual accessibility, cross-platform qualification and measured performance remain unverified. Do not merge the branch automatically.

## Acceptance and evidence

These IDs belong to this subsystem. All remain unverified until the relevant implementation and evidence are reviewed.

| ID | Scenario | Expected result |
| --- | --- | --- |
| UI-AC01 | Headless build and execution | No graphical dependency or window initialization; qualified operations remain available |
| UI-AC02 | Two sessions | Status, inventory, map and commands remain isolated; Selected and Pinned retain their semantics |
| UI-AC03 | Act on A, select B before execution | Command remains addressed to A or is rejected |
| UI-AC04 | Reconnect, map change, character change and reused IDs | Old references cannot enable actions |
| UI-AC05 | Connected with incomplete inventory | Unknown data is explicit and dependent actions are disabled |
| UI-AC06 | Rejected, pending, confirmed, expired and uncertain command | Correct correlation and feedback, without blind retries |
| UI-AC07 | Pause, stop, resume and manual action | Common authority and D47 behavior are preserved |
| UI-AC08 | Two instances, rearrange and restore | Independent preferences, bindings and layout survive |
| UI-AC09 | Corrupt or incompatible layout, missing module | Recoverable fallback and warning preserve the original |
| UI-AC10 | Slow consumer, burst, minimization or no subscribers | Bounded work, explicit gaps and recoverable essential results |
| UI-AC11 | Close and reopen panel, exit application | Panel close preserves session; app exit follows explicit topology policy |
| UI-AC12 | Tactical map and interpolation | Rendering never changes domain state; actions use valid observed identity |
| UI-AC13 | User tests of session, status, objective, error and stop | Tasks succeed without internal knowledge; friction is documented |
| UI-AC14 | D28 platform targets | Actual graphics, keyboard, focus, DPI and recovery verified |
| UI-AC15 | Sensitive logs, paths and configuration | No secrets in projections, layout or reports; safe input handling |
| UI-AC16 | Equivalent headless and Desktop workload | Report CPU, memory, latency, useful work and confirmed effects |
| UI-AC17 | Optional evolutions | Each has its own approved criteria before work; none gates first release |

Use deterministic fixtures, contract tests, negative cases, integration and manual usability/platform checks. Fix revisions, workload, hardware, compiler and budgets before qualification. Compare equivalent work with repeated samples, CPU idle and active, platform-specific memory metrics, frame time, p95/p99 interaction and gameplay latency, projection cost, queue loss and confirmed actions. Measure one and two sessions and larger representative loads where supported. Include minimization and bursts. Separate profiling from ordinary runs. Record PASS, FAIL, BLOCKED, INVALID or NOT_RUN with limitations. Screenshots supplement evidence and cannot establish authority or correctness.
