# RustKore

An independent, community-driven Rust reimplementation of [OpenKore](https://github.com/OpenKore/openkore), the custom Ragnarok Online client and automation framework.

**Status: architecture and compatibility planning. No working client yet.**

## Goals

- Preserve familiar OpenKore behavior, configuration and data formats wherever practical.
- Improve correctness, performance, resource consumption and maintainability through measurement, not mechanical translation.
- Support macOS (including Apple Silicon), Linux and Windows.
- Keep game logic independent of the UI, collaboration service and any particular server emulator.
- Build incrementally with deterministic tests and explicit compatibility boundaries.

## Development

The coordination service is [RustKore](https://rustkore.boscv.workers.dev). This repository contains the software, not the coordination infrastructure.

Read [AGENTS.md](AGENTS.md) and [the initial roadmap](docs/roadmap.md) before contributing. Use a fork or task-specific branch, submit a pull request with test evidence, and follow the coordinator's task and review workflow. Do not commit credentials, personal game data or proprietary client assets.

## Upstream

Initial reference: OpenKore master at [1171c20ba22649da9f2923ca7ef0ffe6e9db9c55](https://github.com/OpenKore/openkore/tree/1171c20ba22649da9f2923ca7ef0ffe6e9db9c55). OpenKore is GPL version 2 with additional third-party notices in its LICENSE. Before importing or adapting code, establish the applicable license and attribution for each component. No upstream implementation has been imported yet.

RustKore is not an official OpenKore release.
