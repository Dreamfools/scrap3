use std::ops::{Deref, DerefMut};
use crate::registry::KnownComponents;
use hecs::serialize::row::{DeserializeContext, SerializeContext};
use hecs::{EntityBuilder, EntityRef, World};
use serde::de::{Error as _, MapAccess};
use serde::ser::{Error as _, SerializeMap};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

pub type DynValue = serde_json::Value;
pub type DynValueError = serde_json::Error;
pub use serde_json::from_value as from_dyn_value;
pub use serde_json::to_value as to_dyn_value;

pub struct WorldSerdeContext;

impl DeserializeContext for WorldSerdeContext {
    fn deserialize_entity<'de, M>(
        &mut self,
        mut map: M,
        entity: &mut EntityBuilder,
    ) -> Result<(), M::Error>
    where
        M: MapAccess<'de>,
    {
        let comps = KnownComponents::instance();

        while let Some((key, value)) = map.next_entry::<String, DynValue>()? {
            let Some(handler) = comps.get_by_id(&key) else {
                return Err(M::Error::custom(format!("Unknown component id: {key}")));
            };

            handler
                .deserialize(entity, value)
                .map_err(M::Error::custom)?;
        }

        Ok(())
    }
}

impl SerializeContext for WorldSerdeContext {
    fn serialize_entity<S>(&mut self, entity: EntityRef<'_>, mut map: S) -> Result<S::Ok, S::Error>
    where
        S: SerializeMap,
    {
        let comps = KnownComponents::instance();

        for id in entity.component_types() {
            let Some(handler) = comps.get_by_type(&id) else {
                return Err(S::Error::custom(format!(
                    "Unregistered component type: {id:?}"
                )));
            };

            let value = handler.serialize(entity).map_err(S::Error::custom)?;

            map.serialize_entry(handler.id(), &value)?;
        }

        map.end()
    }
}

pub struct WoldSerialize<'a>(pub &'a World);

impl Serialize for WoldSerialize<'_> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        hecs::serialize::row::serialize(self.0, &mut WorldSerdeContext, serializer)
    }
}
pub struct WoldDeserialize(pub World);

impl<'de> Deserialize<'de> for WoldDeserialize {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Ok(Self(hecs::serialize::row::deserialize(
            &mut WorldSerdeContext,
            deserializer,
        )?))
    }
}

#[derive(Default)]
pub struct SerializableWorld(pub World);

impl Serialize for SerializableWorld {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        WoldSerialize(&self.0).serialize(serializer)
    }
}

impl <'de> Deserialize<'de> for SerializableWorld {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        WoldDeserialize::deserialize(deserializer).map(|w| Self(w.0))
    }
}

impl Deref for SerializableWorld {
    type Target = World;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for SerializableWorld {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}