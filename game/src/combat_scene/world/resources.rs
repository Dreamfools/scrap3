use crate::combat_scene::ui::{BoardView, BoardViewRect};
use hecs::Entity;
use match3::rect_board::RectBoard;
use math::board::GridMath;
use math::glamour::{point, size};
use ndshape::Shape as _;
use serde::{Deserialize, Serialize, Serializer};
use std::ops::{Deref, DerefMut};

pub mod board;

pub type GemBoard = RectBoard<Option<Entity>>;

#[derive(Debug, Clone)]
pub struct BoardResource {
    pub gem_board: GemBoard,
    pub math: GridMath<BoardView>,
}

impl Deref for BoardResource {
    type Target = GemBoard;

    fn deref(&self) -> &Self::Target {
        &self.gem_board
    }
}

impl DerefMut for BoardResource {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.gem_board
    }
}

impl BoardResource {
    pub fn new(board: GemBoard) -> Self {
        Self {
            math: GridMath::new(
                BoardViewRect::new(
                    point!(0.0, 0.0),
                    size!(board.width() as f32, board.height() as f32),
                ),
                board.width() as u32,
                board.height() as u32,
                false,
            ),
            gem_board: board,
        }
    }
}

const _: () = {
    #[derive(Serialize, Deserialize)]
    struct BoardSerde {
        shape: [usize; 2],
        cells: Vec<Option<Entity>>,
    }
    impl Serialize for BoardResource {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            let board = BoardSerde {
                shape: self.shape.as_array(),
                cells: self.board.clone(),
            };
            board.serialize(serializer)
        }
    }

    impl<'de> Deserialize<'de> for BoardResource {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: serde::Deserializer<'de>,
        {
            let board = BoardSerde::deserialize(deserializer)?;
            let [w, h] = board.shape;
            let gem_board = RectBoard::new(w, h, board.cells);
            Ok(BoardResource::new(gem_board))
        }
    }
};
