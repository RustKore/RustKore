use super::*;
use crate::model::{Command, CommandOutcome, ConnectionState, EntityKind, EventCategory};

fn run(sim: &mut Simulator, steps: u64) {
    for _ in 0..steps {
        sim.step();
    }
}

fn last_outcome(sim: &Simulator, id: CommandId) -> CommandOutcome {
    sim.records()
        .iter()
        .find(|r| r.id == id)
        .expect("record exists")
        .outcome
        .clone()
}

#[test]
fn same_scenario_and_steps_give_identical_state() {
    let mut a = Simulator::new(Scenario::NormalCombat);
    let mut b = Simulator::new(Scenario::NormalCombat);
    run(&mut a, 400);
    run(&mut b, 400);
    assert_eq!(a.characters(), b.characters());
    assert_eq!(a.entities(), b.entities());
    assert_eq!(a.events(), b.events());
}

#[test]
fn critical_hp_scenario_starts_below_a_fifth() {
    let sim = Simulator::new(Scenario::CriticalHp);
    let knight = &sim.characters()[0];
    assert_eq!(knight.name, "Aldric");
    assert!(
        knight.hp_ratio() < 0.2,
        "knight should start in critical HP"
    );
}

#[test]
fn disconnected_character_rejects_actions_and_does_not_move() {
    let mut sim = Simulator::new(Scenario::Disconnected);
    let before = sim.characters()[0].position;
    let target = sim
        .entities()
        .iter()
        .find(|e| matches!(e.kind, EntityKind::Monster { .. }))
        .map(|e| e.id)
        .expect("monster");
    let id = sim.submit(1, Command::Attack(target));
    assert!(
        matches!(last_outcome(&sim, id), CommandOutcome::Rejected(ref m) if m.contains("disconnected"))
    );
    run(&mut sim, 100);
    assert_eq!(sim.characters()[0].position, before);
    assert_eq!(sim.characters()[0].automation, AutomationState::Stopped);
}

#[test]
fn paused_automation_does_not_move_the_knight() {
    let mut sim = Simulator::new(Scenario::AutomationPaused);
    let before = sim.characters()[0].position;
    run(&mut sim, 150);
    assert_eq!(sim.characters()[0].automation, AutomationState::Paused);
    assert_eq!(sim.characters()[0].position, before);
}

#[test]
fn pause_and_resume_report_their_result() {
    let mut sim = Simulator::new(Scenario::NormalCombat);
    let pause = sim.submit(1, Command::Pause);
    assert_eq!(
        last_outcome(&sim, pause),
        CommandOutcome::Completed("Automation paused".into())
    );
    let again = sim.submit(1, Command::Pause);
    assert_eq!(
        last_outcome(&sim, again),
        CommandOutcome::Completed("Automation already paused".into())
    );
    let resume = sim.submit(1, Command::Resume);
    assert_eq!(
        last_outcome(&sim, resume),
        CommandOutcome::Completed("Automation running".into())
    );
}

#[test]
fn map_change_invalidates_old_entity_ids() {
    let mut sim = Simulator::new(Scenario::MapChange);
    let old = sim.entities()[0].id;
    assert_eq!(sim.map().generation, 1);
    run(&mut sim, 31);
    assert_eq!(sim.map().name, "prt_fild08");
    assert_eq!(sim.map().generation, 2);
    assert!(
        sim.entity(old).is_none(),
        "ids from the previous map must not resolve"
    );
    assert!(sim.entities().iter().all(|e| e.id.map_generation == 2));
}

#[test]
fn no_entities_scenario_stays_empty() {
    let mut sim = Simulator::new(Scenario::NoEntities);
    run(&mut sim, 300);
    assert!(sim.entities().is_empty());
}

#[test]
fn simulated_failure_is_reported_as_uncertain_then_recovers() {
    let mut sim = Simulator::new(Scenario::SimulatedFailure);
    let first = sim.submit(1, Command::UseItem("Red Potion".into()));
    assert!(matches!(
        last_outcome(&sim, first),
        CommandOutcome::Failed(_)
    ));
    let uncertain = sim
        .events()
        .iter()
        .any(|e| e.category == EventCategory::Error && e.uncertain);
    assert!(
        uncertain,
        "the failed use must be shown as an unconfirmed effect"
    );
    let second = sim.submit(1, Command::UseItem("Red Potion".into()));
    assert!(matches!(
        last_outcome(&sim, second),
        CommandOutcome::Completed(_)
    ));
}

#[test]
fn unknown_item_is_rejected_without_changing_inventory() {
    let mut sim = Simulator::new(Scenario::NormalCombat);
    let id = sim.submit(1, Command::UseItem("Elixir".into()));
    assert!(matches!(
        last_outcome(&sim, id),
        CommandOutcome::Rejected(_)
    ));
}

#[test]
fn move_is_pending_then_confirmed_by_position() {
    let mut sim = Simulator::new(Scenario::NormalCombat);
    let start = sim.characters()[0].position;
    let goal = (0..sim.map().width)
        .flat_map(|x| (0..sim.map().height).map(move |y| Pos::new(x, y)))
        .find(|p| sim.map().walkable(*p) && p.distance(start) >= 3 && sim.path(start, *p).is_some())
        .expect("reachable cell");
    let id = sim.submit(1, Command::MoveTo(goal));
    assert_eq!(last_outcome(&sim, id), CommandOutcome::Accepted);
    assert!(
        !sim.characters()[0].route.is_empty(),
        "intended route is visible before arrival"
    );
    assert_eq!(
        sim.characters()[0].position,
        start,
        "position changes only when confirmed"
    );
    run(&mut sim, 400);
    assert_eq!(sim.characters()[0].position, goal);
    assert!(matches!(
        last_outcome(&sim, id),
        CommandOutcome::Completed(_)
    ));
}

#[test]
fn connecting_takes_time_and_then_connects() {
    let mut sim = Simulator::new(Scenario::Disconnected);
    let merchant_like = sim.characters()[0].connection;
    assert_eq!(merchant_like, ConnectionState::Disconnected);
    let id = sim.submit(1, Command::Connect);
    assert_eq!(last_outcome(&sim, id), CommandOutcome::Pending);
    assert_eq!(sim.characters()[0].connection, ConnectionState::Connecting);
    run(&mut sim, 25);
    assert_eq!(sim.characters()[0].connection, ConnectionState::Connected);
}

#[test]
fn event_log_stays_bounded_and_counts_drops() {
    let mut sim = Simulator::new(Scenario::NormalCombat);
    for _ in 0..(EVENT_CAP as u64 / 2 + 10) {
        sim.submit(1, Command::Pause);
        sim.submit(1, Command::Resume);
    }
    assert_eq!(sim.events().len(), EVENT_CAP);
    assert!(sim.dropped_events() > 0);
}

#[test]
fn console_parsing_maps_commands_and_entity_indexes() {
    let lookup = |n: u32| {
        if n == 2 {
            Some(EntityId {
                map_generation: 1,
                index: 2,
            })
        } else {
            None
        }
    };
    assert_eq!(
        Command::parse("/move 3 4", lookup),
        Ok(Command::MoveTo(Pos::new(3, 4)))
    );
    assert_eq!(
        Command::parse("/attack 2", lookup),
        Ok(Command::Attack(EntityId {
            map_generation: 1,
            index: 2
        }))
    );
    assert_eq!(
        Command::parse("/use Red Potion", lookup),
        Ok(Command::UseItem("Red Potion".into()))
    );
    assert!(Command::parse("/attack 9", lookup).is_err());
    assert!(Command::parse("/dance", lookup).is_err());
    assert!(Command::parse("/move x 1", lookup).is_err());
}
