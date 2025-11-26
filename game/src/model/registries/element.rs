use facet::Facet;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use assets::common::textures::sprite::SpriteData;

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, Facet)]
pub struct Element {
    pub gem_sprite: SpriteData,
}