//! Plain data shared between the simulated source and the UI.
//!
//! Nothing here depends on egui, timers or I/O, so the same types can later
//! carry data from the real runtime without changing the widgets.

pub type CharacterId = u32;
pub type MapGeneration = u32;

/// Grid coordinate in map cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Pos {
    pub x: i32,
    pub y: i32,
}

impl Pos {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn distance(self, other: Pos) -> i32 {
        (self.x - other.x).abs().max((self.y - other.y).abs())
    }
}

/// Identifies an entity within one map generation. Ids from an older
/// generation never resolve again, so a map change invalidates them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EntityId {
    pub map_generation: MapGeneration,
    pub index: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectionState {
    Connecting,
    Connected,
    Disconnected,
}

/// Automation is a separate axis from the connection: a connected character
/// may be paused, and a disconnected one is never automating.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AutomationState {
    Running,
    Paused,
    Stopped,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Character {
    pub id: CharacterId,
    pub name: String,
    pub class: &'static str,
    pub base_level: u32,
    pub job_level: u32,
    pub hp: u32,
    pub hp_max: u32,
    pub sp: u32,
    pub sp_max: u32,
    pub position: Pos,
    /// Where the character is heading. Not the same as `position`, which is
    /// only updated when the simulated server confirms the move.
    pub route: Vec<Pos>,
    pub connection: ConnectionState,
    pub automation: AutomationState,
    pub activity: String,
    pub target: Option<EntityId>,
    pub inventory: Vec<InventoryItem>,
}

impl Character {
    pub fn hp_ratio(&self) -> f32 {
        ratio(self.hp, self.hp_max)
    }
}

fn ratio(value: u32, max: u32) -> f32 {
    if max == 0 {
        0.0
    } else {
        (value as f32 / max as f32).clamp(0.0, 1.0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InventoryItem {
    pub name: String,
    pub amount: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntityKind {
    Monster { name: String, hp: u32, hp_max: u32 },
    Npc { name: String },
    Item { name: String },
    Portal { destination: String },
}

impl EntityKind {
    pub fn label(&self) -> &str {
        match self {
            EntityKind::Monster { name, .. }
            | EntityKind::Npc { name }
            | EntityKind::Item { name } => name,
            EntityKind::Portal { destination } => destination,
        }
    }

    pub fn type_name(&self) -> &'static str {
        match self {
            EntityKind::Monster { .. } => "Monster",
            EntityKind::Npc { .. } => "NPC",
            EntityKind::Item { .. } => "Item",
            EntityKind::Portal { .. } => "Portal",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entity {
    pub id: EntityId,
    pub kind: EntityKind,
    pub position: Pos,
}

/// Static terrain for the current map generation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapView {
    pub name: String,
    pub generation: MapGeneration,
    pub width: i32,
    pub height: i32,
    walls: Vec<bool>,
}

impl MapView {
    pub fn new(
        name: impl Into<String>,
        generation: MapGeneration,
        width: i32,
        height: i32,
        walls: Vec<bool>,
    ) -> Self {
        assert_eq!(
            walls.len(),
            (width * height) as usize,
            "wall grid must match map size"
        );
        Self {
            name: name.into(),
            generation,
            width,
            height,
            walls,
        }
    }

    pub fn in_bounds(&self, p: Pos) -> bool {
        p.x >= 0 && p.y >= 0 && p.x < self.width && p.y < self.height
    }

    pub fn walkable(&self, p: Pos) -> bool {
        self.in_bounds(p) && !self.walls[(p.y * self.width + p.x) as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EventCategory {
    Combat,
    Loot,
    Movement,
    Connection,
    Automation,
    Error,
    System,
}

impl EventCategory {
    pub const ALL: [EventCategory; 7] = [
        EventCategory::Combat,
        EventCategory::Loot,
        EventCategory::Movement,
        EventCategory::Connection,
        EventCategory::Automation,
        EventCategory::Error,
        EventCategory::System,
    ];

    pub fn label(self) -> &'static str {
        match self {
            EventCategory::Combat => "Combat",
            EventCategory::Loot => "Loot",
            EventCategory::Movement => "Movement",
            EventCategory::Connection => "Connection",
            EventCategory::Automation => "Automation",
            EventCategory::Error => "Error",
            EventCategory::System => "System",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub seq: u64,
    pub tick: u64,
    pub character: CharacterId,
    pub category: EventCategory,
    pub message: String,
    /// True when the event reports an action whose effect the server has not
    /// confirmed yet.
    pub uncertain: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChatChannel {
    Public,
    Party,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatMessage {
    pub tick: u64,
    pub channel: ChatChannel,
    pub author: String,
    pub text: String,
}

pub type CommandId = u64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Connect,
    Disconnect,
    Pause,
    Resume,
    MoveTo(Pos),
    Attack(EntityId),
    PickUp(EntityId),
    UsePortal(EntityId),
    Talk(EntityId),
    UseItem(String),
    Help,
}

impl Command {
    /// Parses a console line. Returns the error text for the console.
    pub fn parse(
        line: &str,
        entities: impl Fn(u32) -> Option<EntityId>,
    ) -> Result<Command, String> {
        let mut parts = line.trim().trim_start_matches('/').split_whitespace();
        let verb = parts
            .next()
            .ok_or_else(|| "Type a command. Try /help.".to_string())?;
        let rest: Vec<&str> = parts.collect();
        match (verb, rest.as_slice()) {
            ("connect", []) => Ok(Command::Connect),
            ("disconnect", []) => Ok(Command::Disconnect),
            ("pause", []) => Ok(Command::Pause),
            ("resume", []) => Ok(Command::Resume),
            ("help", []) => Ok(Command::Help),
            ("move", [x, y]) => {
                let x: i32 = x
                    .parse()
                    .map_err(|_| format!("Invalid x coordinate: {x}"))?;
                let y: i32 = y
                    .parse()
                    .map_err(|_| format!("Invalid y coordinate: {y}"))?;
                Ok(Command::MoveTo(Pos::new(x, y)))
            }
            ("attack", [index]) | ("pickup", [index]) | ("portal", [index]) | ("talk", [index]) => {
                let n: u32 = index
                    .parse()
                    .map_err(|_| format!("Invalid entity index: {index}"))?;
                let id =
                    entities(n).ok_or_else(|| format!("No entity with index {n} on this map."))?;
                Ok(match verb {
                    "attack" => Command::Attack(id),
                    "pickup" => Command::PickUp(id),
                    "portal" => Command::UsePortal(id),
                    _ => Command::Talk(id),
                })
            }
            ("use", [_, ..]) => Ok(Command::UseItem(rest.join(" "))),
            ("use", []) => Err("Usage: /use <item name>".to_string()),
            (other, _) => Err(format!(
                "Unknown command or wrong arguments: /{other}. Try /help."
            )),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandOutcome {
    Pending,
    Accepted,
    Completed(String),
    Rejected(String),
    Failed(String),
}

impl CommandOutcome {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandRecord {
    pub id: CommandId,
    pub tick: u64,
    pub character: CharacterId,
    pub label: String,
    pub outcome: CommandOutcome,
}

impl Command {
    /// Human-readable label used in the console and the command history.
    pub fn describe(&self) -> String {
        match self {
            Command::Connect => "connect".into(),
            Command::Disconnect => "disconnect".into(),
            Command::Pause => "pause automation".into(),
            Command::Resume => "resume automation".into(),
            Command::MoveTo(p) => format!("move to ({}, {})", p.x, p.y),
            Command::Attack(id) => format!("attack entity #{}", id.index),
            Command::PickUp(id) => format!("pick up entity #{}", id.index),
            Command::UsePortal(id) => format!("use portal #{}", id.index),
            Command::Talk(id) => format!("talk to #{}", id.index),
            Command::UseItem(name) => format!("use {name}"),
            Command::Help => "help".into(),
        }
    }
}
