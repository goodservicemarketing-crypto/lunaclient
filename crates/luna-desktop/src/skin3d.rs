use crate::theme::{MUTED, PURPLE, SURFACE_2, VIOLET, WHITE};
use egui::{Color32, Painter, Pos2, Rect, Sense, Stroke, Vec2};

pub struct SkinPreviewState {
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: f32,
    pub cape_enabled: bool,
    pub cape_color: Color32,
    pub wings_enabled: bool,
    pub hat_enabled: bool,
}

impl Default for SkinPreviewState {
    fn default() -> Self {
        Self {
            yaw: 0.42,
            pitch: -0.10,
            zoom: 1.0,
            cape_enabled: true,
            cape_color: PURPLE,
            wings_enabled: false,
            hat_enabled: false,
        }
    }
}

#[derive(Clone, Copy)]
struct Vec3 {
    x: f32,
    y: f32,
    z: f32,
}

struct Face {
    pts: [Pos2; 4],
    depth: f32,
    color: Color32,
}

pub fn render_skin_viewer(ui: &mut egui::Ui, state: &mut SkinPreviewState, username: &str, size: Vec2) {
    let (rect, response) = ui.allocate_exact_size(size, Sense::drag());
    if response.dragged() {
        let delta = response.drag_delta();
        state.yaw += delta.x * 0.012;
        state.pitch = (state.pitch + delta.y * 0.010).clamp(-0.85, 0.65);
    }

    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 12.0, SURFACE_2);
    painter.rect_stroke(
        rect,
        12.0,
        Stroke::new(1.0, Color32::from_rgba_premultiplied(246, 244, 252, 20)),
        egui::StrokeKind::Inside,
    );

    // Subtle platform disc
    let center = rect.center();
    painter.circle_filled(
        Pos2::new(center.x, rect.bottom() - 48.0),
        74.0 * state.zoom,
        Color32::from_rgba_premultiplied(117, 69, 232, 34),
    );

    let cy = state.yaw.cos();
    let sy = state.yaw.sin();
    let cx = state.pitch.cos();
    let sx = state.pitch.sin();
    let project = |v: Vec3| -> (Pos2, f32) {
        let x1 = v.x * cy - v.z * sy;
        let z1 = v.x * sy + v.z * cy;
        let y1 = v.y * cx - z1 * sx;
        let z2 = v.y * sx + z1 * cx;
        let scale = (280.0 * state.zoom) / (450.0 + z2);
        (Pos2::new(center.x + x1 * scale, center.y + 8.0 + y1 * scale), z2)
    };

    let mut faces: Vec<Face> = Vec::with_capacity(64);
    let mut push_box = |bx: f32, by: f32, bz: f32, bw: f32, bh: f32, bd: f32, colors: [Color32; 6]| {
        let hx = bw * 0.5;
        let hy = bh * 0.5;
        let hz = bd * 0.5;
        let verts = [
            project(Vec3 { x: bx - hx, y: by - hy, z: bz + hz }),
            project(Vec3 { x: bx + hx, y: by - hy, z: bz + hz }),
            project(Vec3 { x: bx + hx, y: by + hy, z: bz + hz }),
            project(Vec3 { x: bx - hx, y: by + hy, z: bz + hz }),
            project(Vec3 { x: bx - hx, y: by - hy, z: bz - hz }),
            project(Vec3 { x: bx + hx, y: by - hy, z: bz - hz }),
            project(Vec3 { x: bx + hx, y: by + hy, z: bz - hz }),
            project(Vec3 { x: bx - hx, y: by + hy, z: bz - hz }),
        ];
        let quads: [[usize; 4]; 6] = [
            [0, 1, 2, 3],
            [5, 4, 7, 6],
            [4, 0, 3, 7],
            [1, 5, 6, 2],
            [4, 5, 1, 0],
            [3, 2, 6, 7],
        ];
        for (i, q) in quads.iter().enumerate() {
            let depth = (verts[q[0]].1 + verts[q[1]].1 + verts[q[2]].1 + verts[q[3]].1) * 0.25;
            faces.push(Face {
                pts: [verts[q[0]].0, verts[q[1]].0, verts[q[2]].0, verts[q[3]].0],
                depth,
                color: colors[i],
            });
        }
    };

    // Head
    push_box(0.0, -98.0, 0.0, 50.0, 50.0, 50.0, [
        Color32::from_rgb(217, 177, 145),
        Color32::from_rgb(58, 43, 36),
        Color32::from_rgb(198, 158, 125),
        Color32::from_rgb(198, 158, 125),
        Color32::from_rgb(68, 50, 42),
        Color32::from_rgb(184, 142, 109),
    ]);
    // Torso
    push_box(0.0, -36.0, 0.0, 50.0, 74.0, 26.0, [
        Color32::from_rgb(42, 36, 62),
        Color32::from_rgb(30, 26, 46),
        Color32::from_rgb(34, 30, 51),
        Color32::from_rgb(34, 30, 51),
        Color32::from_rgb(52, 46, 76),
        Color32::from_rgb(23, 20, 38),
    ]);
    // Arms
    for side in [-37.0_f32, 37.0_f32] {
        push_box(side, -36.0, 0.0, 22.0, 72.0, 22.0, [
            Color32::from_rgb(42, 36, 62),
            Color32::from_rgb(30, 26, 46),
            Color32::from_rgb(49, 43, 72),
            Color32::from_rgb(49, 43, 72),
            Color32::from_rgb(52, 46, 76),
            Color32::from_rgb(217, 177, 145),
        ]);
    }
    // Legs
    for side in [-13.0_f32, 13.0_f32] {
        push_box(side, 38.0, 0.0, 22.0, 74.0, 22.0, [
            Color32::from_rgb(25, 22, 36),
            Color32::from_rgb(19, 16, 29),
            Color32::from_rgb(31, 27, 46),
            Color32::from_rgb(31, 27, 46),
            Color32::from_rgb(25, 22, 36),
            Color32::from_rgb(14, 12, 22),
        ]);
    }

    if state.cape_enabled {
        push_box(0.0, -24.0, -20.0, 48.0, 92.0, 4.0, [
            state.cape_color,
            Color32::from_rgb(92, 51, 198),
            VIOLET,
            VIOLET,
            VIOLET,
            Color32::from_rgb(71, 37, 163),
        ]);
    }
    if state.hat_enabled {
        push_box(0.0, -130.0, 0.0, 56.0, 12.0, 56.0, [
            PURPLE,
            Color32::from_rgb(90, 49, 194),
            VIOLET,
            VIOLET,
            VIOLET,
            Color32::from_rgb(59, 30, 135),
        ]);
    }
    if state.wings_enabled {
        for side in [-44.0_f32, 44.0_f32] {
            push_box(side, -42.0, -22.0, 36.0, 54.0, 3.0, [
                Color32::from_rgba_premultiplied(154, 105, 255, 190),
                Color32::from_rgba_premultiplied(117, 69, 232, 175),
                VIOLET,
                VIOLET,
                VIOLET,
                PURPLE,
            ]);
        }
    }

    faces.sort_by(|a, b| b.depth.partial_cmp(&a.depth).unwrap_or(std::cmp::Ordering::Equal));
    for f in faces {
        painter.add(egui::Shape::convex_polygon(
            f.pts.to_vec(),
            f.color,
            Stroke::new(0.8, Color32::from_rgba_premultiplied(246, 244, 252, 22)),
        ));
    }

    // Username tag
    let tag_rect = Rect::from_center_size(Pos2::new(center.x, rect.top() + 22.0), Vec2::new(150.0, 24.0));
    painter.rect_filled(tag_rect, 6.0, Color32::from_rgba_premultiplied(17, 16, 26, 210));
    painter.text(
        tag_rect.center(),
        egui::Align2::CENTER_CENTER,
        username,
        egui::FontId::proportional(12.5),
        WHITE,
    );
    painter.text(
        Pos2::new(center.x, rect.bottom() - 14.0),
        egui::Align2::CENTER_CENTER,
        "Drag to rotate",
        egui::FontId::proportional(11.0),
        MUTED,
    );
}

pub fn draw_luna_logo(painter: &Painter, origin: Pos2, size: f32) {
    let rect = Rect::from_min_size(origin, Vec2::splat(size));
    painter.rect_filled(rect, size * 0.24, Color32::from_rgb(17, 16, 26));
    painter.rect_stroke(rect, size * 0.24, Stroke::new(1.5, VIOLET), egui::StrokeKind::Inside);
    let c = rect.center();
    painter.circle_filled(Pos2::new(c.x - size * 0.04, c.y + size * 0.02), size * 0.29, VIOLET);
    painter.circle_filled(
        Pos2::new(c.x + size * 0.08, c.y - size * 0.06),
        size * 0.24,
        Color32::from_rgb(17, 16, 26),
    );
    let spark = Pos2::new(c.x + size * 0.17, c.y - size * 0.12);
    let d = size * 0.075;
    painter.add(egui::Shape::convex_polygon(
        vec![
            Pos2::new(spark.x, spark.y - d),
            Pos2::new(spark.x + d, spark.y),
            Pos2::new(spark.x, spark.y + d),
            Pos2::new(spark.x - d, spark.y),
        ],
        WHITE,
        Stroke::NONE,
    ));
}
