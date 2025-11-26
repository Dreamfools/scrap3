use assets::common::glam_wraps::UVec2Model;
use facet::Facet;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, Facet)]
pub struct BoardSettings {
    pub size: UVec2Model,
}
