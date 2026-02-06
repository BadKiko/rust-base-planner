use macroquad::prelude::*;
use macroquad::models::Vertex as MVertex;
use crate::types::*;
use crate::building::*;

pub struct Renderer {
    pub font: Font,
}

impl Renderer {
    pub async fn new() -> Self {
        let font = load_ttf_font("assets/DejaVuSans.ttf").await.unwrap();
        Self { font }
    }

    pub fn draw_tri(p1: Vec3, p2: Vec3, p3: Vec3, color: Color) {
        let vertices = vec![
            MVertex { position: p1, uv: Vec2::ZERO, color: color.into() },
            MVertex { position: p2, uv: Vec2::ZERO, color: color.into() },
            MVertex { position: p3, uv: Vec2::ZERO, color: color.into() },
        ];
        let mesh = Mesh { vertices, indices: vec![0, 1, 2], texture: None };
        draw_mesh(&mesh);
    }

    pub fn draw_quad(p1: Vec3, p2: Vec3, p3: Vec3, p4: Vec3, color: Color) {
        Self::draw_tri(p1, p2, p3, color);
        Self::draw_tri(p1, p3, p4, color);
    }

    pub fn draw_foundation(&self, f: &Foundation, alpha: f32, raid_mode: bool) {
        let verts = f.get_vertices_2d();
        let base_color = tier_color(f.tier);
        
        let hp_factor = f.hp_percent();
        let damage_tint = if raid_mode { (1.0 - hp_factor) * 0.4 } else { 0.0 };
        
        let color = Color::new(
            (base_color.r + damage_tint).min(1.0),
            base_color.g * hp_factor.max(0.4),
            base_color.b * hp_factor.max(0.4),
            alpha,
        );
        let dark_color = Color::new(color.r * 0.7, color.g * 0.7, color.b * 0.7, alpha);
        let edge_color = Color::new(0.95, 0.95, 1.0, 1.0);

        let n = verts.len();
        let y_base = f.position.y;
        let y_top = y_base + FLOOR_HEIGHT;

        let mut top_verts: Vec<Vec3> = Vec::new();
        let mut bottom_verts: Vec<Vec3> = Vec::new();
        
        for v in &verts {
            top_verts.push(Vec3::new(v.x, y_top, v.y));
            bottom_verts.push(Vec3::new(v.x, y_base, v.y));
        }

        match f.foundation_type {
            FoundationType::Square => {
                Self::draw_quad(top_verts[0], top_verts[1], top_verts[2], top_verts[3], color);
                Self::draw_quad(bottom_verts[3], bottom_verts[2], bottom_verts[1], bottom_verts[0], dark_color);
            }
            FoundationType::Triangle => {
                Self::draw_tri(top_verts[0], top_verts[1], top_verts[2], color);
                Self::draw_tri(bottom_verts[2], bottom_verts[1], bottom_verts[0], dark_color);
            }
        }

        for i in 0..n {
            let next = (i + 1) % n;
            Self::draw_quad(bottom_verts[i], bottom_verts[next], top_verts[next], top_verts[i], dark_color);
        }

        let offset = Vec3::Y * 0.01;
        for i in 0..n {
            let next = (i + 1) % n;
            draw_line_3d(top_verts[i] + offset, top_verts[next] + offset, edge_color);
            draw_line_3d(bottom_verts[i] - offset, bottom_verts[next] - offset, edge_color);
            draw_line_3d(bottom_verts[i], top_verts[i], edge_color);
        }

        for v in &top_verts {
            draw_sphere(*v + offset, 0.05, None, edge_color);
        }
    }

    pub fn draw_wall(&self, w: &Wall, alpha: f32, raid_mode: bool) {
        let base_color = tier_color(w.tier);
        let hp_factor = w.hp_percent();
        let damage_tint = if raid_mode { (1.0 - hp_factor) * 0.4 } else { 0.0 };

        let color = Color::new(
            (base_color.r + damage_tint).min(1.0),
            base_color.g * hp_factor.max(0.4),
            base_color.b * hp_factor.max(0.4),
            alpha,
        );
        let dark_color = Color::new(color.r * 0.8, color.g * 0.8, color.b * 0.8, alpha);
        let edge_color = Color::new(0.95, 0.95, 1.0, 1.0);

        let half_width = EDGE_SIZE / 2.0;
        let height = match w.wall_type {
            WallType::HalfWall => WALL_HEIGHT / 2.0,
            _ => WALL_HEIGHT,
        };
        let thickness = 0.08;

        let cos = w.rotation.cos();
        let sin = w.rotation.sin();
        
        let dir = Vec3::new(cos, 0.0, sin);
        let normal = Vec3::new(-sin, 0.0, cos) * thickness;

        let base_y = w.position.y;
        let top_y = base_y + height;

        let p1 = w.position - dir * half_width - normal;
        let p2 = w.position + dir * half_width - normal;
        let p3 = w.position + dir * half_width + normal;
        let p4 = w.position - dir * half_width + normal;

        let bottom = [
            Vec3::new(p1.x, base_y, p1.z),
            Vec3::new(p2.x, base_y, p2.z),
            Vec3::new(p3.x, base_y, p3.z),
            Vec3::new(p4.x, base_y, p4.z),
        ];
        let top = [
            Vec3::new(p1.x, top_y, p1.z),
            Vec3::new(p2.x, top_y, p2.z),
            Vec3::new(p3.x, top_y, p3.z),
            Vec3::new(p4.x, top_y, p4.z),
        ];

        match w.wall_type {
            WallType::DoorFrame => {
                let door_width = 0.45;
                let door_height = height * 0.85;
                self.draw_wall_with_hole(bottom, top, color, dark_color, door_width, door_height, base_y);
            }
            WallType::WindowFrame => {
                let window_width = 0.35;
                let window_height = 0.5;
                let window_base = base_y + height * 0.35;
                self.draw_wall_with_window(bottom, top, color, dark_color, window_width, window_height, window_base);
            }
            _ => {
                Self::draw_quad(bottom[0], bottom[1], top[1], top[0], color);
                Self::draw_quad(bottom[2], bottom[3], top[3], top[2], color);
                Self::draw_quad(bottom[1], bottom[2], top[2], top[1], dark_color);
                Self::draw_quad(bottom[3], bottom[0], top[0], top[3], dark_color);
                Self::draw_quad(top[0], top[1], top[2], top[3], color);
            }
        }

        for i in 0..4 {
            draw_line_3d(bottom[i], top[i], edge_color);
            draw_line_3d(top[i], top[(i + 1) % 4], edge_color);
            draw_line_3d(bottom[i], bottom[(i + 1) % 4], edge_color);
        }
    }

    fn draw_wall_with_hole(&self, bottom: [Vec3; 4], top: [Vec3; 4], color: Color, dark: Color, _dw: f32, dh: f32, base_y: f32) {
        let door_top_y = base_y + dh;
        
        let door_top = [
            Vec3::new(bottom[0].x, door_top_y, bottom[0].z),
            Vec3::new(bottom[1].x, door_top_y, bottom[1].z),
            Vec3::new(bottom[2].x, door_top_y, bottom[2].z),
            Vec3::new(bottom[3].x, door_top_y, bottom[3].z),
        ];

        Self::draw_quad(door_top[0], door_top[1], top[1], top[0], color);
        Self::draw_quad(door_top[2], door_top[3], top[3], top[2], color);
        Self::draw_quad(door_top[1], door_top[2], top[2], top[1], dark);
        Self::draw_quad(door_top[3], door_top[0], top[0], top[3], dark);
        Self::draw_quad(top[0], top[1], top[2], top[3], color);
    }

    fn draw_wall_with_window(&self, bottom: [Vec3; 4], top: [Vec3; 4], color: Color, dark: Color, _ww: f32, wh: f32, wb: f32) {
        let win_top_y = wb + wh;
        
        let win_bottom = [
            Vec3::new(bottom[0].x, wb, bottom[0].z),
            Vec3::new(bottom[1].x, wb, bottom[1].z),
            Vec3::new(bottom[2].x, wb, bottom[2].z),
            Vec3::new(bottom[3].x, wb, bottom[3].z),
        ];
        let win_top = [
            Vec3::new(bottom[0].x, win_top_y, bottom[0].z),
            Vec3::new(bottom[1].x, win_top_y, bottom[1].z),
            Vec3::new(bottom[2].x, win_top_y, bottom[2].z),
            Vec3::new(bottom[3].x, win_top_y, bottom[3].z),
        ];

        Self::draw_quad(bottom[0], bottom[1], win_bottom[1], win_bottom[0], color);
        Self::draw_quad(win_top[0], win_top[1], top[1], top[0], color);
        
        Self::draw_quad(bottom[2], bottom[3], win_bottom[3], win_bottom[2], color);
        Self::draw_quad(win_top[2], win_top[3], top[3], top[2], color);

        Self::draw_quad(bottom[1], bottom[2], win_bottom[2], win_bottom[1], dark);
        Self::draw_quad(win_top[1], win_top[2], top[2], top[1], dark);
        
        Self::draw_quad(bottom[3], bottom[0], win_bottom[0], win_bottom[3], dark);
        Self::draw_quad(win_top[3], win_top[0], top[0], top[3], dark);

        Self::draw_quad(top[0], top[1], top[2], top[3], color);
    }

    pub fn draw_deployable(&self, d: &Deployable, alpha: f32, raid_mode: bool) {
        let size = d.size();
        let base_color = d.color();
        
        let hp_factor = d.hp_percent();
        let damage_tint = if raid_mode { (1.0 - hp_factor) * 0.3 } else { 0.0 };
        
        let color = Color::new(
            (base_color.r + damage_tint).min(1.0),
            base_color.g * hp_factor.max(0.5),
            base_color.b * hp_factor.max(0.5),
            alpha,
        );

        let center = d.position + Vec3::Y * (size.y / 2.0);
        draw_cube(center, size, None, color);
        draw_cube_wires(center, size, Color::new(0.3, 0.25, 0.2, 1.0));
    }

    pub fn draw_ground(&self) {
        let size = 50.0;
        let step = 2.0;
        let grid_color = Color::new(0.3, 0.35, 0.4, 0.5);
        
        draw_cube(Vec3::new(0.0, -0.05, 0.0), Vec3::new(size * 2.0, 0.1, size * 2.0), None, Color::new(0.2, 0.25, 0.3, 1.0));

        let n = (size / step) as i32;
        for i in -n..=n {
            let pos = i as f32 * step;
            draw_line_3d(Vec3::new(pos, 0.01, -size), Vec3::new(pos, 0.01, size), grid_color);
            draw_line_3d(Vec3::new(-size, 0.01, pos), Vec3::new(size, 0.01, pos), grid_color);
        }

        draw_line_3d(Vec3::new(-size, 0.02, 0.0), Vec3::new(size, 0.02, 0.0), RED);
        draw_line_3d(Vec3::new(0.0, 0.02, -size), Vec3::new(0.0, 0.02, size), BLUE);
    }

    pub fn draw_text(&self, text: &str, x: f32, y: f32, size: f32, color: Color) {
        draw_text_ex(text, x, y, TextParams {
            font: self.font,
            font_size: size as u16,
            color,
            ..Default::default()
        });
    }
}
