//! Navigation icons drawn with painter primitives, so they stay crisp at any scale and need no font.

use egui::{epaint::PathStroke, Color32, Painter, Pos2, Rect, Shape, Stroke, StrokeKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconKind {
    World,
    Automation,
    Sessions,
    Analytics,
    Diagnostics,
    Settings,
}

pub fn draw(painter: &Painter, rect: Rect, kind: IconKind, color: Color32) {
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.5;
    let stroke = Stroke::new(1.6, color);
    match kind {
        IconKind::World => {
            painter.circle_stroke(c, s * 0.7, stroke);
            painter.line_segment(
                [Pos2::new(c.x - s * 0.7, c.y), Pos2::new(c.x + s * 0.7, c.y)],
                stroke,
            );
            painter.add(Shape::Path(egui::epaint::PathShape::line(
                ellipse_points(c, s * 0.3, s * 0.7),
                PathStroke::new(1.4, color),
            )));
        }
        IconKind::Automation => {
            painter.circle_stroke(c, s * 0.45, stroke);
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::TAU / 6.0;
                let dir = egui::vec2(a.cos(), a.sin());
                painter.line_segment([c + dir * s * 0.55, c + dir * s * 0.8], stroke);
            }
        }
        IconKind::Sessions => {
            for dy in [-s * 0.45, s * 0.1] {
                let r = Rect::from_min_size(
                    Pos2::new(c.x - s * 0.6, c.y + dy),
                    egui::vec2(s * 1.2, s * 0.35),
                );
                painter.rect_stroke(r, 2.0, stroke, StrokeKind::Inside);
            }
        }
        IconKind::Analytics => {
            for (i, h) in [0.5, 0.9, 0.7].iter().enumerate() {
                let x = c.x - s * 0.6 + i as f32 * s * 0.5;
                let r = Rect::from_min_max(
                    Pos2::new(x, c.y + s * 0.7 - s * 1.4 * h),
                    Pos2::new(x + s * 0.3, c.y + s * 0.7),
                );
                painter.rect_filled(r, 1.0, color);
            }
        }
        IconKind::Diagnostics => {
            painter.circle_stroke(c, s * 0.75, stroke);
            painter.line_segment(
                [
                    Pos2::new(c.x, c.y - s * 0.35),
                    Pos2::new(c.x, c.y + s * 0.35),
                ],
                stroke,
            );
            painter.circle_filled(Pos2::new(c.x, c.y + s * 0.6), 1.4, color);
        }
        IconKind::Settings => {
            for (i, x) in [-0.5f32, 0.0, 0.5].iter().enumerate() {
                let px = c.x + x * s * 1.4;
                painter.line_segment(
                    [Pos2::new(px, c.y - s * 0.7), Pos2::new(px, c.y + s * 0.7)],
                    stroke,
                );
                let knob = [-0.3f32, 0.25, -0.1][i];
                painter.circle_filled(Pos2::new(px, c.y + knob * s), 2.6, color);
            }
        }
    }
}

fn ellipse_points(c: Pos2, rx: f32, ry: f32) -> Vec<Pos2> {
    (0..=24)
        .map(|i| {
            let a = i as f32 * std::f32::consts::TAU / 24.0;
            Pos2::new(c.x + rx * a.cos(), c.y + ry * a.sin())
        })
        .collect()
}
