# F01 — Upstream architecture inventory

Task: F01 — Upstream architecture inventory (`bbb517c4-2756-4539-9bd9-947e9f892e29`).

## Reference and method

- Upstream: https://github.com/OpenKore/openkore, branch `master` (moving reference, not a pin).
- Commit inspected: `e8aa14c1eecf4341434845d77ebb92a3f8777e3e` (committed 2026-12-28T16:24:08Z).
- Observation date: 2026-12-28 (UTC).
- Method: read-only GitHub codeload archive of `master`, inspected with `grep -n` and `sed -n` over the paths below. No upstream code imported.
- Labels: **CONFIRMED** = read at this SHA. Line numbers apply only to this SHA.

### Reproducible counts (run from the archive root)

```bash
# callHook call sites, excluding comment lines
grep -rn "callHook" src --include='*.pm' --include='*.pl' | grep -v ':[0-9]*:\s*#' | grep -v 'sub callHook' | wc -l          # 482
# unique literal hook names
grep -rhoE "callHook\(\s*['\"][^'\"]+['\"]" src --include='*.pm' --include='*.pl' | sed -E "s/.*['\"]([^'\"]+)['\"]/\1/" | sort -u | wc -l   # 341
ls src/Network/Receive/*.pm | wc -l   # 42
ls src/Network/Send/*.pm | wc -l      # 42
grep -cE '^our [$@%]' src/Globals.pm  # 257 exported package variables
```

Dynamic hook names built at runtime (for example `load_` and `pos_load_` prefixes) are not counted by these commands.

## 1. Process entry and main loop

- `openkore.pl` → `main::__start` (line 25); `parseArguments`, `selfCheck`, `shutdown` (lines 108–228). CONFIRMED.
- `src/functions.pl` `mainLoop` (line 55) is a state machine: STATE_LOAD_PLUGINS, STATE_LOAD_DATA_FILES, …, STATE_INITIALIZED. CONFIRMED.
- In STATE_INITIALIZED, `functions.pl:79` calls `Plugins::callHook('mainLoop_pre')` before `mainLoop_initialized()`, and `functions.pl:83` calls `mainLoop_post` after it. CONFIRMED.
- `mainLoop_initialized` (line 985) runs in this order: CONFIRMED
  1. `$net->checkConnection()` (line 990).
  2. `$net->serverRecv` (line 1000) → `$packetParser->process(...)` → `$net->clientSend` (lines 1005–1011).
  3. Client-side receive and `$messageSender->process` → `sendToServer` (lines 1014–1024).
  4. Poseidon reply handling (lines 1027–1048).
  5. AI block (line 1061): runs only when `$net->getState() == Network::IN_GAME && timeOut($timeout{ai}) && $net->serverAlive()`. It calls `AI::CoreLogic::iterate()` (line 1064) and then `AI::SlaveManager::iterate()` (line 1067).
  6. `$taskManager->iterate()` (line 1077), after the AI block.
  7. `$bus->iterate()` (line 1085) in part 3.
- `Interface::mainLoop` (`src/Interface.pm:72`) calls `$self->iterate()` (line 79) for the UI layer; `Interface::iterate` (line 91) is empty in the base class. CONFIRMED.

## 2. Global shared state

- `src/Globals.pm` exports 257 package variables (`our`), including 112 scalars. Core shared state includes `$char` (55), `$field` (460), `$net` (555), `$messageSender` (556), `$charServer` (557), `$conState` (558), `$quit` (576), `$taskManager` (616), `%config`, `%timeout`, `%timeout_ex`. CONFIRMED.
- `$taskManager` is created in `functions.pl:715`. CONFIRMED.
- Globals are read and written directly across `AI.pm`, `AI/CoreLogic.pm`, `Network/*`, `Actor.pm`, `Task/*`, `Commands.pm` and `Misc.pm`. This is the main architectural coupling in the codebase: most modules depend on package-level mutable state, not on passed-in context. CONFIRMED (by use-site presence).
- Consequence for RustKore: OpenKore's compatible behaviour depends on implicit global ordering. This is a risk to model, not a design to copy. Proposal only; design belongs to F05.

## 3. AI decision layer (AI queue, not the task system)

- `src/AI.pm` is package `AI`. It has a flat action queue (`action`, `args`, `dequeue`, `queue`, `clear`, `suspend`, `mapChanged`, `findAction`, `inQueue`, `isIdle`, `is`) at lines 98–210. CONFIRMED.
- AI modes `AI::OFF` (0), `AI::MANUAL` (1), `AI::AUTO` (2) are defined at `AI.pm:79–91`. `AI::state()` (line 98) changes them and fires `AI_state_change`. CONFIRMED.
- `AI.pm` helpers (e.g. `ai_route` at line 503, which delegates to `$char->route`) and `AI/Attack.pm`, `AI/Slave*.pm` consume the queue. CONFIRMED.
- `src/AI/CoreLogic.pm` `iterate` (line 50) runs prepare steps (`processWipeOldActors`, `processActorAvoid`, `processGetPlayerInfo`, `processMisc`, `processReAddMissingPortals`, `processPortalRecording`), then fires `AI_start`, returns if `AI::state() == AI::OFF()`, then runs the `process*` steps (skill use, take, equip, deal, party, dead, storage and cart, and others). CONFIRMED.
- `AI.pm` action queue and `CoreLogic::iterate` are the per-tick decision path. They are distinct from the task system below.

## 4. Task system (lifecycle, mutexes, priorities)

- `src/Task.pm` (413 lines): base class with states `INACTIVE` (0), `RUNNING` (1), `INTERRUPTED` (2), `STOPPED` (3), `DONE` (4) (lines 75–99), and priorities `LOW` 100, `NORMAL` 500, `HIGH` 1000, `USER` 5000 (lines 46–64). CONFIRMED.
- Task API: `new` (119), `getStatus` (198), `getError` (215), `getMutexes` (229), `getPriority` (238), `setMutexes` (326), `activate` (347), `interrupt` (364), `resume` (381), `stop` (399), `iterate` (409); `setDone` (297), `setStopped` (311), `setError` (279). CONFIRMED.
- Mutex list is owned by the task object and must not be modified outside it (`Task.pm` comments near line 221). CONFIRMED.
- `src/TaskManager.pm` (505 lines): `new` (34), `add` (101), `reschedule` (115), `checkValidity` (227), `iterate` (273), `stopAll` (317), `countTasksByName` (334), `deactivateTask` (462), `intersect` (430), `higherPriority` (448). CONFIRMED.
- `TaskManager::iterate` reschedules when `shouldReschedule` is set, calls `iterate` on each active, non-stopped task, then removes tasks that are `DONE` or `STOPPED` and removes their registered callbacks. CONFIRMED.
- Task creators (not exhaustive): `Actor.pm:613` (`Task::Timeout`), `Commands.pm` (lines 4406, 5498, 5637, 6744), `Network/Receive.pm:4795`, `AI/CoreLogic.pm:3984` (open shop). CONFIRMED.
- Concrete tasks in `src/Task/*.pm`: `Route` (`new` 102, `iterate` 219), `MapRoute` (`new` 88, `iterate` 155), `CalcMapRoute`, `Move`, `UseSkill`, `TalkNPC`, `Teleport`, `Chained`, `WithSubtask`, `Wait`, `Timeout`, `Function`, `FollowActor`, `SitStand`, `CheckPoints`, `ErrorReport`, `Testing`. CONFIRMED.

### Relationship between AI queue and tasks (CONFIRMED by call sites)
- The AI queue decides per tick via `CoreLogic::iterate`. Tasks run separately in `TaskManager::iterate` at `functions.pl:1077`, after the AI block. Both can act in the same loop iteration.
- Some AI processes start tasks (`CoreLogic.pm:3984`), and some tasks call back into the AI (`Task/Route.pm` and `AI.pm` `ai_route`). The two are coupled through globals and callbacks, not through a single engine.

## 5. Actors and world model

- `src/Actor.pm` (1004 lines) is the base class for actors. Subclasses are listed in its header: `Actor::Monster`, `Actor::Player`, `Actor::You`, `Actor::Item`, `Actor::Pet`, `Actor::Party`, `Actor::NPC`, `Actor::Portal`. CONFIRMED.
- `Actor::get` (118) and `Actor::getByName` (152) query the actor lists. `Actor.pm:613` schedules a `Task::Timeout`. CONFIRMED.
- How actors are created and removed (which packet handlers do it, and how identity is keyed) is NOT verified in this pass. Listed as a known limitation.

## 6. Networking and packet dispatch

- Transport: `src/Network/DirectConnection.pm`: `serverConnect` (134), `serverSend` (178), `serverRecv` (198), `serverDisconnect` (231), `clientSend` (292), `clientRecv` (307), `getState` (263), `setState` (267), `serverAlive` (102), `clientAlive` (282). CONFIRMED.
- Framing: `src/Network/MessageTokenizer.pm`: `add` (53), `readNext` (114), `slicePacket` (185), `getMessageID` (88). CONFIRMED.
- Dispatch: `src/Network/PacketParser.pm`:
  - `process` (408) loops over `$tokenizer->readNext`, calls `parse_pre` hooks, `willMangle`/`mangle`, then `parse`. CONFIRMED.
  - `parse` (237) looks up `$self->{packet_list}{$switch}` and warns on unknown switches. CONFIRMED.
  - `packet_list` is the per-parser handler table, keyed by switch ID. Which variant fills it for a given server is NOT verified in this pass.
- Receive-side variants: 42 files under `src/Network/Receive/` (`ServerType*`, `kRO`, `ROla`, `Sakray`, `Zero`, and `Distfiles`). `src/Network/Receive.pm` (13269 lines) contains the handler methods, including `parse` (656) and character list handling. CONFIRMED.
- Send-side variants: 42 files under `src/Network/Send/`, and `src/Network/Send.pm` (3684 lines). CONFIRMED.
- Proxy modes: `src/Network/XKore.pm`, `XKore2.pm`, `XKoreProxy.pm`, `ClientReceive.pm`. CONFIRMED (presence).
- The per-variant switch-ID tables (`packet_list` contents) were not enumerated. This is a known limitation.

## 7. Fields, routing and pathfinding

- `src/Field.pm` (943 lines): `new` (167), `loadFile` (553), `loadWeightMap` (657), `loadDistanceMap` (725), `loadByName` (810), `getCellInfo` (280), `isWalkable` (320), `getBlockWeight` (355), `closestWalkableSpot` (374), `checkLOS` (442), `canAttack` (462), `checkPathFree` (483), `canMove` (494). CONFIRMED.
- Field data files live in `fields/*.fld2.gz`. CONFIRMED.
- `src/Utils/PathFinding.pm` (163 lines) wraps the XS `PathFinding` module via `XSTools::bootModule("PathFinding")` (line 35). CONFIRMED.
- `src/Task/Route.pm` (990 lines) builds paths with `PathFinding` (`new PathFinding()` at line 955) and tracks route state (`getRoute` 890, `setMove` 774). CONFIRMED.
- `src/Task/MapRoute.pm` (1155 lines) and `src/Task/CalcMapRoute.pm` (1592 lines) handle map-level routing and portal use. CONFIRMED.

## 8. Configuration and data files

- `src/Settings.pm`: `MODINIT` (146), `parseArguments` (169), `parseInterfaceName` (282), `update_log_filenames` (327). CONFIRMED.
- `src/FileParsers.pm` (2213 lines) parses `control/`, `tables/`, and `fields/` files. Examples: `parseConfigFile` (486), `parseMonControl` (934), `parseShopControl` (737), `parsePortals` (972), `parseResponses` (1177), `parseRecvpackets` (1319), `parseSectionedFile` (1345), `writeDataFileIntact` (1849). CONFIRMED.
- `control/` contains files such as `config.txt`, `mon_control.txt`, `items_control.txt`, `shop.txt`, `responses.txt`, `timeouts.txt`, `routeweights.txt`. CONFIRMED.
- `src/Commands.pm` (`initHandlers` 55, `run` 883, `register` 954) dispatches console commands. CONFIRMED.

## 9. Plugins

- `src/Plugins.pm` (554 lines): `load`, `loadAll`, `unload`, `reload`, `register` (355), `addHook` (416), `delHook` (475), `callHook` (534), `hasHook` (549). CONFIRMED.
- 482 `callHook` call sites (excluding comments) and 341 unique literal hook names. CONFIRMED.
- Hook sites include `functions.pl` (`start`, `start2`, `start3`, `mainLoop_pre`, `mainLoop_post`, `packet_mapChange`, `initialized`), `Misc.pm` (`configModify`, `setTimeout`, `objectAdded`, `objectRemoved`, `changed_status`, item removal hooks, `ai_check_Aggressiveness`), and AI/Network modules. CONFIRMED.
- `plugins/` contains 29 entries. CONFIRMED.
- Hook arguments are passed as hashrefs or positional values; there is no declared hook schema. CONFIRMED.

## 10. Native XS routines

- Loader: `src/XSTools.pm` (`bootModule`, line 419). CONFIRMED.
- Modules booted via `XSTools::bootModule`: `FastUtils` (`src/FastUtils.pm:20`), `Translation` (`src/Translation.pm:33`), `Network::PaddedPackets` (`src/Network/PaddedPackets.pm:24`), `Utils::Benchmark` (`src/Utils/Benchmark.pm:62`), `Utils::Unix` (`src/Utils/Unix.pm:25`), `Utils::Win32` (`src/Utils/Win32.pm:23`), `PathFinding` (`src/Utils/PathFinding.pm:35`). CONFIRMED.
- XS sources under `src/auto/XSTools/`: `PathFinding/PathFinding.xs`, `misc/fastutils.xs`, `misc/misc.xs`, `PaddedPackets/PaddedPackets.xs`, `Translation/Translation.xs`, `unix/unix.xs`, `unix/consoleui-perl.xs`, `win32/wrapper.xs`, plus C sources in `utils/` (rijndael, aes-cfb, whirlpool) and `PaddedPackets/Algorithms/` (snefru, misty1, cast, safer, feal8, rmd128, and others). CONFIRMED.
- Licensing and provenance of the third-party cryptographic and hash sources (`utils/`, `PaddedPackets/Algorithms/`) must be reviewed under F02 before any reuse (D21, D37).

## 11. Interfaces

- `src/Interface.pm` (`loadInterface` 48, `mainLoop` 72, `iterate` 91, `query` 118). Implementations: `src/Interface/Console.pm`, `Socket.pm`, `Tk.pm`, `Vx.pm`, `Wx.pm`, `Win32.pm`. CONFIRMED.

## Cross-module dependency graph (CONFIRMED by call sites)

```
openkore.pl → functions.pl::mainLoop
  ├─ Plugins::callHook('mainLoop_pre')                  (functions.pl:79)
  ├─ mainLoop_initialized                               (functions.pl:985)
  │    ├─ $net (DirectConnection) ⇄ $packetParser (PacketParser → Receive variants)
  │    │        └─ handlers mutate Globals + Actor lists + Field
  │    ├─ $messageSender (Send variants) → $net
  │    ├─ AI::CoreLogic::iterate  (only if IN_GAME && serverAlive && timeout)
  │    │        └─ AI.pm action queue; may call $taskManager->add   (CoreLogic.pm:3984)
  │    ├─ $taskManager->iterate   (functions.pl:1077)
  │    │        └─ Task::* (Route, MapRoute, UseSkill, …) → PathFinding (XS), Field
  │    └─ $bus->iterate
  └─ Plugins::callHook('mainLoop_post')
Globals (%config, $char, $field, $net, $taskManager, %timeout, …) are read and written across all of the above.
Settings / FileParsers feed %config, control/tables/fields data into Globals.
Commands.pm and Interface/* call into Commands, Settings, and TaskManager.
```

This is a graph, not a linear pipeline. The AI and Task layers share state and both are called from `mainLoop_initialized`.

## Known limitations

- Per-variant switch-ID tables (`packet_list` contents for each Receive/Send variant) are not enumerated.
- Runtime-built hook names (e.g. `load_`, `pos_load_`) are not enumerated.
- `Receive.pm` handler-by-handler detail and actor creation/removal paths were not mapped; only the dispatch path is confirmed.
- Line numbers are valid only for SHA `e8aa14c1eecf4341434845d77ebb92a3f8777e3e`.
- Mapping of OpenKore modules to RustKore responsibilities is excluded; it belongs to F05 and needs approval.
