use macroquad::prelude::*;
use crate::types::*;
use crate::render::Renderer;

#[derive(Clone, Debug)]
pub struct Foundation {
    pub foundation_type: FoundationType,
    pub position: Vec3,
    pub rotation: f32,
    pub tier: u8,
    pub hp: i32,
    pub floor: u8,
}

impl Foundation {
    pub fn new(foundation_type: FoundationType, position: Vec3, rotation: f32, tier: u8, floor: u8) -> Self {
        Self {
            foundation_type,
            position,
            rotation,
            tier,
            hp: tier_max_hp(tier, false),
            floor,
        }
    }

    pub fn max_hp(&self) -> i32 { tier_max_hp(self.tier, false) }
    pub fn hp_percent(&self) -> f32 { self.hp as f32 / self.max_hp() as f32 }

    pub fn get_vertices_2d(&self) -> Vec<Vec2> {
        match self.foundation_type {
            FoundationType::Square => {
                let half = EDGE_SIZE / 2.0;
                let corners = [
                    Vec2::new(-half, -half),
                    Vec2::new(half, -half),
                    Vec2::new(half, half),
                    Vec2::new(-half, half),
                ];
                corners.iter().map(|c| self.rotate_point(*c) + self.pos_2d()).collect()
            }
            FoundationType::Triangle => {
                let half = EDGE_SIZE / 2.0;
                let h = EDGE_SIZE * 0.866;
                let corners = [
                    Vec2::new(0.0, -h * 0.5),
                    Vec2::new(half, h * 0.5),
                    Vec2::new(-half, h * 0.5),
                ];
                corners.iter().map(|c| self.rotate_point(*c) + self.pos_2d()).collect()
            }
        }
    }

    pub fn get_edges_2d(&self) -> Vec<(Vec2, Vec2)> {
        let verts = self.get_vertices_2d();
        let n = verts.len();
        (0..n).map(|i| (verts[i], verts[(i + 1) % n])).collect()
    }

    fn rotate_point(&self, p: Vec2) -> Vec2 {
        let cos = self.rotation.cos();
        let sin = self.rotation.sin();
        Vec2::new(p.x * cos - p.y * sin, p.x * sin + p.y * cos)
    }

    pub fn pos_2d(&self) -> Vec2 {
        Vec2::new(self.position.x, self.position.z)
    }

    pub fn draw(&self, renderer: &Renderer, alpha: f32, raid_mode: bool) {
        renderer.draw_foundation(self, alpha, raid_mode);
    }
}

#[derive(Clone, Debug)]
pub struct Wall {
    pub wall_type: WallType,
    pub position: Vec3,
    pub rotation: f32,
    pub tier: u8,
    pub hp: i32,
    pub floor: u8,
}

impl Wall {
    pub fn new(wall_type: WallType, position: Vec3, rotation: f32, tier: u8, floor: u8) -> Self {
        Self {
            wall_type,
            position,
            rotation,
            tier,
            hp: tier_max_hp(tier, false),
            floor,
        }
    }

    pub fn max_hp(&self) -> i32 { tier_max_hp(self.tier, false) }
    pub fn hp_percent(&self) -> f32 { self.hp as f32 / self.max_hp() as f32 }

    pub fn get_corners(&self) -> (Vec3, Vec3, Vec3, Vec3) {
        let half_width = EDGE_SIZE / 2.0;
        let height = match self.wall_type {
            WallType::HalfWall => WALL_HEIGHT / 2.0,
            _ => WALL_HEIGHT,
        };
        
        let base_y = self.position.y;
        let top_y = base_y + height;

        let cos = self.rotation.cos();
        let sin = self.rotation.sin();
        
        let offset = Vec3::new(-half_width * cos, 0.0, -half_width * sin);
        let offset2 = Vec3::new(half_width * cos, 0.0, half_width * sin);

        let p1 = self.position + offset + Vec3::Y * base_y;
        let p2 = self.position + offset2 + Vec3::Y * base_y;
        let p3 = self.position + offset2 + Vec3::Y * top_y;
        let p4 = self.position + offset + Vec3::Y * top_y;

        (
            Vec3::new(p1.x, base_y, p1.z),
            Vec3::new(p2.x, base_y, p2.z),
            Vec3::new(p2.x, top_y, p2.z),
            Vec3::new(p1.x, top_y, p1.z),
        )
    }

    pub fn draw(&self, renderer: &Renderer, alpha: f32, raid_mode: bool) {
        renderer.draw_wall(self, alpha, raid_mode);
    }
}

#[derive(Clone, Debug)]
pub struct Deployable {
    pub deploy_type: DeployableType,
    pub position: Vec3,
    pub rotation: f32,
    pub hp: i32,
    pub floor: u8,
}

impl Deployable {
    pub fn new(deploy_type: DeployableType, position: Vec3, rotation: f32, floor: u8) -> Self {
        let hp = match deploy_type {
            DeployableType::ToolCupboard => 500,
            DeployableType::LargeBox => 150,
            DeployableType::SmallBox => 100,
            DeployableType::Furnace => 500,
            DeployableType::Workbench => 500,
            DeployableType::SleepingBag => 50,
            DeployableType::Door => 250,
        };
        Self { deploy_type, position, rotation, hp, floor }
    }

    pub fn max_hp(&self) -> i32 {
        match self.deploy_type {
            DeployableType::ToolCupboard => 500,
            DeployableType::LargeBox => 150,
            DeployableType::SmallBox => 100,
            DeployableType::Furnace => 500,
            DeployableType::Workbench => 500,
            DeployableType::SleepingBag => 50,
            DeployableType::Door => 250,
        }
    }

    pub fn hp_percent(&self) -> f32 { self.hp as f32 / self.max_hp() as f32 }

    pub fn name(&self) -> &'static str {
        match self.deploy_type {
            DeployableType::ToolCupboard => "Шкаф",
            DeployableType::LargeBox => "Большой ящик",
            DeployableType::SmallBox => "Малый ящик",
            DeployableType::Furnace => "Печка",
            DeployableType::Workbench => "Верстак",
            DeployableType::SleepingBag => "Спальник",
            DeployableType::Door => "Дверь",
        }
    }

    pub fn size(&self) -> Vec3 {
        match self.deploy_type {
            DeployableType::ToolCupboard => Vec3::new(0.5, 1.2, 0.5),
            DeployableType::LargeBox => Vec3::new(1.0, 0.6, 0.6),
            DeployableType::SmallBox => Vec3::new(0.5, 0.4, 0.4),
            DeployableType::Furnace => Vec3::new(0.8, 0.9, 0.8),
            DeployableType::Workbench => Vec3::new(1.2, 0.8, 0.6),
            DeployableType::SleepingBag => Vec3::new(0.6, 0.15, 1.5),
            DeployableType::Door => Vec3::new(0.1, 1.7, 0.9),
        }
    }

    pub fn color(&self) -> Color {
        match self.deploy_type {
            DeployableType::ToolCupboard => Color::new(0.6, 0.5, 0.4, 1.0),
            DeployableType::LargeBox => Color::new(0.55, 0.45, 0.35, 1.0),
            DeployableType::SmallBox => Color::new(0.50, 0.40, 0.30, 1.0),
            DeployableType::Furnace => Color::new(0.4, 0.35, 0.35, 1.0),
            DeployableType::Workbench => Color::new(0.5, 0.45, 0.4, 1.0),
            DeployableType::SleepingBag => Color::new(0.6, 0.25, 0.2, 1.0),
            DeployableType::Door => Color::new(0.5, 0.4, 0.3, 1.0),
        }
    }

    pub fn draw(&self, renderer: &Renderer, alpha: f32, raid_mode: bool) {
        renderer.draw_deployable(self, alpha, raid_mode);
    }
}
