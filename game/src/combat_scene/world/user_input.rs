use crate::combat_scene::ui::BoardViewPos;
use serde::{Deserialize, Serialize};

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum UserInput {
    PressDown,
    Drag,
    Release,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserInputState {
    pub inputs: Vec<UserInput>,
    pub cursor: BoardViewPos,
}
