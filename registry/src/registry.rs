use crate::path::FieldPath;
use facet::{Facet, Shape};
use facet_reflect::Peek;
use id::RawId;

pub mod reflect_registry;
pub mod shaped_map;
pub mod entry;
pub mod singleton;
pub mod id;

pub trait TraverseRegistry {
    fn id_ref_seen(
        &mut self,
        path: &FieldPath,
        ty_shape: &'static Shape,
        id: RawId,
    ) -> miette::Result<()>;

    fn entry_seen(
        &mut self,
        path: &FieldPath,
        ty_shape: &'static Shape,
        id: RawId,
        entry: Peek,
    ) -> miette::Result<()>;

    fn singleton_seen(
        &mut self,
        path: &FieldPath,
        ty_shape: &'static Shape,
        singleton: Peek,
    ) -> miette::Result<()>;
}

/// A convenience function to register an ID reference in the registry.
pub fn id_ref_seen<T: Facet<'static>>(registry: &mut impl TraverseRegistry, path: &FieldPath, id: RawId) -> miette::Result<()> {
    let shape = T::SHAPE;
    registry.id_ref_seen(path, shape, id)
}

/// A convenience function to register an entry in the registry.
pub fn entry_seen<T: Facet<'static>>(registry: &mut impl TraverseRegistry, path: &FieldPath, id: RawId, entry: &T) -> miette::Result<()> {
    let shape = T::SHAPE;
    registry.entry_seen(path, shape, id, Peek::new(entry))
}


