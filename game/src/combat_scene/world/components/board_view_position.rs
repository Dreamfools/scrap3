use serde::{Deserialize, Serialize};
use world_utils::component;
use crate::combat_scene::ui::BoardViewPos;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoardViewPosition(pub BoardViewPos);

component!(BoardViewPosition);