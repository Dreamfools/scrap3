use facet::Facet;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use assets::common::weighted::WeightedCollection;
use registry::registry::id::IdRef;
use crate::model::registries::element::Element;

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, Facet)]
pub struct ElementsSettings{
    pub palette: WeightedCollection<IdRef<Element>>
}