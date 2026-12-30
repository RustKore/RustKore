# Agent instructions

## Institutional responsibilities

- Own the complete assigned objective. Treat explicit criteria as the minimum and identify indispensable implicit work within the authorized scope. Do not take over dependent tasks.
- Deliver a concrete, verifiable artifact usable by downstream work. Match evidence to the nature and risk of the work. Record limitations, uncertainty and real blockers.
- Before submission, compare the delivered artifact with the objective and criteria. Check for omissions, inconsistencies and unsupported claims.
- Independent reviewers assess the artifact against the original objective, actively seek missing work and record evidence and reasons for their decision. Reject incomplete work with actionable findings.
- Follow the Definition of Done and the applicable authorization and governance rules. Commits, PRs, passing tests and automated reviews alone do not establish completion.
- Protect credentials and private data. Respect authorized scope, approvals and security boundaries throughout development, release, production and maintenance.

## Sources and responsibilities

- This file contains permanent engineering and contribution rules. Architectural documents and decisions define technical contracts.
- RustKore-DEV and its MCP coordinate RustKore software tasks, dependencies, leases, submissions and reviews. Follow the repository-specific workflow below.
- Individual configuration supplies credentials and local tools. Keep secrets outside version control and do not use local preferences to override project rules.

## Scope and source of truth
- This repository implements RustKore, an independent Rust client for authorized Ragnarok Online environments. The coordination service is separate; do not change it as part of software tasks.
- Use the official OpenKore master branch as the moving research reference. At the start of every investigation, record the upstream repository, branch, exact commit SHA actually inspected, and observation date in the task deliverable or pull request. Include relevant source paths and symbols so the finding can be reproduced; never treat a historical SHA as a permanent project pin.
- Use functional capability as the compatibility target. Document observable differences and evidence. Do not claim parity without a test.
- Follow docs/architecture.md for scope. Native YAML is the MVP configuration format. Legacy conversion and native programmable macros are post-MVP. External plugins are a separate future responsibility.
- Do not import upstream or third-party source until licensing, provenance and attribution have been established and authorized. D21 and D37 govern relevant material. Do not commit proprietary game assets, credentials, or personal data.
- Test network/game behavior only against authorized environments or synthetic fixtures. No production-game sessions are required for CI.

## Engineering
- Prefer clear, typed, narrowly scoped Rust APIs, explicit state ownership and bounded queues. No global mutable singleton, blocking I/O in the decision loop, unbounded growth or gratuitous abstraction.
- Keep pure computations independent from network, UI, filesystem and timers. Inject clocks and random sources where needed to make tests deterministic.
- Separate parsing, world-state updates, decision making and command execution. Preserve event ordering and distinguish intended movement from confirmed server position.
- Prefer measured improvements; record workload, hardware, compiler/profile, baseline, correctness checks, runtime and memory where relevant. Do not claim speedups from language choice alone.
- Support stable Rust on Windows, Linux and macOS (Apple Silicon included). Minimize dependencies and unsafe code; document any exceptions.
- Treat malformed data, disconnects, cancellations, stale state and unknown protocol versions as explicit cases, not panics.
- Follow docs/README.md for document authority. Desktop is a proposed post-MVP subsystem in docs/desktop.md. Its research may proceed only with authorization and must not gate MVP. Keep the Core and headless build independent of GUI dependencies. Do not implement a GUI, plugin runtime, macro engine or broad protocol support during the MVP. Toolkit, topology and addon choices remain subject to review.

## Collaborative workflow
1. Consult project context, progress and tasks through the RustKore MCP. Reserve an available task before editing; respect dependencies and lease heartbeat.
2. Work in a dedicated branch/fork and keep changes limited to the task. Read the relevant upstream implementation and existing contracts before writing code.
3. Read the canonical scope and relevant decision units. A conditional direction does not close a contract. Escalate shared API, dependency, state ownership, security and schema changes for technical review. Product scope, licensing, data policy and publication require human approval. Never bypass holds or leases.
4. Add regression tests, run the checks applicable to the task and report actual results. Standard checks once the workspace exists: cargo fmt --all -- --check; cargo clippy --workspace --all-targets -- -D warnings; cargo test --workspace.
5. Open a PR to this repository. Include task ID, scope, upstream references, compatibility changes, commands, evidence, known limitations and the final commit SHA.
6. Submit through MCP and await independent review. Do not self-review, bypass checks, merge without authorization, or report integration before the PR is merged.
7. If blocked, record concrete evidence, release or update the task according to its lease, and avoid duplicate work.

Never include a token in commits, logs, PR descriptions or MCP task results.
