use crate::handler::ComponentHandler;
use crate::registry::KnownComponents;
use hecs::{EntityRef, World};
use std::any::TypeId;
use std::fmt::{Debug, Formatter};

#[inline]
#[must_use]
pub fn debug_world(world: &World) -> impl Debug + '_ {
    let handlers = KnownComponents::instance();

    WorldDebug(handlers, world)
}

#[inline]
#[must_use]
pub fn debug_entity(ent: EntityRef<'_>) -> impl Debug + '_ {
    let handlers = KnownComponents::instance();

    EntityDebug(handlers, ent)
}

struct WorldDebug<'a>(&'static KnownComponents, &'a World);

impl Debug for WorldDebug<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let mut d = f.debug_map();

        for ent in self.1.iter() {
            d.entry(&ent.entity(), &EntityDebug(self.0, ent));
        }

        d.finish()
    }
}

struct EntityDebug<'a>(&'static KnownComponents, EntityRef<'a>);

impl Debug for EntityDebug<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let mut d = f.debug_list();

        for ty in self.1.component_types() {
            let comp = self.0.get_by_type(&ty);
            d.entry(&ComponentDebug(comp.map(|x| &**x), self.1, &ty));
        }

        d.finish()
    }
}

struct ComponentDebug<'a, 'handler>(
    Option<&'handler dyn ComponentHandler>,
    EntityRef<'a>,
    &'a TypeId,
);

impl Debug for ComponentDebug<'_, '_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self.0 {
            None => {
                write!(f, "Unknown component type {:?}", self.2)
            }
            Some(h) => h.debug(self.1, f),
        }
    }
}
