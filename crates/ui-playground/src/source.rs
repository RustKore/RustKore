//! The boundary between the UI and whatever produces game state.
//!
//! The UI only reads snapshots and submits commands through this trait. The
//! simulator implements it today; the real runtime can implement it later
//! without changing any widget.

use std::collections::VecDeque;

use crate::model::{
    Character, CharacterId, ChatMessage, Command, CommandId, CommandRecord, Entity, EntityId,
    Event, MapView,
};

pub trait DataSource {
    /// Short label shown in the status bar, so simulated data is never mistaken for live data.
    fn label(&self) -> &'static str;
    fn characters(&self) -> &[Character];
    fn map(&self) -> &MapView;
    fn entities(&self) -> &[Entity];
    fn entity(&self, id: EntityId) -> Option<&Entity>;
    fn events(&self) -> &VecDeque<Event>;
    fn dropped_events(&self) -> u64;
    fn chat(&self) -> &VecDeque<ChatMessage>;
    fn records(&self) -> &VecDeque<CommandRecord>;
    /// Advances the source by one fixed step.
    fn step(&mut self);
    fn tick(&self) -> u64;
    /// Queues a command for a character. The result shows up later in `records`.
    fn submit(&mut self, character: CharacterId, command: Command) -> CommandId;
}
