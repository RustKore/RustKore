//! Application shell: navigation, session list, header, workspace, inspector, activity and status bar.

use std::time::Duration;

use egui::{Color32, Context, RichText, Ui};
use serde::{Deserialize, Serialize};

use crate::icons::{self, IconKind};
use crate::model::{
    AutomationState, Character, CharacterId, Command, CommandOutcome, ConnectionState, EntityKind,
    EventCategory,
};
use crate::sim::{Scenario, Simulator, STEP_MS};
use crate::source::DataSource;
use crate::theme;
use crate::world::{self, Camera, Layers, Pick};

const MAX_STEPS_PER_FRAME: u32 = 10;
const STORAGE_KEY: &str = "rustkore.playground.layout";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Area {
    #[default]
    World,
    Automation,
    Sessions,
    Analytics,
    Diagnostics,
    Settings,
}

impl Area {
    const ALL: [Area; 6] = [
        Area::World,
        Area::Automation,
        Area::Sessions,
        Area::Analytics,
        Area::Diagnostics,
        Area::Settings,
    ];

    fn title(self) -> &'static str {
        match self {
            Area::World => "World",
            Area::Automation => "Automation",
            Area::Sessions => "Sessions",
            Area::Analytics => "Analytics",
            Area::Diagnostics => "Diagnostics",
            Area::Settings => "Settings",
        }
    }

    fn icon(self) -> IconKind {
        match self {
            Area::World => IconKind::World,
            Area::Automation => IconKind::Automation,
            Area::Sessions => IconKind::Sessions,
            Area::Analytics => IconKind::Analytics,
            Area::Diagnostics => IconKind::Diagnostics,
            Area::Settings => IconKind::Settings,
        }
    }

    fn implemented(self) -> bool {
        self == Area::World
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Panels {
    pub sessions: bool,
    pub inspector: bool,
    pub activity: bool,
}

impl Default for Panels {
    fn default() -> Self {
        Panels {
            sessions: true,
            inspector: true,
            activity: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActivityTab {
    Activity,
    Chat,
    Console,
}

#[derive(Serialize, Deserialize, Default)]
struct SavedLayout {
    panels: Panels,
    layers: Layers,
}

pub struct PlaygroundApp {
    source: Simulator,
    scenario: Scenario,
    clock_running: bool,
    clock_carry_ms: u64,
    area: Area,
    panels: Panels,
    layers: Layers,
    camera: Camera,
    character: CharacterId,
    selection: Option<Pick>,
    activity_tab: ActivityTab,
    category_filter: Option<EventCategory>,
    search: String,
    console_input: String,
    console_error: Option<String>,
}

impl PlaygroundApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        scenario: Scenario,
        character: CharacterId,
    ) -> Self {
        theme::apply(&cc.egui_ctx);
        let saved: SavedLayout = cc
            .storage
            .and_then(|s| eframe::get_value(s, STORAGE_KEY))
            .unwrap_or_default();
        PlaygroundApp {
            source: Simulator::new(scenario),
            scenario,
            clock_running: true,
            clock_carry_ms: 0,
            area: Area::World,
            panels: saved.panels,
            layers: saved.layers,
            camera: Camera::default(),
            character,
            selection: None,
            activity_tab: ActivityTab::Activity,
            category_filter: None,
            search: String::new(),
            console_input: String::new(),
            console_error: None,
        }
    }

    fn set_scenario(&mut self, scenario: Scenario) {
        self.scenario = scenario;
        self.source = Simulator::new(scenario);
        self.selection = None;
        self.camera = Camera::default();
    }

    fn advance_clock(&mut self, ctx: &Context) {
        if !self.clock_running {
            return;
        }
        let dt_ms = (ctx.input(|i| i.stable_dt) * 1000.0).round() as u64;
        self.clock_carry_ms += dt_ms;
        let mut steps = 0;
        while self.clock_carry_ms >= STEP_MS && steps < MAX_STEPS_PER_FRAME {
            self.source.step();
            self.clock_carry_ms -= STEP_MS;
            steps += 1;
        }
        if steps == MAX_STEPS_PER_FRAME {
            self.clock_carry_ms = 0;
        }
        ctx.request_repaint_after(Duration::from_millis(STEP_MS));
    }

    fn character(&self) -> Option<&Character> {
        self.source
            .characters()
            .iter()
            .find(|c| c.id == self.character)
    }

    fn submit(&mut self, command: Command) {
        self.source.submit(self.character, command);
    }
}

impl eframe::App for PlaygroundApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.advance_clock(&ctx);

        egui::Panel::left("nav")
            .exact_size(theme::NAV_WIDTH)
            .resizable(false)
            .show(ui, |ui| self.nav(ui));
        egui::Panel::bottom("status")
            .exact_size(26.0)
            .resizable(false)
            .show(ui, |ui| self.status_bar(ui));
        egui::Panel::top("header")
            .resizable(false)
            .show(ui, |ui| self.header(ui));
        if self.area == Area::World {
            if self.panels.sessions {
                egui::Panel::left("sessions")
                    .default_size(230.0)
                    .min_size(180.0)
                    .resizable(true)
                    .show(ui, |ui| self.sessions(ui));
            }
            if self.panels.inspector {
                egui::Panel::right("inspector")
                    .default_size(290.0)
                    .min_size(220.0)
                    .resizable(true)
                    .show(ui, |ui| self.inspector(ui));
            }
            if self.panels.activity {
                egui::Panel::bottom("activity")
                    .default_size(150.0)
                    .min_size(110.0)
                    .resizable(true)
                    .show(ui, |ui| self.activity(ui));
            }
        }
        egui::CentralPanel::default().show(ui, |ui| {
            if self.area == Area::World {
                self.world(ui);
            } else {
                self.placeholder(ui);
            }
        });
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(
            storage,
            STORAGE_KEY,
            &SavedLayout {
                panels: self.panels,
                layers: self.layers,
            },
        );
    }
}

impl PlaygroundApp {
    fn nav(&mut self, ui: &mut Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(theme::SPACE_S);
            for area in Area::ALL {
                let selected = self.area == area;
                let (rect, response) =
                    ui.allocate_exact_size(egui::vec2(40.0, 40.0), egui::Sense::click());
                let fill = if selected {
                    theme::SURFACE
                } else {
                    Color32::TRANSPARENT
                };
                ui.painter().rect_filled(rect, 6.0, fill);
                if selected {
                    let bar = egui::Rect::from_min_max(
                        rect.left_top(),
                        egui::pos2(rect.left() + 3.0, rect.bottom()),
                    );
                    ui.painter().rect_filled(bar, 0.0, theme::ACCENT);
                }
                let color = if selected {
                    theme::TEXT
                } else {
                    theme::TEXT_MUTED
                };
                icons::draw(ui.painter(), rect.shrink(9.0), area.icon(), color);
                let label = if area.implemented() {
                    area.title().to_string()
                } else {
                    format!("{} (not implemented yet)", area.title())
                };
                let response = response.on_hover_text(label.clone());
                response.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Button, true, label.clone())
                });
                if response.clicked() {
                    self.area = area;
                }
                ui.add_space(4.0);
            }
        });
    }

    fn status_bar(&mut self, ui: &mut Ui) {
        ui.horizontal_centered(|ui| {
            ui.label(
                RichText::new(self.source.label())
                    .small()
                    .color(theme::BACKGROUND)
                    .background_color(theme::WARNING),
            );
            ui.label(
                RichText::new(format!("tick {}", self.source.tick()))
                    .small()
                    .color(theme::TEXT_MUTED),
            );
            ui.separator();
            ui.label(RichText::new("Scenario").small().color(theme::TEXT_MUTED));
            let mut chosen = self.scenario;
            egui::ComboBox::from_id_salt("scenario")
                .selected_text(chosen.label())
                .show_ui(ui, |ui| {
                    for s in Scenario::ALL {
                        ui.selectable_value(&mut chosen, s, s.label());
                    }
                });
            if chosen != self.scenario {
                self.set_scenario(chosen);
            }
            if ui
                .small_button("Restart")
                .on_hover_text("Restart the current scenario from its initial state")
                .clicked()
            {
                self.set_scenario(self.scenario);
            }
            let clock_label = if self.clock_running {
                "Pause clock"
            } else {
                "Resume clock"
            };
            if ui.small_button(clock_label).clicked() {
                self.clock_running = !self.clock_running;
            }
            ui.separator();
            let dropped = self.source.dropped_events();
            if dropped > 0 {
                ui.label(
                    RichText::new(format!("{dropped} old events dropped"))
                        .small()
                        .color(theme::WARNING),
                );
            }
        });
    }

    fn header(&mut self, ui: &mut Ui) {
        let Some(c) = self.character().cloned() else {
            ui.label("No character selected");
            return;
        };
        ui.horizontal_wrapped(|ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(44.0, 44.0), egui::Sense::hover());
            ui.painter().rect_filled(rect, 6.0, theme::SURFACE);
            ui.painter().rect_stroke(
                rect,
                6.0,
                egui::Stroke::new(1.0, theme::BORDER),
                egui::StrokeKind::Inside,
            );
            let initial = c.class.chars().next().unwrap_or('?').to_string();
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                initial,
                egui::FontId::proportional(20.0),
                theme::ACCENT,
            );
            ui.vertical(|ui| {
                ui.label(RichText::new(&c.name).strong().size(17.0));
                ui.label(
                    RichText::new(format!(
                        "{}  ·  Base Lv {}  ·  Job Lv {}",
                        c.class, c.base_level, c.job_level
                    ))
                    .small()
                    .color(theme::TEXT_MUTED),
                );
            });
            ui.add_space(12.0);
            bar(ui, "HP", c.hp, c.hp_max, hp_color(c.hp_ratio()));
            bar(ui, "SP", c.sp, c.sp_max, theme::INFO);
            if c.hp > 0 && c.hp_ratio() < 0.25 {
                ui.label(
                    RichText::new(" HP critical ")
                        .strong()
                        .color(theme::BACKGROUND)
                        .background_color(theme::DANGER),
                );
            }
        });
        ui.horizontal_wrapped(|ui| {
            let (text, color) = connection_text(c.connection);
            ui.label(RichText::new(text).color(color).strong());
            let (text, color) = automation_text(c.automation);
            ui.label(RichText::new(text).color(color).strong());
            ui.label(
                RichText::new(format!("· {}", c.activity))
                    .small()
                    .color(theme::TEXT_MUTED),
            );
            ui.add_space(8.0);
            match c.automation {
                AutomationState::Running => {
                    if ui.button("Pause automation").clicked() {
                        self.submit(Command::Pause);
                    }
                }
                _ => {
                    let enabled = c.connection == ConnectionState::Connected && c.hp > 0;
                    ui.add_enabled_ui(enabled, |ui| {
                        if ui.button("Resume automation").clicked() {
                            self.submit(Command::Resume);
                        }
                    });
                }
            }
            match c.connection {
                ConnectionState::Disconnected => {
                    if ui.button("Connect").clicked() {
                        self.submit(Command::Connect);
                    }
                }
                ConnectionState::Connecting => {
                    ui.add_enabled(false, egui::Button::new("Connecting..."));
                }
                ConnectionState::Connected => {
                    if ui.button("Disconnect").clicked() {
                        self.submit(Command::Disconnect);
                    }
                }
            }
        });
        ui.add_space(4.0);
    }

    fn sessions(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.heading("Sessions");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .small_button("Hide")
                    .on_hover_text("Hide the session list")
                    .clicked()
                {
                    self.panels.sessions = false;
                }
            });
        });
        ui.separator();
        let rows: Vec<Character> = self.source.characters().to_vec();
        for c in rows {
            let selected = c.id == self.character;
            let fill = if selected {
                theme::SURFACE
            } else {
                Color32::TRANSPARENT
            };
            let frame = egui::Frame::new()
                .fill(fill)
                .corner_radius(6.0)
                .inner_margin(egui::Margin::symmetric(10, 6));
            let inner = frame.show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&c.name).strong());
                    ui.label(
                        RichText::new(format!("{} · Lv {}", c.class, c.base_level))
                            .small()
                            .color(theme::TEXT_MUTED),
                    );
                });
                let (text, color) = connection_text(c.connection);
                ui.label(RichText::new(text).small().color(color));
                ui.label(
                    RichText::new(format!("HP {} / {}", c.hp, c.hp_max))
                        .small()
                        .color(theme::TEXT_MUTED),
                );
                ui.add(
                    egui::ProgressBar::new(c.hp_ratio())
                        .desired_width(ui.available_width())
                        .fill(hp_color(c.hp_ratio())),
                );
                ui.label(RichText::new(&c.activity).small().color(theme::TEXT_MUTED));
            });
            let response = ui.interact(
                inner.response.rect,
                ui.scope_id().with(("session", c.id)),
                egui::Sense::click(),
            );
            if selected {
                let bar = egui::Rect::from_min_max(
                    inner.response.rect.left_top(),
                    egui::pos2(
                        inner.response.rect.left() + 3.0,
                        inner.response.rect.bottom(),
                    ),
                );
                ui.painter().rect_filled(bar, 0.0, theme::ACCENT);
            }
            if response.clicked() {
                self.character = c.id;
                self.camera.follow = true;
                self.selection = None;
            }
            response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::Button, true, c.name.clone())
            });
            ui.add_space(4.0);
        }
    }

    fn world(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(&self.source.map().name).strong());
            ui.label(
                RichText::new(format!("generation {}", self.source.map().generation))
                    .small()
                    .color(theme::TEXT_MUTED),
            );
            ui.separator();
            ui.checkbox(&mut self.layers.terrain, "Terrain");
            ui.checkbox(&mut self.layers.monsters, "Monsters");
            ui.checkbox(&mut self.layers.npcs_and_portals, "NPCs and portals");
            ui.checkbox(&mut self.layers.items, "Items");
            ui.checkbox(&mut self.layers.route, "Route");
            ui.checkbox(&mut self.layers.coordinates, "Coordinates");
            ui.separator();
            if ui.small_button("−").on_hover_text("Zoom out").clicked() {
                self.camera.zoom = (self.camera.zoom / 1.2).max(0.6);
            }
            if ui.small_button("+").on_hover_text("Zoom in").clicked() {
                self.camera.zoom = (self.camera.zoom * 1.2).min(3.0);
            }
            if ui.small_button("Centre on character").clicked() {
                self.camera.follow = true;
            }
            ui.separator();
            ui.toggle_value(&mut self.panels.activity, "Activity");
            ui.toggle_value(&mut self.panels.inspector, "Inspector");
            ui.toggle_value(&mut self.panels.sessions, "Sessions");
        });
        ui.separator();
        let character = self.character().cloned();
        let picked = world::show(
            ui,
            &self.source,
            character.as_ref(),
            &self.layers,
            &mut self.camera,
            self.selection,
        );
        if let Some(p) = picked {
            self.selection = Some(p);
        }
    }

    fn inspector(&mut self, ui: &mut Ui) {
        ui.heading("Inspector");
        ui.separator();
        match self.selection {
            None => {
                ui.label(
                    RichText::new("Select a monster, item, NPC, portal or a map cell on the map.")
                        .color(theme::TEXT_MUTED),
                );
            }
            Some(Pick::Cell(p)) => {
                let walkable = self.source.map().walkable(p);
                ui.label(RichText::new("Map cell").small().color(theme::TEXT_MUTED));
                ui.label(format!("Position ({}, {})", p.x, p.y));
                ui.label(if walkable {
                    "Terrain: open"
                } else {
                    "Terrain: blocked"
                });
                if walkable && ui.button("Move here").clicked() {
                    self.submit(Command::MoveTo(p));
                }
            }
            Some(Pick::Entity(id)) => {
                match self.source.entity(id).cloned() {
                    None => {
                        ui.label(
                            RichText::new("No longer on this map")
                                .color(theme::WARNING)
                                .strong(),
                        );
                        ui.label("The entity was removed, or the map changed. Its id no longer resolves.");
                        if ui.button("Clear selection").clicked() {
                            self.selection = None;
                        }
                    }
                    Some(e) => {
                        ui.label(
                            RichText::new(e.kind.type_name())
                                .small()
                                .color(theme::TEXT_MUTED),
                        );
                        ui.label(RichText::new(e.kind.label()).strong().size(16.0));
                        ui.label(format!(
                            "Index #{} · map generation {}",
                            e.id.index, e.id.map_generation
                        ));
                        ui.label(format!("Position ({}, {})", e.position.x, e.position.y));
                        if let Some(c) = self.character() {
                            ui.label(format!(
                                "Distance from {}: {} cells",
                                c.name,
                                c.position.distance(e.position)
                            ));
                        }
                        if let EntityKind::Monster { hp, hp_max, .. } = e.kind {
                            ui.add(
                                egui::ProgressBar::new(hp as f32 / hp_max.max(1) as f32)
                                    .text(format!("HP {hp} / {hp_max}")),
                            );
                        }
                        ui.separator();
                        match e.kind {
                            EntityKind::Monster { .. } => {
                                if ui.button("Attack").clicked() {
                                    self.submit(Command::Attack(id));
                                }
                            }
                            EntityKind::Item { .. } => {
                                if ui.button("Pick up").clicked() {
                                    self.submit(Command::PickUp(id));
                                }
                            }
                            EntityKind::Npc { .. } => {
                                if ui.button("Talk").clicked() {
                                    self.submit(Command::Talk(id));
                                }
                            }
                            EntityKind::Portal { .. } => {
                                if ui.button("Use portal").clicked() {
                                    self.submit(Command::UsePortal(id));
                                }
                            }
                        }
                    }
                }
            }
        }
        ui.separator();
        ui.label(
            RichText::new("Last result")
                .small()
                .color(theme::TEXT_MUTED),
        );
        match self
            .source
            .records()
            .iter()
            .rev()
            .find(|r| r.character == self.character)
        {
            Some(r) => {
                ui.label(&r.label);
                let (text, color) = outcome_text(&r.outcome);
                ui.label(RichText::new(text).color(color));
            }
            None => {
                ui.label(RichText::new("No commands yet").color(theme::TEXT_MUTED));
            }
        }
        if let Some(c) = self.character() {
            ui.separator();
            ui.label(RichText::new("Inventory").small().color(theme::TEXT_MUTED));
            if c.inventory.is_empty() {
                ui.label(RichText::new("Empty").color(theme::TEXT_MUTED));
            }
            for item in &c.inventory {
                ui.label(format!("{} × {}", item.name, item.amount));
            }
        }
    }

    fn activity(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.activity_tab, ActivityTab::Activity, "Activity");
            ui.selectable_value(&mut self.activity_tab, ActivityTab::Chat, "Chat");
            ui.selectable_value(&mut self.activity_tab, ActivityTab::Console, "Console");
        });
        ui.separator();
        match self.activity_tab {
            ActivityTab::Activity => self.activity_list(ui),
            ActivityTab::Chat => self.chat_list(ui),
            ActivityTab::Console => self.console(ui),
        }
    }

    fn activity_list(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("category")
                .selected_text(self.category_filter.map_or("All categories", |c| c.label()))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.category_filter, None, "All categories");
                    for c in EventCategory::ALL {
                        ui.selectable_value(&mut self.category_filter, Some(c), c.label());
                    }
                });
            ui.add(
                egui::TextEdit::singleline(&mut self.search)
                    .hint_text("Filter messages")
                    .desired_width(200.0),
            );
        });
        let needle = self.search.to_lowercase();
        let rows: Vec<crate::model::Event> = self
            .source
            .events()
            .iter()
            .filter(|e| self.category_filter.is_none_or(|c| e.category == c))
            .filter(|e| needle.is_empty() || e.message.to_lowercase().contains(&needle))
            .filter(|e| {
                e.character == self.character
                    || self.category_filter.is_some()
                    || !needle.is_empty()
            })
            .cloned()
            .collect();
        if rows.is_empty() {
            ui.label(
                RichText::new("No events yet for this view. Start a command or change the filter.")
                    .color(theme::TEXT_MUTED),
            );
        }
        let row_height = theme::ROW_HEIGHT;
        egui::ScrollArea::vertical()
            .stick_to_bottom(true)
            .auto_shrink([false, false])
            .show_rows(ui, row_height, rows.len(), |ui, range| {
                for e in &rows[range] {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("{:>6}", e.tick))
                                .monospace()
                                .small()
                                .color(theme::TEXT_MUTED),
                        );
                        ui.label(
                            RichText::new(e.category.label())
                                .small()
                                .color(category_color(e.category))
                                .strong(),
                        );
                        let text = RichText::new(&e.message);
                        ui.label(if e.uncertain {
                            text.color(theme::WARNING)
                        } else {
                            text
                        });
                        if e.uncertain {
                            ui.label(RichText::new("unconfirmed").small().color(theme::WARNING));
                        }
                    });
                }
            });
    }

    fn chat_list(&mut self, ui: &mut Ui) {
        let rows: Vec<crate::model::ChatMessage> = self.source.chat().iter().cloned().collect();
        egui::ScrollArea::vertical()
            .stick_to_bottom(true)
            .auto_shrink([false, false])
            .show_rows(ui, theme::ROW_HEIGHT, rows.len(), |ui, range| {
                for m in &rows[range] {
                    ui.horizontal(|ui| {
                        let channel = match m.channel {
                            crate::model::ChatChannel::Public => "Public",
                            crate::model::ChatChannel::Party => "Party",
                        };
                        ui.label(RichText::new(channel).small().color(theme::TEXT_MUTED));
                        ui.label(RichText::new(format!("{}:", m.author)).strong());
                        ui.label(&m.text);
                    });
                }
            });
    }

    fn console(&mut self, ui: &mut Ui) {
        egui::ScrollArea::vertical()
            .stick_to_bottom(true)
            .max_height((ui.available_height() - 34.0).max(40.0))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let records: Vec<crate::model::CommandRecord> = self
                    .source
                    .records()
                    .iter()
                    .filter(|r| r.character == self.character)
                    .cloned()
                    .collect();
                for r in records
                    .iter()
                    .rev()
                    .take(60)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("> {}", r.label)).monospace());
                        let (text, color) = outcome_text(&r.outcome);
                        ui.label(RichText::new(text).color(color));
                    });
                }
                if let Some(err) = &self.console_error {
                    ui.label(RichText::new(err).color(theme::DANGER));
                }
            });
        ui.horizontal(|ui| {
            ui.label(RichText::new("/").monospace().color(theme::TEXT_MUTED));
            let edit = ui.add(
                egui::TextEdit::singleline(&mut self.console_input)
                    .desired_width(ui.available_width() - 70.0)
                    .hint_text("help, move 12 10, attack 3, use Red Potion"),
            );
            let send = ui.button("Send").clicked();
            let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if send || enter {
                self.run_console_line();
                edit.request_focus();
            }
        });
    }

    fn run_console_line(&mut self) {
        let line = std::mem::take(&mut self.console_input);
        if line.trim().is_empty() {
            return;
        }
        let source = &self.source;
        let lookup = |n: u32| {
            let id = crate::model::EntityId {
                map_generation: source.map().generation,
                index: n,
            };
            source.entity(id).map(|_| id)
        };
        match Command::parse(&line, lookup) {
            Ok(cmd) => {
                self.console_error = None;
                self.submit(cmd);
            }
            Err(e) => self.console_error = Some(e),
        }
    }

    fn placeholder(&mut self, ui: &mut Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(80.0);
            ui.heading(self.area.title());
            ui.label(
                RichText::new("Not implemented in this playground yet.").color(theme::TEXT_MUTED),
            );
            ui.label(
                RichText::new("Nothing in this area is connected to data.")
                    .color(theme::TEXT_MUTED),
            );
        });
    }
}

fn bar(ui: &mut Ui, label: &str, value: u32, max: u32, color: Color32) {
    ui.vertical(|ui| {
        ui.label(
            RichText::new(format!("{label} {value} / {max}"))
                .small()
                .color(theme::TEXT_MUTED),
        );
        let ratio = if max == 0 {
            0.0
        } else {
            value as f32 / max as f32
        };
        ui.add(
            egui::ProgressBar::new(ratio.clamp(0.0, 1.0))
                .desired_width(150.0)
                .fill(color),
        );
    });
}

fn hp_color(ratio: f32) -> Color32 {
    if ratio < 0.25 {
        theme::DANGER
    } else if ratio < 0.5 {
        theme::WARNING
    } else {
        theme::SUCCESS
    }
}

fn connection_text(state: ConnectionState) -> (&'static str, Color32) {
    match state {
        ConnectionState::Connected => ("Connected", theme::SUCCESS),
        ConnectionState::Connecting => ("Connecting", theme::INFO),
        ConnectionState::Disconnected => ("Disconnected", theme::TEXT_MUTED),
    }
}

fn automation_text(state: AutomationState) -> (&'static str, Color32) {
    match state {
        AutomationState::Running => ("Automation running", theme::SUCCESS),
        AutomationState::Paused => ("Automation paused", theme::WARNING),
        AutomationState::Stopped => ("Automation stopped", theme::TEXT_MUTED),
    }
}

fn category_color(category: EventCategory) -> Color32 {
    match category {
        EventCategory::Combat => theme::DANGER,
        EventCategory::Loot => theme::ACCENT,
        EventCategory::Movement => theme::INFO,
        EventCategory::Connection => theme::TEXT_MUTED,
        EventCategory::Automation => theme::SUCCESS,
        EventCategory::Error => theme::DANGER,
        EventCategory::System => theme::TEXT_MUTED,
    }
}

fn outcome_text(outcome: &CommandOutcome) -> (String, Color32) {
    match outcome {
        CommandOutcome::Pending => ("pending".into(), theme::INFO),
        CommandOutcome::Accepted => ("accepted".into(), theme::INFO),
        CommandOutcome::Completed(m) => (format!("completed: {m}"), theme::SUCCESS),
        CommandOutcome::Rejected(m) => (format!("rejected: {m}"), theme::WARNING),
        CommandOutcome::Failed(m) => (format!("failed: {m}"), theme::DANGER),
    }
}
