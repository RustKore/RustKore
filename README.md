# RustKore

An independent Rust client for automation in authorized Ragnarok Online environments. The goal is progressive functional capability comparable to or better than [OpenKore](https://github.com/OpenKore/openkore), with an independent architecture.

**Status: architecture and compatibility planning. No working client yet.**

## Goals

- Deliver a headless CLI for preparing, automating and supervising sessions.
- Demonstrate autonomous combat in Prototype, a local hunting cycle in Alpha, and a complete logistics and resupply cycle in the MVP.
- Use native YAML configuration. Legacy conversion, programmable macros, external plugins and the [Desktop](docs/desktop.md) are post-MVP.
- Support macOS, Linux and Windows. The qualification matrix remains subject to D28.
- Measure correctness, performance and resource usage under reproducible workloads.

## Development

The [coordination workspace](https://rustkore.dev) is external to the client runtime. This repository contains the software and its versioned scope. No working client is claimed.

Read the [documentation index](docs/README.md), [architecture and scope](docs/architecture.md), [roadmap](docs/roadmap.md), [functional catalog](docs/feature-roadmap.json) and [AGENTS.md](AGENTS.md). Product and contract approvals are tracked in the workspace. A decision direction does not automatically approve its implementation details.

Use a task-specific branch and independent review. Do not commit credentials, personal data or proprietary game assets. Public distribution requires D34 approval.

## Upstream

Research reference observed on 2026-12-15: OpenKore master at [d5594be8a106666ab7b507390011df57cb357638](https://github.com/OpenKore/openkore/tree/d5594be8a106666ab7b507390011df57cb357638). This observation is not a permanent pin. OpenKore is GPL version 2 with additional third-party notices in its LICENSE. Before importing or adapting code, establish the applicable license and attribution for each component. No upstream implementation has been imported yet.

RustKore is not an official OpenKore release.
