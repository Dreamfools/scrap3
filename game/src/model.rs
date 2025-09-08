use assets::common::tilemap::Tilemap;
use assets::parsing::{load_auto, load_jsonlike_yaml};
use assets_manager::{BoxedError, FileAsset};
use facet::{Facet, Shape};
use registry::registry::entry::Entry;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use assets::loading::Model;
use registry::registry::singleton::Singleton;

pub mod settings;
pub mod registries;

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, Facet)]
#[repr(C)]
// #[serde(tag="type", rename_all = "snake_case")]
pub enum ModModel {
    // registries
    // Character(Entry<character::Character>),
    // Tilemap(Entry<Tilemap>),
    // Terrain(Entry<terrain::Terrain>),
    // Room(Entry<map::room::RoomModel>),
    // SightRules(Entry<sight_options::SightRules>),
    // settings
    // RenderSettings(Singleton<settings::render_settings::RenderSettings>),
    ElementsSettings(Singleton<settings::elements_settings::ElementsSettings>),
}

impl Model for ModModel {
    fn required_singletons() -> Vec<&'static Shape> {
        vec![
            &settings::elements_settings::ElementsSettings::SHAPE,
        ]
    }
}

impl FileAsset for ModModel {
    const EXTENSIONS: &'static [&'static str] = &["yml", "yaml"];

    fn from_bytes(bytes: Cow<[u8]>) -> Result<Self, BoxedError> {
        load_jsonlike_yaml(&bytes)
    }
}
