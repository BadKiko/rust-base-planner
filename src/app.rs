use macroquad::prelude::*;
use std::collections::HashMap;
use crate::types::*;
use crate::camera::CameraController;
use crate::building::*;
use crate::render::Renderer;

pub struct RaidStats {
    pub rockets: i32,
    pub c4: i32,
    pub satchels: i32,
    pub explo_ammo: i32,
    pub total_sulfur: i32,
}

impl RaidStats {
    pub fn new() -> Self {
        Self { rockets: 0, c4: 0, satchels: 0, explo_ammo: 0, total_sulfur: 0 }
    }

    pub fn add(&mut self, tool: RaidTool) {
        match tool {
            RaidTool::Rocket => self.rockets += 1,
            RaidTool::C4 => self.c4 += 1,
            RaidTool::Satchel => self.satchels += 1,
            RaidTool::ExplosiveAmmo => self.explo_ammo += 1,
        }
        self.total_sulfur += tool.sulfur_cost();
    }

    pub fn reset(&mut self) { *self = Self::new(); }
}

pub struct App {
    pub foundations: Vec<Foundation>,
    pub walls: Vec<Wall>,
    pub deployables: Vec<Deployable>,
    pub occupied_edges: HashMap<(usize, u8), (usize, u8)>,
    
    pub camera: CameraController,
    pub renderer: Renderer,
    
    pub build_mode: BuildMode,
    pub current_foundation: FoundationType,
    pub current_wall: WallType,
    pub current_deployable: DeployableType,
    pub current_tier: u8,
    pub current_floor: u8,
    
    pub raid_mode: bool,
    pub raid_tool: RaidTool,
    pub raid_stats: RaidStats,
    
    pub show_help: bool,
    pub dragging: bool,
    pub last_mouse: Vec2,
    pub hovered_idx: Option<(usize, u8)>,
    pub preview_pos: Option<(Vec3, f32)>,
}

impl App {
    pub async fn new() -> Self {
        Self {
            foundations: Vec::new(),
            walls: Vec::new(),
            deployables: Vec::new(),
            occupied_edges: HashMap::new(),
            camera: CameraController::new(),
            renderer: Renderer::new().await,
            build_mode: BuildMode::Foundation,
            current_foundation: FoundationType::Square,
            current_wall: WallType::Wall,
            current_deployable: DeployableType::LargeBox,
            current_tier: 0,
            current_floor: 0,
            raid_mode: false,
            raid_tool: RaidTool::Rocket,
            raid_stats: RaidStats::new(),
            show_help: true,
            dragging: false,
            last_mouse: Vec2::ZERO,
            hovered_idx: None,
            preview_pos: None,
        }
    }

    fn floor_y(&self) -> f32 {
        self.current_floor as f32 * (WALL_HEIGHT + FLOOR_HEIGHT)
    }

    pub fn find_snap_foundation(&self, world_pos: Vec2) -> Option<(Vec3, f32, usize, usize)> {
        let floor_foundations: Vec<(usize, &Foundation)> = self.foundations.iter()
            .enumerate()
            .filter(|(_, f)| f.floor == self.current_floor)
            .collect();

        if floor_foundations.is_empty() {
            return None;
        }

        let mut best: Option<(Vec3, f32, usize, usize)> = None;
        let mut best_dist = SNAP_DISTANCE;

        for (f_idx, foundation) in floor_foundations {
            let edges = foundation.get_edges_2d();
            
            for (e_idx, edge) in edges.iter().enumerate() {
                if self.occupied_edges.contains_key(&(f_idx, e_idx as u8)) {
                    continue;
                }

                let edge_center = (edge.0 + edge.1) / 2.0;
                let dist = world_pos.distance(edge_center);

                if dist < best_dist {
                    best_dist = dist;

                    let edge_dir = (edge.1 - edge.0).normalize();
                    let mut normal = Vec2::new(-edge_dir.y, edge_dir.x);
                    
                    let to_center = foundation.pos_2d() - edge_center;
                    if normal.dot(to_center) > 0.0 {
                        normal = -normal;
                    }
                    
                    let (new_pos_2d, new_rot) = match self.current_foundation {
                        FoundationType::Square => {
                            let offset = normal * (EDGE_SIZE / 2.0);
                            (edge_center + offset, (-normal.y).atan2(-normal.x))
                        }
                        FoundationType::Triangle => {
                            let h = EDGE_SIZE * 0.866;
                            let offset = normal * (h / 2.0);
                            (edge_center + offset, normal.y.atan2(normal.x) + std::f32::consts::FRAC_PI_2)
                        }
                    };

                    let y = self.floor_y();
                    best = Some((Vec3::new(new_pos_2d.x, y, new_pos_2d.y), new_rot, f_idx, e_idx));
                }
            }
        }

        best
    }

    pub fn find_snap_wall(&self, world_pos: Vec2) -> Option<(Vec3, f32)> {
        let floor_foundations: Vec<&Foundation> = self.foundations.iter()
            .filter(|f| f.floor == self.current_floor)
            .collect();

        let mut best: Option<(Vec3, f32)> = None;
        let mut best_dist = SNAP_DISTANCE;

        for foundation in floor_foundations {
            let edges = foundation.get_edges_2d();
            
            for edge in edges.iter() {
                let edge_center = (edge.0 + edge.1) / 2.0;
                let dist = world_pos.distance(edge_center);

                if dist < best_dist {
                    best_dist = dist;
                    let edge_dir = (edge.1 - edge.0).normalize();
                    let rot = edge_dir.y.atan2(edge_dir.x);
                    let y = self.floor_y() + FLOOR_HEIGHT;
                    best = Some((Vec3::new(edge_center.x, y, edge_center.y), rot));
                }
            }
        }

        best
    }

    fn check_overlap_foundation(&self, pos: Vec2) -> bool {
        for f in &self.foundations {
            if f.floor == self.current_floor && pos.distance(f.pos_2d()) < EDGE_SIZE * 0.3 {
                return true;
            }
        }
        false
    }

    fn find_connecting_edge(&self, new_foundation: &Foundation, target_idx: usize, target_edge: usize) -> Option<u8> {
        let target = &self.foundations[target_idx];
        let target_edges = target.get_edges_2d();
        let target_edge_data = target_edges[target_edge];
        let target_center = (target_edge_data.0 + target_edge_data.1) / 2.0;

        let new_edges = new_foundation.get_edges_2d();
        for (i, edge) in new_edges.iter().enumerate() {
            let edge_center = (edge.0 + edge.1) / 2.0;
            if edge_center.distance(target_center) < EDGE_SIZE * 0.1 {
                return Some(i as u8);
            }
        }
        None
    }

    pub fn place_foundation(&mut self, pos: Vec3, rotation: f32, snap_info: Option<(usize, usize)>) {
        let new_foundation = Foundation::new(self.current_foundation, pos, rotation, self.current_tier, self.current_floor);

        if self.check_overlap_foundation(new_foundation.pos_2d()) && !self.foundations.iter().filter(|f| f.floor == self.current_floor).count() == 0 {
            return;
        }

        let new_idx = self.foundations.len();

        if let Some((target_idx, target_edge)) = snap_info {
            if let Some(new_edge) = self.find_connecting_edge(&new_foundation, target_idx, target_edge) {
                self.occupied_edges.insert((target_idx, target_edge as u8), (new_idx, new_edge));
                self.occupied_edges.insert((new_idx, new_edge), (target_idx, target_edge as u8));
            }
        }

        self.foundations.push(new_foundation);
    }

    pub fn place_wall(&mut self, pos: Vec3, rotation: f32) {
        let wall = Wall::new(self.current_wall, pos, rotation, self.current_tier, self.current_floor);
        self.walls.push(wall);
    }

    pub fn place_deployable(&mut self, pos: Vec3, rotation: f32) {
        let deployable = Deployable::new(self.current_deployable, pos, rotation, self.current_floor);
        self.deployables.push(deployable);
    }

    fn remove_foundation(&mut self, idx: usize) {
        self.foundations.remove(idx);
        self.occupied_edges.retain(|&(f1, _), (f2, _)| f1 != idx && *f2 != idx);
        let mut new_edges = HashMap::new();
        for ((f1, e1), (f2, e2)) in self.occupied_edges.drain() {
            let nf1 = if f1 > idx { f1 - 1 } else { f1 };
            let nf2 = if f2 > idx { f2 - 1 } else { f2 };
            new_edges.insert((nf1, e1), (nf2, e2));
        }
        self.occupied_edges = new_edges;
    }

    pub fn update(&mut self) {
        let mouse = Vec2::new(mouse_position().0, mouse_position().1);

        if is_key_pressed(KeyCode::Tab) { self.raid_mode = !self.raid_mode; }
        if is_key_pressed(KeyCode::H) { self.show_help = !self.show_help; }

        if is_key_pressed(KeyCode::F1) { self.build_mode = BuildMode::Foundation; }
        if is_key_pressed(KeyCode::F2) { self.build_mode = BuildMode::Floor; }
        if is_key_pressed(KeyCode::F3) { self.build_mode = BuildMode::Wall; }
        if is_key_pressed(KeyCode::F4) { self.build_mode = BuildMode::Deployable; }

        if is_key_pressed(KeyCode::PageUp) { self.current_floor = (self.current_floor + 1).min(10); }
        if is_key_pressed(KeyCode::PageDown) && self.current_floor > 0 { self.current_floor -= 1; }

        let wheel = mouse_wheel().1;
        if wheel != 0.0 { self.camera.zoom(wheel); }

        if is_mouse_button_pressed(MouseButton::Right) {
            self.dragging = true;
            self.last_mouse = mouse;
        }
        if is_mouse_button_released(MouseButton::Right) { self.dragging = false; }
        if self.dragging {
            let delta = mouse - self.last_mouse;
            self.camera.rotate(delta.x, delta.y);
            self.last_mouse = mouse;
        }

        if is_mouse_button_down(MouseButton::Middle) {
            let delta = mouse - self.last_mouse;
            self.camera.pan(-delta.x, delta.y);
        }
        self.last_mouse = mouse;

        let plane_y = self.floor_y();
        if let Some(ground_pos) = self.camera.get_ray_plane_intersection(plane_y) {
            let pos_2d = Vec2::new(ground_pos.x, ground_pos.z);
            self.hovered_idx = None;
            self.preview_pos = None;

            if self.raid_mode {
                self.update_raid(pos_2d, ground_pos);
            } else {
                self.update_build(pos_2d, ground_pos);
            }
        }
    }

    fn update_raid(&mut self, pos_2d: Vec2, _ground_pos: Vec3) {
        if is_key_pressed(KeyCode::E) { self.raid_tool = self.raid_tool.next(); }
        if is_key_pressed(KeyCode::Q) { self.raid_tool = self.raid_tool.prev(); }
        if is_key_pressed(KeyCode::R) { self.raid_stats.reset(); }

        for (idx, f) in self.foundations.iter().enumerate() {
            if pos_2d.distance(f.pos_2d()) < EDGE_SIZE * 0.5 {
                self.hovered_idx = Some((idx, 0));
                break;
            }
        }
        if self.hovered_idx.is_none() {
            for (idx, w) in self.walls.iter().enumerate() {
                let w_pos = Vec2::new(w.position.x, w.position.z);
                if pos_2d.distance(w_pos) < EDGE_SIZE * 0.5 {
                    self.hovered_idx = Some((idx, 1));
                    break;
                }
            }
        }
        if self.hovered_idx.is_none() {
            for (idx, d) in self.deployables.iter().enumerate() {
                let d_pos = Vec2::new(d.position.x, d.position.z);
                if pos_2d.distance(d_pos) < 0.8 {
                    self.hovered_idx = Some((idx, 2));
                    break;
                }
            }
        }

        if is_mouse_button_pressed(MouseButton::Left) {
            if let Some((idx, obj_type)) = self.hovered_idx {
                let damage = self.raid_tool.damage();
                self.raid_stats.add(self.raid_tool);
                
                match obj_type {
                    0 => {
                        self.foundations[idx].hp -= damage;
                        if self.foundations[idx].hp <= 0 { self.remove_foundation(idx); }
                    }
                    1 => {
                        self.walls[idx].hp -= damage;
                        if self.walls[idx].hp <= 0 { self.walls.remove(idx); }
                    }
                    2 => {
                        self.deployables[idx].hp -= damage;
                        if self.deployables[idx].hp <= 0 { self.deployables.remove(idx); }
                    }
                    _ => {}
                }
                self.hovered_idx = None;
            }
        }
    }

    fn update_build(&mut self, pos_2d: Vec2, ground_pos: Vec3) {
        if is_key_pressed(KeyCode::Key1) {
            match self.build_mode {
                BuildMode::Foundation | BuildMode::Floor => self.current_foundation = FoundationType::Square,
                BuildMode::Wall => self.current_wall = WallType::Wall,
                BuildMode::Deployable => self.current_deployable = DeployableType::LargeBox,
            }
        }
        if is_key_pressed(KeyCode::Key2) {
            match self.build_mode {
                BuildMode::Foundation | BuildMode::Floor => self.current_foundation = FoundationType::Triangle,
                BuildMode::Wall => self.current_wall = WallType::DoorFrame,
                BuildMode::Deployable => self.current_deployable = DeployableType::SmallBox,
            }
        }
        if is_key_pressed(KeyCode::Key3) {
            match self.build_mode {
                BuildMode::Wall => self.current_wall = WallType::WindowFrame,
                BuildMode::Deployable => self.current_deployable = DeployableType::ToolCupboard,
                _ => self.current_tier = 0,
            }
        }
        if is_key_pressed(KeyCode::Key4) {
            match self.build_mode {
                BuildMode::Wall => self.current_wall = WallType::HalfWall,
                BuildMode::Deployable => self.current_deployable = DeployableType::Furnace,
                _ => self.current_tier = 1,
            }
        }
        if is_key_pressed(KeyCode::Key5) {
            match self.build_mode {
                BuildMode::Deployable => self.current_deployable = DeployableType::Workbench,
                _ => self.current_tier = 2,
            }
        }
        if is_key_pressed(KeyCode::Key6) {
            match self.build_mode {
                BuildMode::Deployable => self.current_deployable = DeployableType::SleepingBag,
                _ => self.current_tier = 3,
            }
        }
        if is_key_pressed(KeyCode::Key7) {
            if self.build_mode == BuildMode::Deployable {
                self.current_deployable = DeployableType::Door;
            }
        }

        if is_key_pressed(KeyCode::C) {
            self.foundations.clear();
            self.walls.clear();
            self.deployables.clear();
            self.occupied_edges.clear();
            self.raid_stats.reset();
        }

        if is_key_pressed(KeyCode::X) {
            for (idx, f) in self.foundations.iter().enumerate() {
                if pos_2d.distance(f.pos_2d()) < EDGE_SIZE * 0.5 {
                    self.remove_foundation(idx);
                    break;
                }
            }
        }

        match self.build_mode {
            BuildMode::Foundation | BuildMode::Floor => {
                let floor_count = self.foundations.iter().filter(|f| f.floor == self.current_floor).count();
                if floor_count == 0 {
                    self.preview_pos = Some((Vec3::new(ground_pos.x, self.floor_y(), ground_pos.z), 0.0));
                    if is_mouse_button_pressed(MouseButton::Left) {
                        self.place_foundation(Vec3::new(ground_pos.x, self.floor_y(), ground_pos.z), 0.0, None);
                    }
                } else if let Some((pos, rot, f_idx, e_idx)) = self.find_snap_foundation(pos_2d) {
                    self.preview_pos = Some((pos, rot));
                    if is_mouse_button_pressed(MouseButton::Left) {
                        self.place_foundation(pos, rot, Some((f_idx, e_idx)));
                    }
                }
            }
            BuildMode::Wall => {
                if let Some((pos, rot)) = self.find_snap_wall(pos_2d) {
                    self.preview_pos = Some((pos, rot));
                    if is_mouse_button_pressed(MouseButton::Left) {
                        self.place_wall(pos, rot);
                    }
                }
            }
            BuildMode::Deployable => {
                let y = self.floor_y() + FLOOR_HEIGHT;
                self.preview_pos = Some((Vec3::new(ground_pos.x, y, ground_pos.z), 0.0));
                if is_mouse_button_pressed(MouseButton::Left) {
                    self.place_deployable(Vec3::new(ground_pos.x, y, ground_pos.z), 0.0);
                }
            }
        }
    }

    pub fn draw(&self) {
        clear_background(Color::new(0.12, 0.14, 0.18, 1.0));

        let camera = self.camera.get_camera();
        set_camera(&camera);

        self.renderer.draw_ground();

        for f in &self.foundations { f.draw(&self.renderer, 1.0, self.raid_mode); }
        for w in &self.walls { w.draw(&self.renderer, 1.0, self.raid_mode); }
        for d in &self.deployables { d.draw(&self.renderer, 1.0, self.raid_mode); }

        if !self.raid_mode {
            if let Some((pos, rot)) = self.preview_pos {
                match self.build_mode {
                    BuildMode::Foundation | BuildMode::Floor => {
                        let preview = Foundation::new(self.current_foundation, pos, rot, self.current_tier, self.current_floor);
                        preview.draw(&self.renderer, 0.5, false);
                    }
                    BuildMode::Wall => {
                        let preview = Wall::new(self.current_wall, pos, rot, self.current_tier, self.current_floor);
                        preview.draw(&self.renderer, 0.5, false);
                    }
                    BuildMode::Deployable => {
                        let preview = Deployable::new(self.current_deployable, pos, 0.0, self.current_floor);
                        preview.draw(&self.renderer, 0.5, false);
                    }
                }
            }
        }

        if self.raid_mode {
            if let Some((idx, obj_type)) = self.hovered_idx {
                let pos = match obj_type {
                    0 => self.foundations[idx].position + Vec3::Y * 0.3,
                    1 => self.walls[idx].position + Vec3::Y * WALL_HEIGHT / 2.0,
                    2 => self.deployables[idx].position + Vec3::Y * 0.5,
                    _ => Vec3::ZERO,
                };
                draw_sphere(pos, 0.3, None, Color::new(1.0, 0.2, 0.2, 0.6));
            }
        }

        set_default_camera();
        self.draw_ui();
    }

    fn draw_ui(&self) {
        let r = &self.renderer;

        if self.raid_mode {
            draw_rectangle(10.0, 10.0, 280.0, 150.0, Color::new(0.15, 0.08, 0.08, 0.95));
            draw_rectangle_lines(10.0, 10.0, 280.0, 150.0, 2.0, Color::new(0.8, 0.3, 0.3, 1.0));

            r.draw_text("РЕЖИМ РЕЙДА [Tab]", 20.0, 35.0, 16.0, RED);
            r.draw_text(&format!("Оружие: {} [Q/E]", self.raid_tool.name()), 20.0, 55.0, 14.0, ORANGE);
            r.draw_text(&format!("Урон: {} | Сера: {}", self.raid_tool.damage(), self.raid_tool.sulfur_cost()), 20.0, 75.0, 13.0, LIGHTGRAY);
            
            let s = &self.raid_stats;
            r.draw_text(&format!("R:{} C4:{} S:{} EA:{}", s.rockets, s.c4, s.satchels, s.explo_ammo), 20.0, 100.0, 11.0, WHITE);
            r.draw_text(&format!("Всего серы: {}", s.total_sulfur), 20.0, 120.0, 13.0, YELLOW);

            if let Some((idx, obj_type)) = self.hovered_idx {
                let (name, hp, max_hp) = match obj_type {
                    0 => (tier_name(self.foundations[idx].tier), self.foundations[idx].hp, self.foundations[idx].max_hp()),
                    1 => (tier_name(self.walls[idx].tier), self.walls[idx].hp, self.walls[idx].max_hp()),
                    2 => (self.deployables[idx].name(), self.deployables[idx].hp, self.deployables[idx].max_hp()),
                    _ => ("", 0, 1),
                };
                r.draw_text(&format!("{} HP: {}/{}", name, hp, max_hp), 20.0, 140.0, 12.0, WHITE);
            }
        } else {
            draw_rectangle(10.0, 10.0, 300.0, 120.0, Color::new(0.1, 0.1, 0.15, 0.9));
            draw_rectangle_lines(10.0, 10.0, 300.0, 120.0, 2.0, Color::new(0.5, 0.5, 0.6, 1.0));

            let mode_name = match self.build_mode {
                BuildMode::Foundation => "Фундамент",
                BuildMode::Floor => "Пол",
                BuildMode::Wall => "Стена",
                BuildMode::Deployable => "Объекты",
            };
            r.draw_text(&format!("Режим: {} [F1-F4]", mode_name), 20.0, 35.0, 14.0, GOLD);
            r.draw_text(&format!("Этаж: {} [PgUp/PgDn]", self.current_floor + 1), 20.0, 55.0, 14.0, WHITE);

            let item_name = match self.build_mode {
                BuildMode::Foundation | BuildMode::Floor => match self.current_foundation {
                    FoundationType::Square => "Квадрат",
                    FoundationType::Triangle => "Треугольник",
                },
                BuildMode::Wall => match self.current_wall {
                    WallType::Wall => "Стена",
                    WallType::DoorFrame => "Дверной проём",
                    WallType::WindowFrame => "Окно",
                    WallType::HalfWall => "Полустена",
                },
                BuildMode::Deployable => match self.current_deployable {
                    DeployableType::LargeBox => "Большой ящик",
                    DeployableType::SmallBox => "Малый ящик",
                    DeployableType::ToolCupboard => "Шкаф",
                    DeployableType::Furnace => "Печка",
                    DeployableType::Workbench => "Верстак",
                    DeployableType::SleepingBag => "Спальник",
                    DeployableType::Door => "Дверь",
                },
            };
            r.draw_text(&format!("Тип: {} [1-7]", item_name), 20.0, 75.0, 14.0, WHITE);
            r.draw_text(&format!("Материал: {} [3-6]", tier_name(self.current_tier)), 20.0, 95.0, 14.0, WHITE);
            
            let total = self.foundations.len() + self.walls.len() + self.deployables.len();
            r.draw_text(&format!("Всего: {}", total), 20.0, 115.0, 14.0, YELLOW);
        }

        if self.show_help {
            let hx = screen_width() - 320.0;
            draw_rectangle(hx - 10.0, 10.0, 320.0, 240.0, Color::new(0.1, 0.1, 0.15, 0.9));
            draw_rectangle_lines(hx - 10.0, 10.0, 320.0, 240.0, 2.0, Color::new(0.5, 0.5, 0.6, 1.0));

            r.draw_text("УПРАВЛЕНИЕ [H]", hx, 35.0, 14.0, GOLD);
            r.draw_text("ЛКМ - поставить / атаковать", hx, 55.0, 12.0, LIGHTGRAY);
            r.draw_text("ПКМ + мышь - вращать камеру", hx, 75.0, 12.0, LIGHTGRAY);
            r.draw_text("СКМ + мышь - двигать камеру", hx, 95.0, 12.0, LIGHTGRAY);
            r.draw_text("Колесо - приближение", hx, 115.0, 12.0, LIGHTGRAY);
            r.draw_text("F1-F4 - режим (фунд/пол/стена/объект)", hx, 135.0, 12.0, LIGHTGRAY);
            r.draw_text("1-7 - тип элемента", hx, 155.0, 12.0, LIGHTGRAY);
            r.draw_text("3-6 - материал (камень/дерево/металл/броня)", hx, 175.0, 12.0, LIGHTGRAY);
            r.draw_text("PgUp/PgDn - этаж выше/ниже", hx, 195.0, 12.0, LIGHTGRAY);
            r.draw_text("Tab - режим рейда", hx, 215.0, 12.0, ORANGE);
            r.draw_text("X - удалить, C - очистить всё", hx, 235.0, 12.0, LIGHTGRAY);
        }

        r.draw_text(&format!("FPS: {}", get_fps()), 10.0, screen_height() - 10.0, 14.0, GREEN);
    }
}
