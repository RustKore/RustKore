# RustKore UI Playground

Desktop shell for RustKore, built with egui/eframe and driven only by simulated data.
It exists to develop and evaluate the interface before the real runtime is connected.
The components are meant to be reused by the future official interface.

Status: M0 foundation. Not connected to the runtime, to any server, or to game assets.

## Run

```text
cargo run -p rustkore-ui-playground
cargo run -p rustkore-ui-playground -- --scenario critical-hp --character 1 --size 1280x800
cargo run -p rustkore-ui-playground -- --help
```

Scenarios: `normal-combat`, `critical-hp`, `disconnected`, `automation-paused`,
`map-change`, `no-entities`, `simulated-failure`.

Characters: `1` Aldric (Knight, connected, in combat), `2` Elin (Priest, supports the party),
`3` Corin (Merchant, disconnected).

## Layout

- Navigation rail: World is implemented; Automation, Sessions, Analytics, Diagnostics and
  Settings are shown as not implemented yet.
- Sessions: characters with connection state, HP and current activity. Selecting one updates
  the header, the map, the inspector and the activity panels.
- Header: identity, HP/SP, connection and automation as separate states, pause/resume and
  connect/disconnect. Commands go through the data source and show their result.
- World: tactical map with zoom, pan, layer toggles, route display, and entity/cell selection.
  The confirmed position is drawn separately from the planned route.
- Inspector: actions depend on the selected entity type. An entity from an older map generation
  reports that it is no longer on the map.
- Activity, Chat and Console: filtered events (uncertain ones are marked), simulated chat, and a
  console with a minimal command set (`/help` lists it).
- Status bar: states that the data is simulated, shows the scenario and clock controls.

## Architecture

- `model.rs`: plain data (characters, entities, map, events, commands, outcomes). No egui.
- `source.rs`: the `DataSource` trait. The UI reads snapshots and submits commands only through it.
- `sim.rs`: deterministic simulator. Fixed 100 ms steps, seeded generator, bounded logs
  (500 events, 200 chat messages, 200 command records).
- `app.rs`, `world.rs`, `icons.rs`, `theme.rs`: widgets and the design tokens. Colours, sizes and
  spacing are centralised in `theme.rs`.

The UI never mutates game state directly. Map changes invalidate entity ids through the map
generation, so stale selections are detected instead of pointing at a different entity.

## Checks

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Thirteen unit tests cover determinism, the scenarios, command outcomes, the pending-to-confirmed
move, bounded event logs, stale entity ids after a map change, and console parsing.

## Screenshots

Captured from the running application under a virtual X display (software OpenGL), not from
mock-ups. See `docs/ui-playground/` in the repository root.
