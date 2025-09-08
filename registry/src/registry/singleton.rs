use facet::Facet;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, Facet)]
#[facet(registry_singleton)]
#[serde(transparent)]
pub struct Singleton<T: Sized>(T);

impl<T: Sized> Singleton<T> {
    pub fn new(item: T) -> Self {
        Self(item)
    }

    pub fn item(&self) -> &T {
        &self.0
    }
}