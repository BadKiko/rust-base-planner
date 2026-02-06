use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FoundationType {
    Square,
    Triangle,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum WallType {
    Wall,
    DoorFrame,
    WindowFrame,
    HalfWall,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DeployableType {
    ToolCupboard,
    LargeBox,
    SmallBox,
    Furnace,
    Workbench,
    SleepingBag,
    Door,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RaidTool {
    Rocket,
    C4,
    Satchel,
    ExplosiveAmmo,
}

impl RaidTool {
    pub fn name(&self) -> &'static str {
        match self {
            RaidTool::Rocket => "Ракета",
            RaidTool::C4 => "C4",
            RaidTool::Satchel => "Сатчель",
            RaidTool::ExplosiveAmmo => "Эксп. патроны",
        }
    }

    pub fn damage(&self) -> i32 {
        match self {
            RaidTool::Rocket => 350,
            RaidTool::C4 => 550,
            RaidTool::Satchel => 475,
            RaidTool::ExplosiveAmmo => 25,
        }
    }

    pub fn sulfur_cost(&self) -> i32 {
        match self {
            RaidTool::Rocket => 1400,
            RaidTool::C4 => 2200,
            RaidTool::Satchel => 480,
            RaidTool::ExplosiveAmmo => 25,
        }
    }

    pub fn next(&self) -> Self {
        match self {
            RaidTool::Rocket => RaidTool::C4,
            RaidTool::C4 => RaidTool::Satchel,
            RaidTool::Satchel => RaidTool::ExplosiveAmmo,
            RaidTool::ExplosiveAmmo => RaidTool::Rocket,
        }
    }

    pub fn prev(&self) -> Self {
        match self {
            RaidTool::Rocket => RaidTool::ExplosiveAmmo,
            RaidTool::C4 => RaidTool::Rocket,
            RaidTool::Satchel => RaidTool::C4,
            RaidTool::ExplosiveAmmo => RaidTool::Satchel,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BuildMode {
    Foundation,
    Floor,
    Wall,
    Deployable,
}

pub fn tier_max_hp(tier: u8, is_door: bool) -> i32 {
    if is_door {
        match tier {
            0 => 250,
            1 => 200,
            2 => 800,
            _ => 1000,
        }
    } else {
        match tier {
            0 => 500,
            1 => 250,
            2 => 1000,
            _ => 2000,
        }
    }
}

pub fn tier_name(tier: u8) -> &'static str {
    match tier {
        0 => "Камень",
        1 => "Дерево",
        2 => "Металл",
        _ => "Бронированный",
    }
}

pub fn tier_color(tier: u8) -> Color {
    match tier {
        0 => Color::new(0.50, 0.52, 0.55, 1.0),
        1 => Color::new(0.60, 0.45, 0.30, 1.0),
        2 => Color::new(0.55, 0.58, 0.62, 1.0),
        _ => Color::new(0.65, 0.60, 0.55, 1.0),
    }
}

pub const EDGE_SIZE: f32 = 2.0;
pub const WALL_HEIGHT: f32 = 1.8;
pub const FLOOR_HEIGHT: f32 = 0.15;
pub const SNAP_DISTANCE: f32 = 1.5;
