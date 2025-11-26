use serde::{Deserialize, Serialize};
use assets::common::textures::sprite::SpriteData;
use world_utils::component;
use crate::combat_scene::ui::BoardViewSize;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoardRenderable {
    pub sprite: SpriteData,
    pub size: BoardViewSize,
    pub flip_x: bool,
    pub flip_y: bool,
    /// Lower z_order means it is drawn first (in the back)
    pub z_order: BoardZOrder,
}

component!(BoardRenderable);

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum BoardZOrder {
    Background,
    Gem,
    AboveGems,
    Custom(i32),
}

impl BoardZOrder {
    const Z_BACKGROUND: i32 = 0;
    const Z_GEM: i32 = 100;
    const Z_ABOVE_GEMS: i32 = 200;

    #[inline]
    #[must_use]
    pub fn as_i32(&self) -> i32 {
        match self {
            BoardZOrder::Background => Self::Z_BACKGROUND,
            BoardZOrder::Gem => Self::Z_GEM,
            BoardZOrder::AboveGems => Self::Z_ABOVE_GEMS,
            BoardZOrder::Custom(z) => *z,
        }
    }
}

impl Ord for BoardZOrder {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.as_i32().cmp(&other.as_i32())
    }
}

impl PartialOrd for BoardZOrder {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}