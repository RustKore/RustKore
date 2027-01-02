# F01 — Upstream architecture inventory

Task: F01 — Upstream architecture inventory (`bbb517c4-2756-4539-9bd9-947e9f892e29`).

## Reference and method

- Upstream: https://github.com/OpenKore/openkore, branch `master` (moving reference, not a pin).
- Snapshot inspected: `e8aa14c1eecf4341434845d77ebb92a3f8777e3e` (committed 2026-12-28T16:24:08Z). All code references below are at this snapshot. The upstream `master` head observed later is not used.
- Observation date: 2026-12-28 (UTC) for the archive; the revision was done 2026-12-31.
- Method: read-only GitHub codeload archive of the snapshot, inspected with `grep -n` and `sed -n`. No upstream code is imported. Static analysis only; OpenKore was not run and no server was contacted.
- Labels: **CONFIRMED** = read at this snapshot. **NOT VERIFIED** = named but not traced in this pass.
- Line numbers apply only to this snapshot.

### Reproducible counts (run from the archive root)

```bash
# callHook textual occurrences, excluding comment lines (textual, not executed calls)
grep -rn "callHook" src --include='*.pm' --include='*.pl' | grep -v ':[0-9]*:\s*#' | grep -v 'sub callHook' | wc -l          # 482
# unique literal hook names
grep -rhoE "callHook\(\s*['\"][^'\"]+['\"]" src --include='*.pm' --include='*.pl' | sed -E "s/.*['\"]([^'\"]+)['\"]/\1/" | sort -u | wc -l   # 341
ls src/Network/Receive/*.pm | wc -l   # 42
ls src/Network/Send/*.pm | wc -l      # 42
grep -cE '^our [$@%]' src/Globals.pm  # 257 exported package variables
grep -rn "XSTools::bootModule(" src --include='*.pm' | grep -v '^src/XSTools.pm' | wc -l   # 10 booted modules
find src/auto/XSTools -name '*.xs' | wc -l   # 12
```

Counts of textual occurrences are not counts of executed calls. Hooks with names built at run time (for example `load_`, `pos_load_`, `AI_pre/manual`) are not counted by these commands, and the number of times a hook actually fires depends on runtime state. Executed-call counts were not measured.

## 1. Process entry and main loop

- `openkore.pl` → `main::__start` (line 25); `parseArguments`, `selfCheck`, `shutdown` (lines 108–228). CONFIRMED.
- `src/Interface.pm` `mainLoop` (line 72) is the outer loop: `while (!$quit)` → `usleep($config{sleepTime} || 10000)` → `$self->iterate()` → `main::mainLoop()` (lines 72–83). The default `sleepTime` is `10000` µs (`control/config.txt:417`). CONFIRMED.
- `src/functions.pl` `mainLoop` (line 55) is a state machine (STATE_LOAD_PLUGINS, STATE_LOAD_DATA_FILES, …, STATE_INITIALIZED). CONFIRMED.
- In STATE_INITIALIZED, `functions.pl:79` calls `Plugins::callHook('mainLoop_pre')` before `mainLoop_initialized()`, and `functions.pl:83` calls `mainLoop_post` after it. CONFIRMED.
- `mainLoop_initialized` (line 985) runs in this order: CONFIRMED
  1. `$net->checkConnection()` (line 990).
  2. `$net->serverRecv` (line 1000) → `$packetParser->process(...)` → `$net->clientSend` (lines 1005–1011).
  3. Client-side receive and `$messageSender->process` → `sendToServer` (lines 1014–1024).
  4. Poseidon reply handling (lines 1027–1048).
  5. AI block (line 1061): runs only when `$net->getState() == Network::IN_GAME && timeOut($timeout{ai}) && $net->serverAlive()`. It calls `AI::CoreLogic::iterate()` (line 1064) and then `AI::SlaveManager::iterate()` (line 1067).
  6. `$taskManager->iterate()` (line 1077), after the AI block. This is the only call site of `TaskManager::iterate` found. CONFIRMED.
  7. `$bus->iterate()` (line 1085) in part 3.
- `Interface::iterate` (`src/Interface.pm:91`) is empty in the base class. CONFIRMED.
- `$timeout{ai}` default is `ai 1` in `control/timeouts.txt:30`. CONFIRMED.

## 2. Global shared state

- `src/Globals.pm` exports 257 package variables (`our`), including 112 scalars. Core shared state includes `$char` (55), `$field` (460), `$net` (555), `$messageSender` (556), `$charServer` (557), `$conState` (558), `$quit` (576), `$taskManager` (616), `%config`, `%timeout`, `%timeout_ex`, `%rpackets` (157). CONFIRMED.
- `$taskManager` is created in `functions.pl:715`. CONFIRMED.
- Globals are read and written directly across `AI.pm`, `AI/CoreLogic.pm`, `Network/*`, `Actor.pm`, `Task/*`, `Commands.pm` and `Misc.pm`. This is the main coupling in the codebase: many modules depend on package-level mutable state rather than passed context. CONFIRMED (by use-site presence).
- Consequence for RustKore: OpenKore's behaviour depends on implicit global ordering. This is a risk to model, not a design to copy. Design belongs to F05.

## 3. Task execution: two mechanisms

OpenKore has two distinct ways that a task object runs. They share the `Task` base class, but only one of them goes through `TaskManager`.

### 3.1 Direct path: AI sequence owned by the actor

- The AI sequence is a stack of `(action, args)` pairs. `AI::queue` does `unshift(@ai_seq, $action)` and `unshift @ai_seq_args`; `AI::dequeue` does `shift` on both arrays; `AI::action($i)` and `AI::args($i)` read index `$i`, default 0 (`src/AI.pm:113–135`). CONFIRMED.
- Ordering semantics: the head (index 0) is the most recently queued entry. Pushing a new entry puts it in front, so it runs before older entries. The sequence behaves like a LIFO stack with index 0 as the current action. CONFIRMED.
- Actor-owned sequences: `Actor::You` uses `@AI::ai_seq` and `@AI::ai_seq_args`; other actors use `slave_ai_seq` and `slave_ai_seq_args` (`src/Actor.pm:909–955`). CONFIRMED.
- Navigation entry: `Actor::route` (`src/Actor.pm:838`) creates `Task::MapRoute` when a map is given and `Task::Route` otherwise, copies arguments into the task, and calls `$self->queue('route', $task)` (`Actor.pm` near line 866). CONFIRMED.
- Per-tick execution: `CoreLogic::iterate` calls `$char->processTask('route', onError => ...)` at `CoreLogic.pm:118`, and other sequences through `processTask` at lines 94 (`NPC`), 104–106 (`sitting`, `standing`, `teleport`) and 129 (`move`). CONFIRMED.
- `Actor::processTask` (`src/Actor.pm:909`): if the head action equals the name, it activates an inactive task, calls `$task->iterate()`, and on `Task::DONE` removes that sequence entry by name (not blindly by position) and calls `onSuccess` or `onError`. CONFIRMED.
- Stuck-route note: the comment in `processTask` says that `Route` can push a new AI sequence entry just before finishing when it is stuck, so the removal must not assume the top entry is still the same. This is a comment in the code; the push call was not located in `Task/Route.pm` in this pass. NOT VERIFIED for the mechanism itself.
- Subtasks: `Task::WithSubtask::setSubtask` (`src/Task/WithSubtask.pm:176–203`) requires that no subtask is set, activates the subtask and, when `ST_manageMutexes` is set, mirrors the subtask's mutexes onto the parent through `onMutexesChanged`. CONFIRMED.
- `Task::MapRoute` and `Task::Route` both use `WithSubtask` (`src/Task/MapRoute.pm:27`, `src/Task/Route.pm:28`). MapRoute computes the map-level path (`CalcMapRoute` and portal steps) and hands the local segments to `Route`/`Move` as subtasks. The exact subtask-creation call sites in `MapRoute.pm` were not enumerated. PARTIALLY VERIFIED.
- `Task::Move` (`src/Task/Move.pm`) uses retry and giveup timers. The shipped configuration sets `ai_move_retry 0.4` and `ai_move_giveup 1.2` (`control/timeouts.txt:33–34`). The constructor (lines 88–90) chains Perl's `||`, so it takes the first **true** value, not the first defined one, in this order: explicit task argument (`retryTime` / `giveupTime`), then `$timeout{ai_move_retry|ai_move_giveup}{timeout}`, then the fallback 0.5 s / 3 s. `undef`, numeric `0`, the string `"0"` and the empty string are false, so a zero argument or a configured `0` is skipped and the next source applies. `parseTimeouts` (`src/FileParsers.pm:1528`) stores file values as strings, so a configured `0.0` is a true string and is kept. `iterate` is at line 130. CONFIRMED.

### 3.2 Registered path: TaskManager arbitration

- `TaskManager` (`src/TaskManager.pm`, 505 lines) keeps inactive, active and gray task lists and per-mutex state. `add` (line 101) places an inactive task in the inactive list, indexes it by name, sets `shouldReschedule`, and registers `onMutexesChanged` and `onStop` callbacks. CONFIRMED.
- `reschedule` (line 115) decides which tasks run. It first deactivates gray tasks whose mutexes conflict with active mutexes. It then walks the inactive set in its stored order (`Utils::Set::add` appends, `src/Utils/Set.pm:90`), not sorted by priority. A task with no conflict is activated; a conflicting task takes the mutexes only if its priority is strictly higher than that of every current owner (`higherPriority`, `TaskManager.pm:448`). The source comments say this is a heuristic, not an optimal assignment. CONFIRMED.
- Priorities: `LOW` 100, `NORMAL` 500, `HIGH` 1000, `USER` 5000 (`src/Task.pm:46–64`). Task states: `INACTIVE` 0, `RUNNING` 1, `INTERRUPTED` 2, `STOPPED` 3, `DONE` 4 (`Task.pm:75–99`). CONFIRMED.
- `TaskManager::iterate` (line 273) runs once per main-loop cycle at `functions.pl:1077`. It reschedules when flagged, calls `iterate` on every active task that is not `STOPPED`, then removes `DONE` and `STOPPED` tasks and their callbacks. CONFIRMED.
- Registered task creators found: `Actor.pm:613` (`Task::Timeout`), `Commands.pm` (lines 4406, 5498, 5637, 6744), `Network/Receive.pm:4795`, and `AI/CoreLogic.pm:3984` (open shop). CONFIRMED (presence).

### 3.3 Where each path applies

- Navigation objectives (`Actor::route` → `route` sequence) use path 3.1. They are not registered in `TaskManager` by that call. CONFIRMED.
- Tasks added with `$taskManager->add` use path 3.2. CONFIRMED.
- Priority and mutex arbitration applies only in path 3.2. Path 3.1 orders work by the AI sequence, not by the priority table. Mutexes still exist on the task objects, but conflicts between two sequences are not arbitrated by `TaskManager`. CONFIRMED by the code paths above; the absence of a cross-path arbiter is an inference from those paths and is marked as such.

### 3.4 Flow: navigation objective

```
Commands / AI decision
  → Actor::route(map, x, y)                                  (Actor.pm:838)
    → new Task::MapRoute or Task::Route                       (MapRoute.pm:88, Route.pm:102)
    → queue('route', task)  → unshift on @ai_seq              (AI.pm:128–132)
per main-loop cycle:
  mainLoop_initialized → AI::CoreLogic::iterate (if IN_GAME, serverAlive, $timeout{ai})
    → processTask('route')  (CoreLogic.pm:118)
      → Task::iterate()  → WithSubtask::setSubtask(segment)
          → Task::Route / Task::Move → PathFinding (XS) and Field
      → on DONE: remove the 'route' entry by name; call onSuccess / onError
```

## 4. Packet framing, selection and dispatch

### 4.1 Tables loaded

- `src/functions.pl:242–244` registers `recvpackets.txt` with the loader `parseRecvpackets` into `%rpackets`. The file name comes from `Settings::getRecvPacketsFilename()` (`src/Settings.pm:880`, default `recvpackets.txt`). CONFIRMED.
- **Per-server override (CONFIRMED).** `servers.txt` is registered first (`functions.pl:237–240`), and its `onLoaded` handler `processServerSettings` (`functions.pl:633`, called from `Settings.pm:641–643`) runs before `recvpackets` is loaded. For the selected master server it adds the `addTableFolders` folders when set (`functions.pl:681–682`) and passes a non-empty `recvpackets` option to `Settings::setRecvPacketsName` (`functions.pl:686`, `Settings.pm:883`), which renames the registered table file. `recvpackets.txt` is therefore the default name, not the only possible one.
- `parseRecvpackets` (`src/FileParsers.pm:1319`) reads whitespace-separated lines: packet ID, `length`, `minLength`, `repeat`, and an optional `function` name. It fills `$r_hash->{$id}{length}`, `minLength`, `repeat` and `function`. Lines starting with `#` are skipped. CONFIRMED.
- **Key format (CONFIRMED).** Shipped tables use unprefixed four-character hexadecimal IDs, for example `tables/idRO/recvpackets.txt` lines `0437 7`, `035F 5` (1576 lines in that file). `parseRecvpackets` only converts IDs matching `^0x[0-9a-f]+$` to decimal (`s/^(0x[0-9a-f]+)$/hex $1/e`); unprefixed IDs stay as strings. So the table keys are strings, not integers, and a `0x`-prefixed token would become a decimal integer key. Treating a key as decimal would select the wrong packet.
- `MessageTokenizer::getMessageID` (`src/Network/MessageTokenizer.pm:88–90`) returns `uc join '', unpack '@1H2 @0H2', $_[0]`, that is, the uppercase hex of bytes 1 and 0 of the message, which is the little-endian 16-bit ID written big-endian. For a message starting with bytes `73 00` it returns `0073`. The lookup key is therefore a four-character uppercase hex string matching the table's convention. CONFIRMED.
- `finalInitialization` (`src/functions.pl:703–704`) creates `$incomingMessages` and `$outgoingClientMessages` as `Network::MessageTokenizer` objects over `\%rpackets`. CONFIRMED.

### 4.2 Framing (message boundaries)

- `Network::MessageTokenizer::readNext` (`src/Network/MessageTokenizer.pm:114`) works on the connection's buffer. It returns `undef` when fewer than 2 bytes are buffered (line 118), reads the 2-byte switch with `getMessageID`, and reads `$size = $rpackets->{$switch}{length}` (lines 119–126). CONFIRMED.
- Branches, in order (CONFIRMED):
  1. **Account-ID echo** (`$nextMessageMightBeAccountID` set, line 131): needs 4 buffered bytes. If the first 4 bytes equal the account ID, they are consumed and the type is `ACCOUNT_ID`; otherwise the function recurses (line 145–146). With fewer than 4 bytes it returns `undef` and leaves the buffer untouched (line 150–151).
  2. **Static length** (`$size > 1`, line 154): if the buffer holds at least `$size` bytes, the message is cut, typed `KNOWN_MESSAGE`. If not, it returns `undef` and the buffer is not consumed. This is an incomplete packet, not an unknown one.
  3. **Variable length** (`$size == 0` or `$size == -1`, the old-Kore and packet-extractor-v3 conventions): needs 4 buffered bytes to read the 16-bit size at offset 2 (`unpack("v", substr($$buffer, 2, 2))`). If the buffer holds that many bytes, the message is cut and typed `KNOWN_MESSAGE`. Otherwise it returns `undef` without consuming (line 197 area).
  4. **Unsupported length** (`else`, line 176): taken when `$size` is undefined (switch not in `%rpackets`) or when `$size` is `1` or another value not covered above. It consumes the entire remaining buffer (`$result = $$buffer; $self->{buffer} = ''`) and types it `UNKNOWN_MESSAGE` (lines 177–179). CONFIRMED.
- Consequence: a known packet split across TCP reads is held until complete (branches 2 and 3). `UNKNOWN_MESSAGE` only applies to branch 4, which discards the whole buffer. The framing layer therefore does not skip an unknown packet with a trusted length; it drops the buffer. PARTIALLY VERIFIED for the consequences in the upstream callers.
- Framing does not depend on handlers: the boundary is decided from `%rpackets` alone, and the lookup key comes from `getMessageID` as described in section 4.1.

### 4.3 Protocol class selection by serverType

- `DirectConnection::checkConnection` (`src/Network/DirectConnection.pm:336`) creates the parser and sender when connecting: `Network::Receive->create($wrapper, $masterServer->{serverType})` and `Network::Send->create(...)` (lines 356–357). CONFIRMED.
- `PacketParser::create` (`src/Network/PacketParser.pm:128–157`) calls `Settings::parseServerType($serverType)` to obtain `(mode, type, param)`, builds the class name `Network::Receive::<type>` (with optional `param` suffix), loads it with `eval("use $class;")`, instantiates it with `->new`, and sets `hook_prefix`, `net` and `serverType`. CONFIRMED.
- `Settings::parseServerType` (`src/Settings.pm:356`) defaults to `ServerType0` when the value is empty. CONFIRMED.
- Representative variant used below: `Network::Receive::ServerType0` (`src/Network/Receive/ServerType0.pm`), a subclass of `Network::Receive` (`use base qw(Network::Receive)`, line 17). CONFIRMED.
- How the subclass fills `packet_list` (its per-switch handler table) was not traced in this pass. NOT VERIFIED.

### 4.4 Parser and handlers

- `PacketParser::new` (`PacketParser.pm:106–118`) initializes `packet_list`, `packet_lut` and `bytesProcessed`. CONFIRMED.
- `PacketParser::process` (`PacketParser.pm:408`) loops over `$tokenizer->readNext(\$type)`. For `KNOWN_MESSAGE` it calls `getMessageID`, runs `parse_pre` (`PacketParser.pm:428`; debug output and the plugin hook `parseMsg/pre` for received packets), evaluates `willMangle`, and calls `parse`. When `willMangle` is true and `parse` returned arguments, `mangle` runs afterwards. CONFIRMED.
- `PacketParser::parse` (`PacketParser.pm:237`) looks up `$self->{packet_list}{$switch}`. With no entry it logs an unknown-switch warning (unless the switch is excluded) and returns undef; no handler and no per-packet hook runs. With an entry it unpacks the fields (`pack` format and variable names) and, if the parser defines `parse_<name>`, calls it. CONFIRMED.
- **`parse` itself dispatches the handler** (`PacketParser.pm:279–302`). If the handler container has a method `<name>`, the order is: hook `packet_pre/<name>`, then the method unless a `packet_pre` hook set `return`, then hook `packet/<name>`. If it has no such method, `unhandledMessage` is called and `packet/<name>` still fires. `packet/<name>` also fires when the handler was suppressed. For parsers whose `hook_prefix` is not `Network::Receive`, both hook names carry that prefix. CONFIRMED.
- `Network::Receive::parse` (`src/Network/Receive.pm:656`) is only a wrapper: it calls `SUPER::parse` and, under `debugPacket_received == 3`, prints the decoded fields of included switches. In the main loop `$packetParser` is passed as the handler container too (`process($incomingMessages, $packetParser)`), so handlers are methods of the `Network::Receive` variant and update game state. CONFIRMED.

### 4.5 Representative flow: packet → state

```
socket bytes (DirectConnection::serverRecv)
  → $incomingMessages (MessageTokenizer over %rpackets)        functions.pl:703 / MessageTokenizer.pm:114
      boundary from length / 16-bit size                       (framing only, no handler)
  → $packetParser->process                                     PacketParser.pm:408
      → parse_pre (hook parseMsg/pre)                          PacketParser.pm:428
      → $packetParser->parse                                   Receive.pm:656 → PacketParser.pm:237
          → packet_list{switch} → decode fields, parse_<name>
          → hook packet_pre/<name>                             PacketParser.pm:285
          → handler <name>, unless packet_pre set return       PacketParser.pm:293
              → world state: Globals, ActorList, Field, $char
          → hook packet/<name>                                 PacketParser.pm:302
```

## 5. AI modes and where they condition execution

- `AI::OFF` 0, `AI::MANUAL` 1, `AI::AUTO` 2 (`src/AI.pm:79–91`). `AI::state()` changes them and fires `AI_state_change`. CONFIRMED.
- `CoreLogic::iterate` (`src/AI/CoreLogic.pm:50`) runs the prepare steps first: `processWipeOldActors`, `processActorAvoid`, `processGetPlayerInfo`, `processMisc`, `processReAddMissingPortals`, `processPortalRecording`. It then fires `AI_start` (line 71). CONFIRMED.
- `return if AI::state() == AI::OFF()` (line 74). So with OFF, the decision steps below this line do not run, but the prepare steps above it run. CONFIRMED.
- The manual section starts after line 74 (`##### MANUAL AI STARTS HERE #####`, around line 81). `processClientSuspend()` can return early from it (line 95 area). CONFIRMED.
- Steps gated by `AUTO` (CONFIRMED): `processSitAuto` (line 114), `processAutoAttack` (line 115), the autopilot section that returns unless `AI::state() == AI::AUTO()` (line 150), and the escape branch (line 826).
- Steps called in both `MANUAL` and `AUTO`, with no `AI::state()` check at the call site (`CoreLogic.pm`): `processLook` (93), `processTask('NPC')` (94), `processEquip` (97), `processDrop` (98), `processTask` for `sitting`, `standing`, `teleport` (104–106), `AI::Attack::process` (108), `processSkillUse` (112), `processAutoCommandUse` (113), `processTask('route')` (118), `processTake` (128), `processTask('move')` (129), `processAutoItemUse` (135), `processAutoSkillUse` (138) and `processFeed` (141). `processEscapeUnknownMaps` (99) is also called, but its body requires `AUTO`. Each step keeps its own conditions (queue content, configuration, timers), so being called does not mean it acts. The bodies of these `CoreLogic` functions were checked for `AI::state()`, not their callees; in `AI/Attack.pm` the only check gates looting after a kill (line 474). CONFIRMED.
- Turning AI off stops the steps after line 74, but it does not by itself stop `TaskManager` tasks, which run in `functions.pl:1077` whatever the AI state. CONFIRMED.
- `TaskManager::iterate` does not read `AI::state()`. CONFIRMED by its body.

## 6. Actors and the world-state path

- `src/Actor.pm` (1004 lines) is the base class for actors. Subclasses are listed in its header: `Actor::Monster`, `Actor::Player`, `Actor::You`, `Actor::Item`, `Actor::Pet`, `Actor::Party`, `Actor::NPC`, `Actor::Portal`. CONFIRMED.
- Collections are `ActorList` objects. `ActorList::add` (`src/ActorList.pm:94`) checks the actor type and indexes the actor by ID. CONFIRMED.

### 6.1 Example lifecycle of a monster

1. **Reception.** A message for an actor reaches `Network::Receive`. `actor_display` (`src/Network/Receive.pm:1964`) is the handler that shows an actor. The packet-to-handler mapping was confirmed by `PacketParser::parse` (section 4.4). CONFIRMED.
2. **Identification or creation.** Inside `actor_display`, the actor is looked up by ID in the actor lists and created when absent. The exact branch lines were not re-verified in this pass. PARTIALLY VERIFIED.
3. **Registration.** The new actor is added to the monster collection with `ActorList::add` (`ActorList.pm:94`). CONFIRMED for `add`; the call site inside `actor_display` is NOT VERIFIED line by line.
4. **State update.** Later packets update fields such as position and HP on the same object. The update handlers were not enumerated. NOT VERIFIED.
5. **Removal or disappearance.** `actor_died_or_disappeared` (`Receive.pm:2524`) handles death, disappearance and teleport, as the handler name implies. The branch structure was not traced. PARTIALLY VERIFIED.

### 6.2 Map change

- `map_change` (`Receive.pm:7692`, same map server) and `map_changed` (`Receive.pm:7762`, transfer to another map server) both set the character position, call `main::initMapChangeVars` (7723, 7797), mark every AI sequence entry as map-changed through `ai_setMapChanged` (`AI.pm:517`) and fire the hook `Network::Receive::map_changed` (7753, 7873). `Task::MapRoute`, `Route`, `Move`, `TalkNPC` and `UseSkill` subscribe to that hook. CONFIRMED.
- `initMapChangeVars` (`functions.pl:819`) clears the actor lists (`functions.pl:896–903`) and removes `attack` and `move` from the AI sequence (`functions.pl:922`); `route` is not in that call. CONFIRMED.
- Exception: `map_change` clears the whole AI queue, `route` included, when `$ai_v{temp}{clear_aiQueue}` is set (`Receive.pm:7718–7721`). Teleport paths in `AI/CoreLogic.pm` set it (for example lines 906 and 3820). `map_changed` does not check it. CONFIRMED.
- **A map change does not by itself cancel a `MapRoute`.** `MapRoute::mapChanged` (`MapRoute.pm:1117`) records the event. Once no subtask is running, `iterate` drops the first step of the stored solution when the current field differs from that step's map, or when a map change was recorded and either no teleport is pending or the same-map portal destination was reached (`MapRoute.pm:192–207`), and continues with the next step; an empty solution ends the task (`MapRoute.pm:188–189`). Whether an unexpected destination map is detected elsewhere is NOT VERIFIED. The branch itself is CONFIRMED.
- `Route` (`Route.pm:231–247`): if the current map differs from the destination map of this segment, the task is set done. On a map change within the same map it resets and recalculates the route, unless `stopWhenMapChanged` is set (by `MapRoute` for a same-map portal step, `MapRoute.pm:805`), in which case the segment is set done. `MapRoute` also advances past a same-map portal step when the stale `Route` subtask fails with `STUCK` or `CANNOT_CALCULATE_ROUTE` (`MapRoute.pm:1062–1078`). CONFIRMED.
- How actors are matched again after the lists are cleared was not traced. NOT VERIFIED.

## 7. Timing and recovery

Four distinct clocks. They are not the same and should not be compared directly.

| Mechanism | Where | Value / rule |
|---|---|---|
| Main-loop cycle | `Interface::mainLoop` (`Interface.pm:72`) | `usleep($config{sleepTime} || 10000)` per cycle, default 10 ms (`control/config.txt:417`), plus work time |
| AI evaluation | `functions.pl:1061` | runs when `timeOut($timeout{ai})` (`control/timeouts.txt:30`, `ai 1`), `IN_GAME` and `serverAlive` |
| Task iteration | `functions.pl:1077` | every cycle for each active task, regardless of AI evaluation timeout |
| Operation timeouts | per task, e.g. `Task::Move` (`Move.pm:88–90`) | shipped config `ai_move_retry` 0.4 s (resend interval), `ai_move_giveup` 1.2 s (give up); constructor fallbacks 0.5 s / 3 s used when both the argument and the config value are false in Perl (unset, empty or zero; see §3.1) |

- Resend and completion: `Task::Move::iterate` (`Move.pm:130`) resends the move on each retry tick, and sets an error after the giveup time (`TOO_LONG`). CONFIRMED.
- Completion predicate (`Move.pm:146–147`): the task is done when `$actor->{time_move} > $self->{start_time}` and `$actor->{pos_to}` equals the requested `(x, y)`. `pos_to` is the destination the server reported, so this is movement acknowledgement toward the target, not confirmed arrival at the target. Arrival is not confirmed by this predicate. CONFIRMED. A map change (`mapChanged`) also ends the move: the branch before this predicate calls `setDone()` with no error (`Move.pm:141–144`), so `DONE` alone does not mean the destination was acknowledged. CONFIRMED.
- Disconnection and recovery: `DirectConnection::checkConnection` (`DirectConnection.pm:336`) handles the NOT_CONNECTED state, connect retries through `$timeout_ex{'master'}`, and clears `$incomingMessages` before reconnecting (lines 336–362). The full state machine (in-game disconnect, reconnect, character re-selection) was not traced. PARTIALLY VERIFIED.
- No benchmarks were run for this section. The values above are the shipped configuration or constructor fallbacks, not measurements.

## 8. Fields, routing and pathfinding

- `src/Field.pm` (943 lines): `new` (167), `loadFile` (553), `loadWeightMap` (657), `loadDistanceMap` (725), `loadByName` (810), `getCellInfo` (280), `isWalkable` (320), `getBlockWeight` (355), `closestWalkableSpot` (374), `checkLOS` (442), `canAttack` (462), `checkPathFree` (483), `canMove` (494). CONFIRMED.
- Field data files live in `fields/*.fld2.gz`. CONFIRMED.
- `src/Utils/PathFinding.pm` (163 lines) wraps the XS `PathFinding` module via `XSTools::bootModule("PathFinding")` (line 35). CONFIRMED.
- `src/Task/Route.pm` (990 lines) builds paths with `PathFinding` (`new PathFinding()` at line 955) and tracks route state (`getRoute` 890, `setMove` 774). CONFIRMED.
- `src/Task/MapRoute.pm` (1155 lines) and `src/Task/CalcMapRoute.pm` (1592 lines) handle map-level routing and portal use. CONFIRMED.

## 9. Configuration and data files

- `src/Settings.pm`: `MODINIT` (146), `parseArguments` (169), `parseInterfaceName` (282), `parseServerType` (356), `update_log_filenames` (327). CONFIRMED.
- `src/FileParsers.pm` (2213 lines) parses `control/`, `tables/`, `fields/` files. Examples: `parseConfigFile` (486), `parseMonControl` (934), `parseShopControl` (737), `parsePortals` (972), `parseResponses` (1177), `parseRecvpackets` (1319), `parseSectionedFile` (1345), `writeDataFileIntact` (1849). CONFIRMED.
- `control/` contains files such as `config.txt`, `mon_control.txt`, `items_control.txt`, `shop.txt`, `responses.txt`, `timeouts.txt`, `routeweights.txt`. CONFIRMED.
- `src/Commands.pm` (`initHandlers` 55, `run` 883, `register` 954) dispatches console commands. CONFIRMED.

## 10. Plugins

- `src/Plugins.pm` (554 lines): `load`, `loadAll`, `unload`, `reload`, `register` (355), `addHook` (416), `delHook` (475), `callHook` (534), `hasHook` (549). CONFIRMED.
- Hook counts: 482 textual `callHook` occurrences (excluding comment lines), 341 unique literal names. The number of hooks actually executed was not measured. CONFIRMED for the textual counts.
- Hook sites include `functions.pl` (`start`, `start2`, `start3`, `mainLoop_pre`, `mainLoop_post`, `packet_mapChange`, `initialized`), `Misc.pm` (`configModify`, `setTimeout`, `objectAdded`, `objectRemoved`, `changed_status`, item removal hooks, `ai_check_Aggressiveness`), and AI/Network modules. CONFIRMED.
- `plugins/` contains 29 entries. CONFIRMED.
- Hook arguments are passed as hashrefs or positional values; there is no declared hook schema. CONFIRMED.

## 11. Native XS routines

- Loader: `src/XSTools.pm` (`bootModule`, line 419). CONFIRMED.
- Modules booted via `XSTools::bootModule` (10): `FastUtils` (`src/FastUtils.pm:20`), `Translation` (`src/Translation.pm:33`), `Network::PaddedPackets` (`src/Network/PaddedPackets.pm:24`), `PathFinding` (`src/Utils/PathFinding.pm:35`), `Utils::Benchmark` (`src/Utils/Benchmark.pm:62`), `Utils::HttpReader` (`src/Utils/HttpReader.pm:21`), `Utils::Rijndael` (`src/Utils/Rijndael.pm:30`), `Utils::Unix` (`src/Utils/Unix.pm:25`), `Utils::Whirlpool` (`src/Utils/Whirlpool.pm:36`), `Utils::Win32` (`src/Utils/Win32.pm:23`). CONFIRMED.
- XS sources under `src/auto/XSTools/` (12): `PathFinding/PathFinding.xs`, `misc/fastutils.xs`, `misc/misc.xs`, `PaddedPackets/PaddedPackets.xs`, `Translation/Translation.xs`, `unix/unix.xs`, `unix/consoleui-perl.xs`, `win32/wrapper.xs`, `utils/perl/Benchmark.xs`, `utils/perl/HttpReader.xs`, `utils/perl/Rijndael.xs`, `utils/perl/Whirlpool.xs`. C and C++ sources include `utils/` (HTTP readers `http-reader.cpp`, `std-http-reader.cpp`, `mirror-http-reader.cpp` and `c-bindings/http-reader.cpp`; Rijndael, AES-CFB and Whirlpool) and `PaddedPackets/Algorithms/`. CONFIRMED.
- Build conditions in `src/auto/XSTools/SConscript`: the `unix` and `win32` sources are platform-specific, and `Benchmark.xs` is built only when the target is not Darwin. CONFIRMED (read, not built).
- Licensing and provenance of the third-party cryptographic and hash sources must be reviewed under F02 before any reuse (D21, D37).

## 12. Interfaces

- `src/Interface.pm` (`loadInterface` 48, `mainLoop` 72, `iterate` 91, `query` 118). Implementations: `src/Interface/Console.pm`, `Socket.pm`, `Tk.pm`, `Vx.pm`, `Wx.pm`, `Win32.pm`. CONFIRMED.

## Cross-module graph (summary)

```
openkore.pl → functions.pl::mainLoop
  ├─ Plugins hook 'mainLoop_pre'                                (functions.pl:79)
  ├─ mainLoop_initialized                                       (functions.pl:985)
  │    ├─ $net (DirectConnection) ⇄ $packetParser (PacketParser → Receive variant)  §4
  │    │        └─ handlers mutate Globals, ActorList, Field, $char                 §6
  │    ├─ $messageSender (Send variant) → $net
  │    ├─ AI::CoreLogic::iterate   (IN_GAME && serverAlive && $timeout{ai})         §5
  │    │        └─ processTask(route|move|…) on $char                                §3.1
  │    │              └─ Task::Route / MapRoute → WithSubtask → Task::Move → PathFinding (XS), Field
  │    ├─ AI::SlaveManager::iterate
  │    ├─ $taskManager->iterate  (functions.pl:1077, every cycle)                  §3.2
  │    │        └─ registered Task::* (Timeout, UseSkill, TalkNPC, …)
  │    └─ $bus->iterate
  └─ Plugins hook 'mainLoop_post'
Globals (%config, $char, $field, $net, $taskManager, %timeout, %rpackets, …) are read and written across all of the above (§2).
Settings / FileParsers feed %config, control/tables/fields data and %rpackets into Globals (§9, §4.1).
```

The graph is not linear. The AI sequence path (§3.1) and the TaskManager path (§3.2) are independent in the loop and both are reached from `mainLoop_initialized`.

## Known limitations

- Per-variant switch-ID tables (`packet_list` contents per Receive/Send variant) are not enumerated. How `ServerType0` fills `packet_list` was not traced.
- `actor_display` and `actor_died_or_disappeared` were located, but their branch-by-branch behaviour was not traced. For `map_change`, only the state clearing and route continuity in section 6.2 were traced; how actors are matched again afterwards is not verified.
- The mechanism that pushes a new route entry when stuck (named in a comment in `Actor::processTask`) was not located.
- Caller behaviour after `UNKNOWN_MESSAGE` (branch 4 of `readNext`, which discards the buffer) was not traced past `PacketParser::process`.
- Runtime-built hook names (`load_`, `pos_load_`, `AI_pre/manual`, and similar) are not enumerated; executed hook counts were not measured.
- The disconnect/reconnect state machine is not fully traced.
- Timing values are the shipped configuration (`control/timeouts.txt`) or constructor fallbacks; no measurements were taken (no benchmarks in this task).
- Line numbers apply only to SHA `e8aa14c1eecf4341434845d77ebb92a3f8777e3e`.
- Mapping of OpenKore modules to RustKore responsibilities is excluded; it belongs to F05 and requires approval.
