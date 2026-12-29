use enum_derived::Rand;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Rand)]
pub enum Tile {
    #[weight(3)]
    Grass,
    Mud,
    Wall,
}

impl Tile {
    pub const fn color(&self) -> [u8; 4] {
        match self {
            Self::Grass => [0x00, 0x55, 0x00, 0xff],
            Self::Mud => [0x22, 0x22, 0x00, 0xff],
            Self::Wall => [0x00, 0x00, 0x00, 0xff],
        }
    }

    pub const fn is_walkable(&self) -> bool {
        match self {
            Self::Grass => true,
            Self::Mud => true,
            Self::Wall => false,
        }
    }

    pub const fn speed_modifier(&self) -> f64 {
        match self {
            Self::Grass => 1.0,
            Self::Mud => 0.5,
            Self::Wall => 1.0,
        }
    }

    pub fn randomize_tile(&mut self){
        *self = Tile::rand();


    }
}
