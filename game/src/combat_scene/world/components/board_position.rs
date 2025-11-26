use serde::{Deserialize, Serialize};
use math::board::GridPos;
use world_utils::component;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoardGridPosition(pub GridPos);

component!(BoardGridPosition);