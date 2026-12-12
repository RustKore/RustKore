//! Tactical map canvas: terrain, entities, routes and selection.

use egui::{Align2, FontId, Pos2, Rect, Sense, Stroke, Ui, Vec2};

use crate::model::{Character, ConnectionState, Entity, EntityId, EntityKind, Pos};
use crate::source::DataSource;
use crate::theme;

const BASE_CELL: f32 = 14.0;
const MIN_ZOOM: f32 = 0.6;
const MAX_ZOOM: f32 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Layers {
    pub terrain: bool,
    pub monsters: bool,
    pub npcs_and_portals: bool,
    pub items: bool,
    pub route: bool,
    pub coordinates: bool,
}

impl Default for Layers {
    fn default() -> Self {
        Layers {
            terrain: true,
            monsters: true,
            npcs_and_portals: true,
            items: true,
            route: true,
            coordinates: false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Camera {
    pub zoom: f32,
    /// Map cell at the centre of the canvas.
    pub center: Vec2,
    /// When true the view follows the selected character until the user pans.
    pub follow: bool,
}

impl Default for Camera {
    fn default() -> Self {
        Camera {
            zoom: 1.0,
            center: Vec2::new(12.0, 12.0),
            follow: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    Entity(EntityId),
    Cell(Pos),
}

pub fn show(
    ui: &mut Ui,
    source: &dyn DataSource,
    character: Option<&Character>,
    layers: &Layers,
    camera: &mut Camera,
    selection: Option<Pick>,
) -> Option<Pick> {
    let map = source.map();
    let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, theme::BACKGROUND);

    if camera.follow {
        if let Some(c) = character {
            camera.center = Vec2::new(c.position.x as f32 + 0.5, c.position.y as f32 + 0.5);
        }
    }
    clamp_center(camera, rect, map.width, map.height);
    if response.dragged() {
        let cell = BASE_CELL * camera.zoom;
        camera.center -= response.drag_delta() / cell;
        camera.follow = false;
    }
    if response.hovered() {
        let scroll = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll != 0.0 {
            camera.zoom = (camera.zoom * (1.0 + scroll * 0.002)).clamp(MIN_ZOOM, MAX_ZOOM);
        }
    }

    let cell = BASE_CELL * camera.zoom;
    let origin = rect.center() - camera.center * cell;
    let to_screen = |p: Pos| origin + Vec2::new(p.x as f32 * cell, p.y as f32 * cell);
    let visible_x = ((rect.left() - origin.x) / cell).floor().max(0.0) as i32;
    let visible_y = ((rect.top() - origin.y) / cell).floor().max(0.0) as i32;
    let end_x = (((rect.right() - origin.x) / cell).ceil() as i32).min(map.width - 1);
    let end_y = (((rect.bottom() - origin.y) / cell).ceil() as i32).min(map.height - 1);

    if layers.terrain {
        for y in visible_y..=end_y {
            for x in visible_x..=end_x {
                let p = Pos::new(x, y);
                let color = if map.walkable(p) {
                    theme::CELL_OPEN
                } else {
                    theme::CELL_WALL
                };
                let r = Rect::from_min_size(to_screen(p), Vec2::splat(cell - 1.0));
                painter.rect_filled(r, 0.0, color);
            }
        }
    }

    if layers.coordinates && cell >= 10.0 {
        let font = FontId::monospace(10.0);
        for x in (visible_x..=end_x).filter(|x| x % 5 == 0) {
            painter.text(
                to_screen(Pos::new(x, visible_y)) + Vec2::new(2.0, 0.0),
                Align2::LEFT_TOP,
                x.to_string(),
                font.clone(),
                theme::TEXT_MUTED,
            );
        }
        for y in (visible_y..=end_y).filter(|y| y % 5 == 0) {
            painter.text(
                to_screen(Pos::new(visible_x, y)) + Vec2::new(2.0, 0.0),
                Align2::LEFT_TOP,
                y.to_string(),
                font.clone(),
                theme::TEXT_MUTED,
            );
        }
    }

    let centre = |p: Pos| to_screen(p) + Vec2::splat(cell * 0.5 - 0.5);

    if layers.route {
        if let Some(c) = character {
            let mut last = c.position;
            for step in &c.route {
                painter.line_segment(
                    [centre(last), centre(*step)],
                    Stroke::new(1.5, theme::INFO.gamma_multiply(0.8)),
                );
                last = *step;
            }
            if let Some(end) = c.route.last() {
                let r = Rect::from_center_size(centre(*end), Vec2::splat(cell * 0.7));
                painter.rect_stroke(
                    r,
                    0.0,
                    Stroke::new(1.5, theme::INFO),
                    egui::StrokeKind::Inside,
                );
            }
        }
    }

    for entity in source.entities() {
        let show = match entity.kind {
            EntityKind::Monster { .. } => layers.monsters,
            EntityKind::Npc { .. } | EntityKind::Portal { .. } => layers.npcs_and_portals,
            EntityKind::Item { .. } => layers.items,
        };
        if show {
            draw_entity(
                &painter,
                entity,
                centre(entity.position),
                cell,
                cell >= 10.0,
            );
        }
    }

    for c in source.characters() {
        if c.connection == ConnectionState::Disconnected {
            continue;
        }
        let color = match c.class {
            "Knight" => theme::ACCENT,
            "Priest" => theme::SUCCESS,
            _ => theme::TEXT_MUTED,
        };
        let at = centre(c.position);
        painter.circle_filled(at, cell * 0.42, color);
        painter.circle_stroke(at, cell * 0.42, Stroke::new(1.0, theme::BACKGROUND));
        let selected = character.is_some_and(|s| s.id == c.id);
        if selected || camera.zoom >= 2.0 {
            painter.text(
                at + Vec2::new(0.0, -cell * 0.9),
                Align2::CENTER_BOTTOM,
                &c.name,
                FontId::proportional(11.0),
                theme::TEXT,
            );
        }
    }

    if let Some(pick) = selection {
        let p = match pick {
            Pick::Cell(p) => p,
            Pick::Entity(id) => source
                .entity(id)
                .map(|e| e.position)
                .unwrap_or(Pos::new(-10, -10)),
        };
        let r = Rect::from_min_size(to_screen(p), Vec2::splat(cell - 1.0));
        painter.rect_stroke(
            r.expand(2.0),
            2.0,
            Stroke::new(2.0, theme::WARNING),
            egui::StrokeKind::Outside,
        );
    }

    if let Some(hover) = response.hover_pos() {
        let p = Pos::new(
            ((hover.x - origin.x) / cell).floor() as i32,
            ((hover.y - origin.y) / cell).floor() as i32,
        );
        if map.in_bounds(p) {
            response.clone().on_hover_text_at_pointer(format!(
                "({}, {}) {}",
                p.x,
                p.y,
                if map.walkable(p) { "open" } else { "blocked" }
            ));
        }
    }

    if response.clicked() {
        if let Some(pointer) = response.interact_pointer_pos() {
            let p = Pos::new(
                ((pointer.x - origin.x) / cell).floor() as i32,
                ((pointer.y - origin.y) / cell).floor() as i32,
            );
            return Some(pick_at(source, p));
        }
    }
    None
}

/// Keeps the view inside the map, so there is no empty margin when the map fits the canvas.
fn clamp_center(camera: &mut Camera, rect: Rect, width: i32, height: i32) {
    let cell = BASE_CELL * camera.zoom;
    let half = rect.size() / (2.0 * cell);
    let clamp_axis = |value: f32, half: f32, size: i32| {
        let size = size as f32;
        if half * 2.0 >= size {
            size / 2.0
        } else {
            value.clamp(half, size - half)
        }
    };
    camera.center = Vec2::new(
        clamp_axis(camera.center.x, half.x, width),
        clamp_axis(camera.center.y, half.y, height),
    );
}

fn pick_at(source: &dyn DataSource, p: Pos) -> Pick {
    let mut best: Option<&Entity> = None;
    for e in source.entities() {
        if e.position == p {
            let rank = |k: &EntityKind| match k {
                EntityKind::Monster { .. } => 0,
                EntityKind::Item { .. } => 1,
                EntityKind::Npc { .. } => 2,
                EntityKind::Portal { .. } => 3,
            };
            if best.is_none_or(|b| rank(&e.kind) < rank(&b.kind)) {
                best = Some(e);
            }
        }
    }
    best.map(|e| Pick::Entity(e.id)).unwrap_or(Pick::Cell(p))
}

fn draw_entity(painter: &egui::Painter, entity: &Entity, at: Pos2, cell: f32, label: bool) {
    let r = cell * 0.32;
    let (color, shape_is_ring) = match entity.kind {
        EntityKind::Monster { .. } => (theme::DANGER, false),
        EntityKind::Item { .. } => (theme::WARNING, false),
        EntityKind::Npc { .. } => (theme::INFO, false),
        EntityKind::Portal { .. } => (theme::SUCCESS, true),
    };
    match entity.kind {
        EntityKind::Npc { .. } => {
            painter.rect_filled(
                egui::Rect::from_center_size(at, Vec2::splat(r * 2.0)),
                1.0,
                color,
            );
        }
        _ if shape_is_ring => {
            painter.circle_stroke(at, r * 1.2, Stroke::new(2.0, color));
        }
        _ => {
            painter.circle_filled(at, r, color);
        }
    }
    if label {
        let text = format!("#{}", entity.id.index);
        painter.text(
            at + Vec2::new(0.0, -cell * 0.55),
            Align2::CENTER_BOTTOM,
            text,
            FontId::monospace(10.0),
            theme::TEXT_MUTED,
        );
    }
}
