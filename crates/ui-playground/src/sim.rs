//! Deterministic simulator behind the playground.
//!
//! It only produces data shaped like the future runtime snapshots. It does not
//! reproduce Ragnarok mechanics: the goal is to exercise the states and
//! interactions the interface must show. Time advances in fixed steps, so the
//! same scenario and step count always produce the same state.

use std::collections::{HashSet, VecDeque};

use crate::model::{
    AutomationState, Character, CharacterId, ChatChannel, ChatMessage, Command, CommandId,
    CommandOutcome, CommandRecord, ConnectionState, Entity, EntityId, EntityKind, Event,
    EventCategory, InventoryItem, MapGeneration, MapView, Pos,
};
use crate::source::DataSource;

pub const EVENT_CAP: usize = 500;
pub const CHAT_CAP: usize = 200;
pub const RECORD_CAP: usize = 200;
pub const STEP_MS: u64 = 100;

const MAP_W: i32 = 48;
const MAP_H: i32 = 32;
const PORTAL_AT: Pos = Pos::new(40, 20);
const SPAWN_KNIGHT: Pos = Pos::new(10, 10);
const SPAWN_PRIEST: Pos = Pos::new(11, 10);
const SPAWN_MERCHANT: Pos = Pos::new(4, 4);
const CHAR_KNIGHT: CharacterId = 1;
const CHAR_PRIEST: CharacterId = 2;
const CHAR_MERCHANT: CharacterId = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scenario {
    NormalCombat,
    CriticalHp,
    Disconnected,
    AutomationPaused,
    MapChange,
    NoEntities,
    SimulatedFailure,
}

impl Scenario {
    pub const ALL: [Scenario; 7] = [
        Scenario::NormalCombat,
        Scenario::CriticalHp,
        Scenario::Disconnected,
        Scenario::AutomationPaused,
        Scenario::MapChange,
        Scenario::NoEntities,
        Scenario::SimulatedFailure,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Scenario::NormalCombat => "Normal combat",
            Scenario::CriticalHp => "Critical HP",
            Scenario::Disconnected => "Disconnected character",
            Scenario::AutomationPaused => "Automation paused",
            Scenario::MapChange => "Map change",
            Scenario::NoEntities => "No entities",
            Scenario::SimulatedFailure => "Simulated failure",
        }
    }

    /// Accepts the label or the variant name, ignoring case, spaces, dashes and underscores.
    pub fn from_name(name: &str) -> Option<Scenario> {
        let key = |s: &str| {
            s.chars()
                .filter(|c| c.is_alphanumeric())
                .collect::<String>()
                .to_lowercase()
        };
        let wanted = key(name);
        Scenario::ALL
            .into_iter()
            .find(|s| key(s.label()) == wanted || key(&format!("{s:?}")) == wanted)
    }
}

/// Small deterministic generator (xorshift64*). No global state.
#[derive(Clone, Debug)]
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Rng(seed.max(1))
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n.max(1)
    }
}

#[derive(Clone, Debug, Default)]
struct Timers {
    connected_at: Option<u64>,
    next_move: u64,
    next_attack: u64,
    next_heal: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum PendingKind {
    Move(Pos),
    Attack(EntityId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Pending {
    record: CommandId,
    character: CharacterId,
    kind: PendingKind,
}

pub struct Simulator {
    scenario: Scenario,
    tick: u64,
    rng: Rng,
    map: MapView,
    characters: Vec<Character>,
    timers: Vec<Timers>,
    entities: Vec<Entity>,
    next_index: u32,
    events: VecDeque<Event>,
    dropped_events: u64,
    next_seq: u64,
    chat: VecDeque<ChatMessage>,
    records: VecDeque<CommandRecord>,
    next_command: CommandId,
    pending: Vec<Pending>,
    failure_armed: bool,
    map_changes: u32,
}

impl Simulator {
    pub fn new(scenario: Scenario) -> Self {
        let map = generate_map("prontera", 1, 0x5EED, PORTAL_AT);
        let mut sim = Simulator {
            scenario,
            tick: 0,
            rng: Rng::new(0xC0FFEE),
            map,
            characters: Vec::new(),
            timers: Vec::new(),
            entities: Vec::new(),
            next_index: 1,
            events: VecDeque::with_capacity(EVENT_CAP),
            dropped_events: 0,
            next_seq: 1,
            chat: VecDeque::with_capacity(CHAT_CAP),
            records: VecDeque::with_capacity(RECORD_CAP),
            next_command: 1,
            pending: Vec::new(),
            failure_armed: scenario == Scenario::SimulatedFailure,
            map_changes: 0,
        };
        sim.characters = initial_characters(scenario);
        sim.timers = sim.characters.iter().map(|_| Timers::default()).collect();
        if scenario != Scenario::NoEntities {
            sim.spawn_initial_entities();
        }
        sim
    }

    fn spawn_initial_entities(&mut self) {
        let portal = self.new_entity(
            EntityKind::Portal {
                destination: "prt_fild08".into(),
            },
            PORTAL_AT,
        );
        self.entities.push(portal);
        let npc_pos = Pos::new(8, 8);
        let npc = self.new_entity(
            EntityKind::Npc {
                name: "Tool Dealer".into(),
            },
            npc_pos,
        );
        self.entities.push(npc);
        for i in 0..7 {
            let pos = self.random_free_cell(Pos::new(14, 4), Pos::new(MAP_W - 2, MAP_H - 2));
            let (name, hp) = if i % 2 == 0 {
                ("Poring", 50)
            } else {
                ("Drops", 60)
            };
            let monster = self.new_entity(
                EntityKind::Monster {
                    name: name.into(),
                    hp,
                    hp_max: hp,
                },
                pos,
            );
            self.entities.push(monster);
        }
        for _ in 0..2 {
            let pos = self.random_free_cell(Pos::new(14, 4), Pos::new(MAP_W - 2, MAP_H - 2));
            let item = self.new_entity(
                EntityKind::Item {
                    name: "Jellopy".into(),
                },
                pos,
            );
            self.entities.push(item);
        }
    }

    fn new_entity(&mut self, kind: EntityKind, position: Pos) -> Entity {
        let id = EntityId {
            map_generation: self.map.generation,
            index: self.next_index,
        };
        self.next_index += 1;
        Entity { id, kind, position }
    }

    fn random_free_cell(&mut self, min: Pos, max: Pos) -> Pos {
        loop {
            let span_x = (max.x - min.x) as u64;
            let span_y = (max.y - min.y) as u64;
            let p = Pos::new(
                min.x + self.rng.below(span_x) as i32,
                min.y + self.rng.below(span_y) as i32,
            );
            if self.map.walkable(p) && !self.occupied(p) {
                return p;
            }
        }
    }

    fn occupied(&self, p: Pos) -> bool {
        self.entities
            .iter()
            .any(|e| e.position == p && !matches!(e.kind, EntityKind::Portal { .. }))
            || self.characters.iter().any(|c| c.position == p)
    }

    fn character_index(&self, id: CharacterId) -> Option<usize> {
        self.characters.iter().position(|c| c.id == id)
    }

    fn push_event(
        &mut self,
        character: CharacterId,
        category: EventCategory,
        message: impl Into<String>,
        uncertain: bool,
    ) {
        if self.events.len() == EVENT_CAP {
            self.events.pop_front();
            self.dropped_events += 1;
        }
        let seq = self.next_seq;
        self.next_seq += 1;
        self.events.push_back(Event {
            seq,
            tick: self.tick,
            character,
            category,
            message: message.into(),
            uncertain,
        });
    }

    fn push_chat(&mut self, channel: ChatChannel, author: &str, text: impl Into<String>) {
        if self.chat.len() == CHAT_CAP {
            self.chat.pop_front();
        }
        self.chat.push_back(ChatMessage {
            tick: self.tick,
            channel,
            author: author.into(),
            text: text.into(),
        });
    }

    fn open_record(
        &mut self,
        character: CharacterId,
        label: String,
        outcome: CommandOutcome,
    ) -> CommandId {
        let id = self.next_command;
        self.next_command += 1;
        if self.records.len() == RECORD_CAP {
            self.records.pop_front();
        }
        self.records.push_back(CommandRecord {
            id,
            tick: self.tick,
            character,
            label,
            outcome,
        });
        id
    }

    fn set_outcome(&mut self, id: CommandId, outcome: CommandOutcome) {
        if let Some(r) = self.records.iter_mut().find(|r| r.id == id) {
            r.outcome = outcome;
        }
    }

    fn finish_pending_where(
        &mut self,
        mut matches: impl FnMut(&Pending) -> Option<CommandOutcome>,
    ) {
        let mut finished = Vec::new();
        self.pending.retain(|p| match matches(p) {
            Some(outcome) => {
                finished.push((p.record, outcome));
                false
            }
            None => true,
        });
        for (record, outcome) in finished {
            self.set_outcome(record, outcome);
        }
    }

    fn path(&self, from: Pos, to: Pos) -> Option<Vec<Pos>> {
        if from == to {
            return Some(Vec::new());
        }
        if !self.map.walkable(to) {
            return None;
        }
        let w = self.map.width;
        let idx = |p: Pos| (p.y * w + p.x) as usize;
        let mut prev: Vec<Option<Pos>> = vec![None; (self.map.width * self.map.height) as usize];
        let mut seen = HashSet::new();
        let mut queue = VecDeque::new();
        seen.insert(from);
        queue.push_back(from);
        while let Some(current) = queue.pop_front() {
            if current == to {
                let mut out = Vec::new();
                let mut cursor = to;
                while cursor != from {
                    out.push(cursor);
                    cursor = prev[idx(cursor)].expect("predecessor recorded");
                }
                out.reverse();
                return Some(out);
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let next = Pos::new(current.x + dx, current.y + dy);
                if self.map.walkable(next) && !self.occupied(next) && seen.insert(next) {
                    prev[idx(next)] = Some(current);
                    queue.push_back(next);
                }
            }
        }
        None
    }

    /// Walkable cell next to `target`, nearest to `from`.
    fn cell_next_to(&self, from: Pos, target: Pos) -> Option<Pos> {
        let mut best: Option<(i32, Pos)> = None;
        for dy in -1..=1 {
            for dx in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let p = Pos::new(target.x + dx, target.y + dy);
                if self.map.walkable(p) && !self.occupied(p) {
                    let d = from.distance(p);
                    if best.is_none_or(|(bd, _)| d < bd) {
                        best = Some((d, p));
                    }
                }
            }
        }
        best.map(|(_, p)| p)
    }

    fn change_map(&mut self, destination: &str) {
        self.map_changes += 1;
        let generation = self.map.generation + 1;
        let seed = 0x5EED ^ (generation as u64 * 0x9E37);
        let back = if destination == "prt_fild08" {
            "prontera"
        } else {
            "prt_fild08"
        };
        self.map = generate_map(destination, generation, seed, PORTAL_AT);
        self.entities.clear();
        self.next_index = 1;
        // Anything aimed at the old map is no longer valid.
        self.finish_pending_where(|_| {
            Some(CommandOutcome::Failed(
                "Map changed before the command finished".into(),
            ))
        });
        let spawns = [SPAWN_KNIGHT, SPAWN_PRIEST, SPAWN_MERCHANT];
        for (i, c) in self.characters.iter_mut().enumerate() {
            c.position = spawns[i.min(spawns.len() - 1)];
            c.route.clear();
            c.target = None;
            c.activity = if c.connection == ConnectionState::Connected {
                "Entering map".into()
            } else {
                c.activity.clone()
            };
        }
        let portal = self.new_entity(
            EntityKind::Portal {
                destination: back.into(),
            },
            PORTAL_AT,
        );
        self.entities.push(portal);
        let npc = self.new_entity(
            EntityKind::Npc {
                name: "Tool Dealer".into(),
            },
            Pos::new(8, 8),
        );
        self.entities.push(npc);
        for _ in 0..5 {
            let pos = self.random_free_cell(Pos::new(14, 4), Pos::new(MAP_W - 2, MAP_H - 2));
            let monster = self.new_entity(
                EntityKind::Monster {
                    name: "Poring".into(),
                    hp: 50,
                    hp_max: 50,
                },
                pos,
            );
            self.entities.push(monster);
        }
        self.push_event(
            CHAR_KNIGHT,
            EventCategory::System,
            format!("Entered {destination} (map generation {generation})"),
            false,
        );
    }

    fn entity_index(&self, id: EntityId) -> Option<usize> {
        if id.map_generation != self.map.generation {
            return None;
        }
        self.entities.iter().position(|e| e.id == id)
    }

    fn kill_monster(&mut self, idx: usize) {
        let entity = self.entities.remove(idx);
        if let EntityKind::Monster { name, .. } = &entity.kind {
            let name = name.clone();
            self.push_event(
                CHAR_KNIGHT,
                EventCategory::Loot,
                format!("{name} defeated"),
                false,
            );
            if self.rng.below(2) == 0 {
                let drop = self.new_entity(
                    EntityKind::Item {
                        name: "Jellopy".into(),
                    },
                    entity.position,
                );
                self.entities.push(drop);
            }
            let id = entity.id;
            self.finish_pending_where(|p| match &p.kind {
                PendingKind::Attack(target) if *target == id => {
                    Some(CommandOutcome::Completed(format!("Defeated {name}")))
                }
                _ => None,
            });
        }
    }

    fn kill_character_hp(&mut self, idx: usize) {
        let name = self.characters[idx].name.clone();
        let id = self.characters[idx].id;
        self.characters[idx].hp = 0;
        self.characters[idx].automation = AutomationState::Paused;
        self.characters[idx].target = None;
        self.characters[idx].route.clear();
        self.characters[idx].activity = "Dead. Automation paused.".into();
        self.push_event(
            id,
            EventCategory::Error,
            format!("{name} died. Automation paused."),
            false,
        );
        self.finish_pending_where(|p| {
            (p.character == id).then(|| CommandOutcome::Failed("Character died".into()))
        });
    }

    fn step_movement(&mut self, idx: usize) {
        let id = self.characters[idx].id;
        if self.characters[idx].route.is_empty() || self.tick < self.timers[idx].next_move {
            return;
        }
        // Step only if the next cell is still free; otherwise re-plan.
        let next = self.characters[idx].route[0];
        if self.occupied(next) {
            let here = self.characters[idx].position;
            let goal = self.pending_move_target(id);
            match goal.and_then(|g| self.path(here, g)) {
                Some(route) => {
                    self.characters[idx].route = route;
                    self.push_event(
                        id,
                        EventCategory::Movement,
                        "Route blocked. Re-planning.",
                        false,
                    );
                }
                None => {
                    self.characters[idx].route.clear();
                    let had_move = goal.is_some();
                    self.finish_pending_where(|p| {
                        (p.character == id && matches!(p.kind, PendingKind::Move(_)))
                            .then(|| CommandOutcome::Failed("Route blocked".into()))
                    });
                    if had_move {
                        self.push_event(
                            id,
                            EventCategory::Movement,
                            "Route blocked. Move cancelled.",
                            false,
                        );
                    }
                }
            }
            return;
        }
        self.characters[idx].route.remove(0);
        self.characters[idx].position = next;
        self.timers[idx].next_move = self.tick + 2;
        if self.characters[idx].route.is_empty() {
            let arrived = next;
            self.finish_pending_where(|p| match p.kind {
                PendingKind::Move(target) if p.character == id && target == arrived => Some(
                    CommandOutcome::Completed(format!("Arrived at ({}, {})", arrived.x, arrived.y)),
                ),
                _ => None,
            });
            self.push_event(
                id,
                EventCategory::Movement,
                format!("Arrived at ({}, {})", next.x, next.y),
                false,
            );
        }
    }

    fn pending_move_target(&self, id: CharacterId) -> Option<Pos> {
        self.pending.iter().find_map(|p| match p.kind {
            PendingKind::Move(t) if p.character == id => Some(t),
            _ => None,
        })
    }

    fn knight_logic(&mut self, idx: usize) {
        if self.characters[idx].hp == 0 {
            return;
        }
        let id = self.characters[idx].id;
        let pos = self.characters[idx].position;
        let target = self.characters[idx].target;
        let Some(target) = target else {
            let nearest = self
                .entities
                .iter()
                .filter(|e| {
                    matches!(e.kind, EntityKind::Monster { .. }) && pos.distance(e.position) <= 12
                })
                .min_by_key(|e| pos.distance(e.position))
                .map(|e| (e.id, e.kind.label().to_string()));
            match nearest {
                Some((eid, name)) => {
                    self.characters[idx].target = Some(eid);
                    self.characters[idx].activity = format!("Attacking {name}");
                    self.push_event(
                        id,
                        EventCategory::Combat,
                        format!("Targeting {name}"),
                        false,
                    );
                }
                None => self.characters[idx].activity = "Searching for monsters".into(),
            }
            return;
        };
        let Some(mi) = self.entity_index(target) else {
            self.characters[idx].target = None;
            self.characters[idx].activity = "Target lost. Searching.".into();
            self.finish_pending_where(|p| match p.kind {
                PendingKind::Attack(t) if t == target => Some(CommandOutcome::Failed(
                    "Target is no longer on the map".into(),
                )),
                _ => None,
            });
            return;
        };
        let monster_pos = self.entities[mi].position;
        let name = self.entities[mi].kind.label().to_string();
        if pos.distance(monster_pos) > 1 {
            if self.characters[idx].route.is_empty() {
                if let Some(cell) = self.cell_next_to(pos, monster_pos) {
                    if let Some(route) = self.path(pos, cell) {
                        self.characters[idx].route = route;
                    }
                }
            }
            self.characters[idx].activity = format!("Moving to {name}");
            return;
        }
        self.characters[idx].route.clear();
        self.characters[idx].activity = format!("Attacking {name}");
        if self.tick >= self.timers[idx].next_attack {
            self.timers[idx].next_attack = self.tick + 10;
            if let EntityKind::Monster { hp, .. } = &mut self.entities[mi].kind {
                *hp = hp.saturating_sub(25);
                let dead = *hp == 0;
                self.push_event(
                    id,
                    EventCategory::Combat,
                    format!("Hit {name} for 25"),
                    false,
                );
                if dead {
                    self.characters[idx].target = None;
                    self.kill_monster(mi);
                }
            }
        }
    }

    fn priest_logic(&mut self, idx: usize) {
        let id = self.characters[idx].id;
        let knight_idx = self.character_index(CHAR_KNIGHT);
        let knight_ratio =
            knight_idx.map(|k| (self.characters[k].hp, self.characters[k].hp_ratio()));
        let knight_alive = knight_idx.is_some_and(|k| {
            self.characters[k].hp > 0 && self.characters[k].connection == ConnectionState::Connected
        });
        let needs_heal = matches!(knight_ratio, Some((hp, ratio)) if hp > 0 && ratio < 0.6);
        let sp = self.characters[idx].sp;
        if needs_heal && knight_alive && sp >= 20 && self.tick >= self.timers[idx].next_heal {
            let k = knight_idx.expect("knight present");
            self.timers[idx].next_heal = self.tick + 15;
            self.characters[idx].sp -= 20;
            self.characters[k].hp = (self.characters[k].hp + 150).min(self.characters[k].hp_max);
            self.characters[idx].activity = "Casting Heal on Aldric".into();
            self.push_event(id, EventCategory::Combat, "Heal on Aldric (+150 HP)", false);
            self.push_chat(ChatChannel::Party, "Elin", "Heal on Aldric.");
        } else {
            self.characters[idx].activity = "Watching party HP".into();
        }
        if self.tick % 5 == 0 && self.characters[idx].sp < self.characters[idx].sp_max {
            self.characters[idx].sp += 1;
        }
    }

    fn monsters_act(&mut self) {
        // Monsters wander every 8 ticks.
        if self.tick % 8 == 0 {
            let count = self.entities.len();
            for i in 0..count {
                if !matches!(self.entities[i].kind, EntityKind::Monster { .. }) {
                    continue;
                }
                let dir = self.rng.below(4);
                let (dx, dy) = [(1, 0), (-1, 0), (0, 1), (0, -1)][dir as usize];
                let from = self.entities[i].position;
                let to = Pos::new(from.x + dx, from.y + dy);
                if self.map.walkable(to) && !self.occupied(to) {
                    self.entities[i].position = to;
                }
            }
        }
        // Monsters next to a connected knight hit it every 15 ticks.
        if self.tick % 15 == 0 {
            if let Some(k) = self.character_index(CHAR_KNIGHT) {
                let knight = &self.characters[k];
                if knight.hp == 0 || knight.connection != ConnectionState::Connected {
                    return;
                }
                let kpos = knight.position;
                let attacker = self
                    .entities
                    .iter()
                    .find(|e| {
                        matches!(e.kind, EntityKind::Monster { .. })
                            && kpos.distance(e.position) <= 1
                    })
                    .map(|e| e.kind.label().to_string());
                if let Some(name) = attacker {
                    let dmg = 20u32.min(self.characters[k].hp);
                    self.characters[k].hp -= dmg;
                    self.push_event(
                        CHAR_KNIGHT,
                        EventCategory::Combat,
                        format!("{name} hits Aldric for {dmg}"),
                        false,
                    );
                    if self.characters[k].hp == 0 {
                        self.kill_character_hp(k);
                    }
                }
            }
        }
    }

    fn maybe_spawn_and_chat(&mut self) {
        if self.scenario == Scenario::NoEntities {
            return;
        }
        if self.tick % 90 == 0
            && self
                .entities
                .iter()
                .filter(|e| matches!(e.kind, EntityKind::Item { .. }))
                .count()
                < 3
        {
            let pos = self.random_free_cell(Pos::new(14, 4), Pos::new(MAP_W - 2, MAP_H - 2));
            let item = self.new_entity(
                EntityKind::Item {
                    name: "Jellopy".into(),
                },
                pos,
            );
            self.entities.push(item);
        }
        if self.tick % 70 == 0 {
            let lines = [
                "Anyone for Poring?",
                "Drops near the warp.",
                "Selling Jellopy, 2z each.",
            ];
            let line = lines[(self.tick / 70 % lines.len() as u64) as usize];
            self.push_chat(ChatChannel::Public, "Lia", line);
        }
    }

    fn scripted_events(&mut self) {
        if self.scenario == Scenario::MapChange && self.tick == 30 {
            self.push_event(
                CHAR_KNIGHT,
                EventCategory::System,
                "Server is moving the party to prt_fild08",
                false,
            );
            self.change_map("prt_fild08");
        }
    }

    fn connect_timers(&mut self) {
        for idx in 0..self.characters.len() {
            if let Some(at) = self.timers[idx].connected_at {
                if self.tick >= at {
                    self.timers[idx].connected_at = None;
                    let id = self.characters[idx].id;
                    let name = self.characters[idx].name.clone();
                    self.characters[idx].connection = ConnectionState::Connected;
                    if self.characters[idx].automation == AutomationState::Stopped {
                        self.characters[idx].automation = AutomationState::Running;
                    }
                    self.characters[idx].activity = "Connected".into();
                    self.push_event(
                        id,
                        EventCategory::Connection,
                        format!("{name} connected to {}", self.map.name),
                        false,
                    );
                    let outcome = CommandOutcome::Completed("Connected".into());
                    self.finish_pending_where(|p| (p.character == id).then(|| outcome.clone()));
                }
            }
        }
    }
}

impl DataSource for Simulator {
    fn label(&self) -> &'static str {
        "Simulated data"
    }

    fn characters(&self) -> &[Character] {
        &self.characters
    }

    fn map(&self) -> &MapView {
        &self.map
    }

    fn entities(&self) -> &[Entity] {
        &self.entities
    }

    fn entity(&self, id: EntityId) -> Option<&Entity> {
        self.entity_index(id).map(|i| &self.entities[i])
    }

    fn events(&self) -> &VecDeque<Event> {
        &self.events
    }

    fn dropped_events(&self) -> u64 {
        self.dropped_events
    }

    fn chat(&self) -> &VecDeque<ChatMessage> {
        &self.chat
    }

    fn records(&self) -> &VecDeque<CommandRecord> {
        &self.records
    }

    fn tick(&self) -> u64 {
        self.tick
    }

    fn step(&mut self) {
        self.tick += 1;
        self.scripted_events();
        self.connect_timers();
        for idx in 0..self.characters.len() {
            self.step_movement(idx);
            if self.characters[idx].connection != ConnectionState::Connected {
                continue;
            }
            // A player move overrides automation until it finishes or is replaced.
            if self.pending_move_target(self.characters[idx].id).is_some() {
                continue;
            }
            match self.characters[idx].class {
                "Knight" if self.characters[idx].automation == AutomationState::Running => {
                    self.knight_logic(idx)
                }
                "Priest" if self.characters[idx].automation == AutomationState::Running => {
                    self.priest_logic(idx)
                }
                _ => {}
            }
        }
        self.monsters_act();
        self.maybe_spawn_and_chat();
    }

    fn submit(&mut self, character: CharacterId, command: Command) -> CommandId {
        let label = command.describe();
        let Some(idx) = self.character_index(character) else {
            return self.open_record(
                character,
                label,
                CommandOutcome::Rejected("Unknown character".into()),
            );
        };
        let connected = self.characters[idx].connection == ConnectionState::Connected;
        let dead = self.characters[idx].hp == 0;
        let name = self.characters[idx].name.clone();
        let reject = |why: &str| CommandOutcome::Rejected(why.to_string());
        let needs_link = matches!(
            command,
            Command::MoveTo(_)
                | Command::Attack(_)
                | Command::PickUp(_)
                | Command::UsePortal(_)
                | Command::Talk(_)
                | Command::UseItem(_)
        );
        if needs_link && !connected {
            let why = match self.characters[idx].connection {
                ConnectionState::Connecting => "Character is still connecting",
                _ => "Character is disconnected",
            };
            return self.open_record(character, label, reject(why));
        }
        if needs_link && dead {
            return self.open_record(character, label, reject("Character is dead"));
        }
        let outcome = match command.clone() {
            Command::Help => CommandOutcome::Completed(HELP.to_string()),
            Command::Connect => {
                if connected || self.characters[idx].connection == ConnectionState::Connecting {
                    reject("Already connected or connecting")
                } else {
                    self.characters[idx].connection = ConnectionState::Connecting;
                    self.timers[idx].connected_at = Some(self.tick + 20);
                    self.push_event(
                        character,
                        EventCategory::Connection,
                        format!("{name} is connecting"),
                        true,
                    );
                    CommandOutcome::Pending
                }
            }
            Command::Disconnect => {
                if self.characters[idx].connection == ConnectionState::Disconnected {
                    reject("Already disconnected")
                } else {
                    self.characters[idx].connection = ConnectionState::Disconnected;
                    self.characters[idx].automation = AutomationState::Stopped;
                    self.characters[idx].target = None;
                    self.characters[idx].route.clear();
                    self.characters[idx].activity = "Disconnected".into();
                    self.finish_pending_where(|p| {
                        (p.character == character)
                            .then(|| CommandOutcome::Failed("Disconnected".into()))
                    });
                    self.push_event(
                        character,
                        EventCategory::Connection,
                        format!("{name} disconnected"),
                        false,
                    );
                    CommandOutcome::Completed("Disconnected".into())
                }
            }
            Command::Pause => {
                if !connected {
                    reject("Character is disconnected")
                } else if self.characters[idx].automation == AutomationState::Running {
                    self.characters[idx].automation = AutomationState::Paused;
                    self.push_event(
                        character,
                        EventCategory::Automation,
                        "Automation paused",
                        false,
                    );
                    CommandOutcome::Completed("Automation paused".into())
                } else {
                    CommandOutcome::Completed("Automation already paused".into())
                }
            }
            Command::Resume => {
                if !connected {
                    reject("Character is disconnected")
                } else if dead {
                    reject("Character is dead")
                } else if self.characters[idx].automation == AutomationState::Running {
                    CommandOutcome::Completed("Automation already running".into())
                } else {
                    self.characters[idx].automation = AutomationState::Running;
                    self.push_event(
                        character,
                        EventCategory::Automation,
                        "Automation resumed",
                        false,
                    );
                    CommandOutcome::Completed("Automation running".into())
                }
            }
            Command::MoveTo(target) => {
                if !self.map.walkable(target) {
                    reject("Destination is blocked or outside the map")
                } else {
                    if self.occupied(target) {
                        reject("Destination is occupied")
                    } else {
                        match self.path(self.characters[idx].position, target) {
                            None => reject("No route to destination"),
                            Some(route) => {
                                self.finish_pending_where(|p| {
                                    (p.character == character
                                        && matches!(p.kind, PendingKind::Move(_)))
                                    .then(|| {
                                        CommandOutcome::Failed("Replaced by a new move".into())
                                    })
                                });
                                self.characters[idx].route = route;
                                self.characters[idx].target = None;
                                let record = self.open_record(
                                    character,
                                    label.clone(),
                                    CommandOutcome::Accepted,
                                );
                                self.pending.push(Pending {
                                    record,
                                    character,
                                    kind: PendingKind::Move(target),
                                });
                                self.push_event(
                                    character,
                                    EventCategory::Movement,
                                    format!("Moving to ({}, {})", target.x, target.y),
                                    true,
                                );
                                return record;
                            }
                        }
                    }
                }
            }
            Command::Attack(target) => match self.entity_index(target) {
                None => reject("Target is no longer on the map"),
                Some(i) if !matches!(self.entities[i].kind, EntityKind::Monster { .. }) => {
                    reject("Target is not a monster")
                }
                Some(i) => {
                    let monster = self.entities[i].kind.label().to_string();
                    self.characters[idx].target = Some(target);
                    let record =
                        self.open_record(character, label.clone(), CommandOutcome::Accepted);
                    self.pending.push(Pending {
                        record,
                        character,
                        kind: PendingKind::Attack(target),
                    });
                    self.push_event(
                        character,
                        EventCategory::Combat,
                        format!("Attack order: {monster}"),
                        true,
                    );
                    return record;
                }
            },
            Command::PickUp(target) => match self.entity_index(target) {
                None => reject("Item is no longer on the map"),
                Some(i) => {
                    let EntityKind::Item { name: item } = self.entities[i].kind.clone() else {
                        return self.open_record(character, label, reject("Target is not an item"));
                    };
                    if self.characters[idx]
                        .position
                        .distance(self.entities[i].position)
                        > 3
                    {
                        reject("Too far away. Move closer first.")
                    } else {
                        self.entities.remove(i);
                        add_item(&mut self.characters[idx].inventory, &item, 1);
                        self.push_event(
                            character,
                            EventCategory::Loot,
                            format!("Picked up {item}"),
                            false,
                        );
                        CommandOutcome::Completed(format!("Picked up {item}"))
                    }
                }
            },
            Command::UsePortal(target) => match self.entity_index(target) {
                None => reject("Portal is no longer on the map"),
                Some(i) => match self.entities[i].kind.clone() {
                    EntityKind::Portal { destination } => {
                        if self.characters[idx]
                            .position
                            .distance(self.entities[i].position)
                            > 1
                        {
                            reject("Move next to the portal first")
                        } else {
                            self.change_map(&destination);
                            CommandOutcome::Completed(format!("Entered {destination}"))
                        }
                    }
                    _ => reject("Target is not a portal"),
                },
            },
            Command::Talk(target) => match self.entity_index(target) {
                None => reject("NPC is no longer on the map"),
                Some(i) => match self.entities[i].kind.clone() {
                    EntityKind::Npc { name: npc } => {
                        if self.characters[idx]
                            .position
                            .distance(self.entities[i].position)
                            > 3
                        {
                            reject("Too far away. Move closer first.")
                        } else {
                            self.push_chat(
                                ChatChannel::Public,
                                &npc,
                                "Need supplies? Check my stock.",
                            );
                            self.push_event(
                                character,
                                EventCategory::System,
                                format!("Talked to {npc}"),
                                false,
                            );
                            CommandOutcome::Completed(format!("Talked to {npc}"))
                        }
                    }
                    _ => reject("Target is not an NPC"),
                },
            },
            Command::UseItem(item) => {
                let have = self.characters[idx]
                    .inventory
                    .iter()
                    .find(|i| i.name.eq_ignore_ascii_case(&item))
                    .map(|i| i.amount)
                    .unwrap_or(0);
                if have == 0 {
                    reject(&format!("You don't have {item}"))
                } else if self.failure_armed && item.eq_ignore_ascii_case("Red Potion") {
                    self.failure_armed = false;
                    self.push_event(
                        character,
                        EventCategory::Error,
                        format!("Use of {item} sent. Server did not confirm. Effect unknown."),
                        true,
                    );
                    CommandOutcome::Failed("Server did not confirm the use. Effect unknown.".into())
                } else {
                    take_item(&mut self.characters[idx].inventory, &item);
                    let c = &mut self.characters[idx];
                    c.hp = (c.hp + 150).min(c.hp_max);
                    self.push_event(
                        character,
                        EventCategory::Combat,
                        format!("Used {item}: +150 HP"),
                        false,
                    );
                    CommandOutcome::Completed(format!("Used {item}: +150 HP"))
                }
            }
        };
        self.open_record(character, label, outcome)
    }
}

pub const HELP: &str = "Commands: /connect /disconnect /pause /resume /move <x> <y> /attack <index> /pickup <index> /portal <index> /talk <index> /use <item> /help";

fn add_item(inv: &mut Vec<InventoryItem>, name: &str, amount: u32) {
    match inv.iter_mut().find(|i| i.name == name) {
        Some(item) => item.amount += amount,
        None => inv.push(InventoryItem {
            name: name.into(),
            amount,
        }),
    }
}

fn take_item(inv: &mut [InventoryItem], name: &str) {
    if let Some(item) = inv.iter_mut().find(|i| i.name.eq_ignore_ascii_case(name)) {
        item.amount = item.amount.saturating_sub(1);
    }
}

fn initial_characters(scenario: Scenario) -> Vec<Character> {
    let knight_hp = if scenario == Scenario::CriticalHp {
        170
    } else {
        1200
    };
    let knight_disconnected = scenario == Scenario::Disconnected;
    let knight_automation = match scenario {
        Scenario::AutomationPaused => AutomationState::Paused,
        _ if knight_disconnected => AutomationState::Stopped,
        _ => AutomationState::Running,
    };
    let knight = Character {
        id: CHAR_KNIGHT,
        name: "Aldric".into(),
        class: "Knight",
        base_level: 42,
        job_level: 40,
        hp: knight_hp,
        hp_max: 1200,
        sp: 60,
        sp_max: 120,
        position: SPAWN_KNIGHT,
        route: Vec::new(),
        connection: if knight_disconnected {
            ConnectionState::Disconnected
        } else {
            ConnectionState::Connected
        },
        automation: knight_automation,
        activity: if knight_disconnected {
            "Offline".into()
        } else {
            "Searching for monsters".into()
        },
        target: None,
        inventory: vec![InventoryItem {
            name: "Red Potion".into(),
            amount: 5,
        }],
    };
    let priest = Character {
        id: CHAR_PRIEST,
        name: "Elin".into(),
        class: "Priest",
        base_level: 38,
        job_level: 35,
        hp: 720,
        hp_max: 720,
        // Low SP in the critical scenario: the priest cannot heal until SP regenerates.
        sp: if scenario == Scenario::CriticalHp {
            10
        } else {
            180
        },
        sp_max: 200,
        position: SPAWN_PRIEST,
        route: Vec::new(),
        connection: ConnectionState::Connected,
        automation: AutomationState::Running,
        activity: "Watching party HP".into(),
        target: None,
        inventory: vec![InventoryItem {
            name: "Blue Potion".into(),
            amount: 3,
        }],
    };
    let merchant = Character {
        id: CHAR_MERCHANT,
        name: "Corin".into(),
        class: "Merchant",
        base_level: 27,
        job_level: 22,
        hp: 540,
        hp_max: 540,
        sp: 40,
        sp_max: 90,
        position: SPAWN_MERCHANT,
        route: Vec::new(),
        connection: ConnectionState::Disconnected,
        automation: AutomationState::Stopped,
        activity: "Offline".into(),
        target: None,
        inventory: Vec::new(),
    };
    vec![knight, priest, merchant]
}

/// Builds a map with border walls, scattered blocks and a cleared spawn area.
fn generate_map(name: &str, generation: MapGeneration, seed: u64, portal: Pos) -> MapView {
    let mut rng = Rng::new(seed);
    let mut walls = vec![false; (MAP_W * MAP_H) as usize];
    for y in 0..MAP_H {
        for x in 0..MAP_W {
            let border = x == 0 || y == 0 || x == MAP_W - 1 || y == MAP_H - 1;
            let block = rng.below(100) < 9;
            walls[(y * MAP_W + x) as usize] = border || block;
        }
    }
    let clear = |walls: &mut Vec<bool>, x0: i32, y0: i32, x1: i32, y1: i32| {
        for y in y0..=y1 {
            for x in x0..=x1 {
                if (0..MAP_W).contains(&x) && (0..MAP_H).contains(&y) {
                    walls[(y * MAP_W + x) as usize] = false;
                }
            }
        }
    };
    clear(&mut walls, 2, 2, 13, 13);
    clear(
        &mut walls,
        portal.x - 2,
        portal.y - 2,
        portal.x + 2,
        portal.y + 2,
    );
    MapView::new(name, generation, MAP_W, MAP_H, walls)
}

#[cfg(test)]
#[path = "sim_tests.rs"]
mod tests;
