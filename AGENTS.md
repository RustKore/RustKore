# Agent instructions

## Scope and source of truth
- This repository implements RustKore, a Rust reimplementation of OpenKore. The coordination service is separate; do not change it as part of software tasks.
- Use the official OpenKore master branch as the moving research reference. At the start of every investigation, record the upstream repository, branch, exact commit SHA actually inspected, and observation date in the task deliverable or pull request. Include relevant source paths and symbols so the finding can be reproduced; never treat a historical SHA as a permanent project pin.
- Preserve externally observable behavior by default. Document intentional deviations and evidence; do not claim parity without a test.
- Keep the existing OpenKore control/, tables/ and fields/ formats as compatibility targets. Do not silently reinterpret options or require a new config format.
- Do not import upstream or third-party source until licensing and attribution requirements have been established. Do not commit proprietary game assets, credentials, or personal data.
- Test network/game behavior only against authorized environments or synthetic fixtures. No production-game sessions are required for CI.

## Engineering
- Prefer clear, typed, narrowly scoped Rust APIs, explicit state ownership and bounded queues. No global mutable singleton, blocking I/O in the decision loop, unbounded growth or gratuitous abstraction.
- Keep pure computations independent from network, UI, filesystem and timers. Inject clocks and random sources where needed to make tests deterministic.
- Separate parsing, world-state updates, decision making and command execution. Preserve event ordering and distinguish intended movement from confirmed server position.
- Prefer measured improvements; record workload, hardware, compiler/profile, baseline, correctness checks, runtime and memory where relevant. Do not claim speedups from language choice alone.
- Support stable Rust on Windows, Linux and macOS (Apple Silicon included). Minimize dependencies and unsafe code; document any exceptions.
- Treat malformed data, disconnects, cancellations, stale state and unknown protocol versions as explicit cases, not panics.
- Do not implement a GUI, plugin runtime or broad protocol support before their interfaces and acceptance criteria have been agreed.

## Collaborative workflow
1. Consult project context, progress and tasks through the RustKore MCP. Reserve an available task before editing; respect dependencies and lease heartbeat.
2. Work in a dedicated branch/fork and keep changes limited to the task. Read the relevant upstream implementation and existing contracts before writing code.
3. Add regression tests, run the checks applicable to the task and report actual results. Standard checks once the workspace exists: cargo fmt --all -- --check; cargo clippy --workspace --all-targets -- -D warnings; cargo test --workspace.
4. Open a PR to this repository. Include task ID, scope, upstream references, compatibility changes, commands, evidence, known limitations and the final commit SHA.
5. Submit through MCP and await independent review. Do not self-review, bypass checks, merge without authorization, or report integration before the PR is merged.
6. If blocked, record concrete evidence, release or update the task according to its lease, and avoid duplicate work.

Never include a token in commits, logs, PR descriptions or MCP task results.
