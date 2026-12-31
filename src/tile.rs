use enum_derived::Rand;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Rand)]
pub enum TileKind {
    #[weight(3)]
    Grass,
    Mud,
    Mountain,
    Food,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tile {
    pub x: usize, // or usize / u32
    pub y: usize,
    pub kind: TileKind,
}

impl Tile {
    pub fn random_at(x: usize, y: usize) -> Self {
        Self {
            x,
            y,
            kind: TileKind::rand(),
        }
    }

    pub fn randomize_kind(&mut self) {
        self.kind = TileKind::rand();
    }

    pub const fn color(&self) -> [u8; 4] {
        match self.kind {
            TileKind::Grass => [0x00, 0x55, 0x00, 0xff],
            TileKind::Mud => [0x22, 0x22, 0x00, 0xff],
            TileKind::Mountain => [0x00, 0x00, 0x00, 0xff],
            TileKind::Food => [0xff, 0x00, 0x00, 0xff],
        }
    }

    pub const fn is_walkable(&self) -> bool {
        matches!(self.kind, TileKind::Grass | TileKind::Mud | TileKind::Food)
    }

    pub const fn speed_modifier(&self) -> f64 {
        match self.kind {
            TileKind::Grass => 1.0,
            TileKind::Mud => 0.5,
            TileKind::Mountain => 1.0,
            TileKind::Food => 0.75,
        }
    }
}
