use crate::serde::{DynValue, DynValueError};
use hecs::{Entity, EntityBuilder, EntityRef, World};
use std::any::TypeId;
use std::fmt::{Debug, Formatter};

pub trait ComponentHandler: Debug + Send + Sync + 'static {
    fn type_id(&self) -> TypeId;

    fn id(&self) -> &'static str;

    fn meta(&self) -> &ComponentMetadata;

    fn remove(&self, world: &mut World, ent: Entity) -> Result<(), hecs::ComponentError>;

    fn debug(&self, ent: EntityRef, f: &mut Formatter<'_>) -> std::fmt::Result;

    fn serialize(&self, ent: EntityRef) -> Result<DynValue, DynValueError>;

    fn deserialize(&self, ent: &mut EntityBuilder, value: DynValue) -> Result<(), DynValueError>;
}

pub struct ComponentHandlerFactory(pub fn() -> std::sync::Arc<dyn ComponentHandler>);
inventory::collect!(ComponentHandlerFactory);

pub trait RegisteredComponent {
    fn component_handler() -> impl ComponentHandler;
}

#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq)]
pub struct ComponentTag(&'static str);

impl ComponentTag {
    #[inline]
    #[must_use]
    pub const fn new(tag: &'static str) -> Self {
        Self(tag)
    }
}

#[derive(Debug, bon::Builder)]
pub struct ComponentMetadata {
    #[builder(default)]
    requirements: Vec<TypeId>,
    #[builder(default)]
    tags: &'static [ComponentTag],
}

impl ComponentMetadata {
    #[inline]
    #[must_use]
    pub fn requirements(&self) -> &[TypeId] {
        &self.requirements
    }

    #[inline]
    #[must_use]
    pub fn tags(&self) -> &'static [ComponentTag] {
        self.tags
    }
}
