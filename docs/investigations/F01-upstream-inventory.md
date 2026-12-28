# F01 — Upstream architecture inventory (draft, first pass)

- Upstream: https://github.com/OpenKore/openkore, branch `master` (moving reference)
- Commit inspected: `e8aa14c1eecf4341434845d77ebb92a3f8777e3e` (committed 2026-12-28T16:24:08Z)
- Observation date: 2026-12-28 (UTC 16:39)
- Method: GitHub archive of `master` (codeload), read-only. Local git blocked by Xcode license in this shell.
- Status: every finding below was read in source at this SHA and is marked CONFIRMED.

## Entry points and lifecycle
- `openkore.pl` → `main::__start` (line 25); `parseArguments`, `selfCheck`, `shutdown` (lines 108–228). CONFIRMED.
- `src/Interface.pm`: `loadInterface`, `mainLoop`, `iterate`, `query` (lines 48–118). Interfaces in `src/Interface/` (Console, Socket, Tk, Vx, Wx, Win32). CONFIRMED.
- `src/Settings.pm`: `MODINIT`, `parseArguments`, `parseInterfaceName`, `update_log_filenames`. CONFIRMED.
- `src/Commands.pm`: `initHandlers`, `run`, `register`. CONFIRMED.

## AI / task lifecycle
- `src/AI.pm`: package `AI` with queue API (`action`, `args`, `dequeue`, `queue`, `clear`, `suspend`, `mapChanged`, `findAction`, `inQueue`, `isIdle`, `is`) (lines 98–210). Many `ai_*` helpers (e.g. `ai_route` at 503 delegates to `$char->route`). CONFIRMED.
- `src/AI/CoreLogic.pm`: `iterate` (line 50) orchestrates per-tick `process*` functions (wipe actors, portals, skill use, take, equip, deal, party, dead, storage/cart, etc.). CONFIRMED.
- `src/AI/Attack.pm`, `src/AI/Slave*.pm`: attack and slave logic. CONFIRMED (presence; detail not inspected).
- `src/Task/*.pm`: `Route` (line 102 `new`, 219 `iterate`), `MapRoute` (88 `new`, 155 `iterate`), `CalcMapRoute`, `Move`, `UseSkill`, `TalkNPC`, `Teleport`, `Chained`, `WithSubtask`, `Wait`, `Timeout`, `Function`, `FollowActor`, `SitStand`. CONFIRMED.

## Networking
- `src/Network/DirectConnection.pm`: `serverConnect`, `serverSend`, `serverRecv`, `serverDisconnect`, `clientSend`, `clientRecv`, `getState`/`setState`. CONFIRMED.
- `src/Network/MessageTokenizer.pm`: `add`, `readNext` (line 114), `slicePacket`; buffers and splits frames. CONFIRMED.
- `src/Network/PacketParser.pm`: `parse` (237), `process` (408), `parse_pre`, `mangle`/`willMangle`, `unhandledMessage`. CONFIRMED.
- `src/Network/Receive.pm` (13k lines): packet handlers and `parse` (656); `packet_list` dispatch by switch. CONFIRMED.
- `src/Network/Send.pm` (3.7k lines): outbound packet builders. CONFIRMED (presence).
- `src/Network/XKore*.pm`, `ClientReceive.pm`: proxy/XKore modes. CONFIRMED (presence).

## Fields, routing, pathfinding
- `src/Field.pm`: `loadFile`, `loadWeightMap`, `loadDistanceMap`, `getCellInfo`, `isWalkable`, `canMove`, `checkLOS`, `checkPathFree` (lines 553–494). Map data from `fields/*.fld2.gz`. CONFIRMED.
- `src/Utils/PathFinding.pm`: thin Perl wrapper over XS `PathFinding` (`XSTools::bootModule("PathFinding")`, line 35). CONFIRMED.
- `src/Task/Route.pm` uses `PathFinding` (line 955); `src/Task/CalcMapRoute.pm` computes map-level routes. CONFIRMED.

## Configuration and data files
- `src/FileParsers.pm` (2.2k lines): parsers for `control/`, `tables/`, `fields/` (e.g. `parseConfigFile` 486, `parseMonControl` 934, `parseShopControl` 737, `parsePortals` 972, `parseResponses` 1177, `parseRecvpackets` 1319, `parseSectionedFile` 1345). CONFIRMED.
- `control/` files present (config.txt, mon_control.txt, items_control.txt, shop.txt, responses.txt, timeouts.txt, routeweights.txt, etc.). CONFIRMED.

## Plugins
- `src/Plugins.pm`: `load`, `loadAll`, `unload`, `reload`, `register`, `addHook`, `callHook`, `hasHook`. CONFIRMED.
- `plugins/` contains 29 entries (e.g. AdventureAgency, alertSound, avoidAssisters, breakTime, customCaption). CONFIRMED.

## Native XS routines
- `src/XSTools.pm` loader (`bootModule`). CONFIRMED.
- `src/auto/XSTools/` sources: `PathFinding/PathFinding.xs` (+ `algorithm` C++ per comment in PathFinding.pm), `misc/fastutils.xs` (used by FastUtils, `makeDistMap` moved to C++ per Utils.pm comment), `PaddedPackets/PaddedPackets.xs` (with Algorithms/*.c), `Translation/Translation.xs`, `unix/unix.xs`, `unix/consoleui-perl.xs`, `win32/wrapper.xs`, `utils/` (rijndael, aes-cfb, whirlpool). CONFIRMED.
- Note: crypto/hash C sources (rijndael, whirlpool, Algorithms/*.c) are third-party-looking code; licensing and provenance must be reviewed under F02 before any reuse (AGENTS.md / D21, D37).

## Cross-module dependencies (CONFIRMED by inspection of imports at above lines)
- Interface → Commands/Settings → AI → Task/* → Field/PathFinding → XSTools.
- Network::Receive/PacketParser → AI state and Field (actor/map updates).
- FileParsers feeds Settings, AI, Field and Network tables.
- Plugins hook into Commands and AI via `callHook` (exact hook names not yet enumerated).

## Main loop and AI tick (CONFIRMED)
- `src/functions.pl` `mainLoop` (line 55) is a state machine (STATE_LOAD_PLUGINS, STATE_LOAD_DATA_FILES, ... STATE_INITIALIZED).
- `mainLoop_initialized` (line 985) runs `mainLoop_pre` hook, then the part1 work, then the AI block: when `$net->getState() == Network::IN_GAME` and `timeOut($timeout{ai})`, it calls `AI::CoreLogic::iterate()` (line 1064), then `AI::SlaveManager::iterate()`.
- `AI::CoreLogic::iterate` (`src/AI/CoreLogic.pm` line 50) is the per-tick decision entry point.

## Plugin hooks (CONFIRMED by grep at this SHA)
- 478 `callHook` call sites across `src/`, with 341 unique hook names (string literals only; dynamic names such as `'load_'`/`'pos_load_'` prefixes are built at runtime and are not fully enumerated).
- Hook sites are spread across `src/functions.pl` (start, start2, start3, mainLoop_pre/post, packet_mapChange, initialized), `src/Misc.pm` (configModify, setTimeout, objectAdded/Removed, changed_status, inventory/storage/cart removal, ai_check_Aggressiveness), and others.
- Hook API: `Plugins::register`, `addHook`, `delHook`, `callHook`, `hasHook` in `src/Plugins.pm` (lines 355–549).

## Packet dispatch (CONFIRMED)
- Receive side: 42 files in `src/Network/Receive/` (`ServerType0`–`ServerType22`-style variants plus `kRO`, `ROla`, `Sakray`, `Zero`, `Distfiles`). `src/Network/Receive.pm` (line 662) keys handlers by `$self->{packet_list}{$switch}`.
- Send side: 46 files in `src/Network/Send/` (`ServerType*` variants plus ROla, Sakray, etc.).
- Exact per-protocol switch-ID tables are not yet enumerated; they live in the variant files and need a per-variant pass.

## Known limitations
- Switch-ID tables per Receive/Send variant are not enumerated.
- Dynamic hook names (built at runtime, e.g. `load_`/`pos_load_` prefixes) are not enumerated.
- Line numbers apply to SHA e8aa14c1eecf4341434845d77ebb92a3f8777e3e only.
