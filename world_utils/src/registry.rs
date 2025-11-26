use crate::handler::{ComponentHandler, ComponentTag, RegisteredComponent};
use hecs::{Entity, World};
use std::any::TypeId;
use std::sync::{Arc, OnceLock};
use utils::map::{HashMap, OrderMap};

#[derive(Debug, Default)]
pub struct KnownComponents {
    all: KnownComponentsStore,
    by_tag: HashMap<ComponentTag, KnownComponentsStore>,
}

#[derive(Debug)]
pub struct KnownComponentsRef<'a>(Option<&'a KnownComponentsStore>);

#[derive(Debug, Default)]
struct KnownComponentsStore {
    by_id: OrderMap<&'static str, Arc<dyn ComponentHandler>>,
    by_type: OrderMap<TypeId, Arc<dyn ComponentHandler>>,
}

static KNOWN_COMPONENTS: OnceLock<KnownComponents> = OnceLock::new();

impl KnownComponents {
    #[inline]
    #[must_use]
    pub fn instance() -> &'static Self {
        KNOWN_COMPONENTS
            .get()
            .unwrap_or_else(|| panic!("KnownComponents not initialized"))
    }

    pub fn init(init: impl FnOnce(&mut Self)) {
        let mut was_init = false;
        KNOWN_COMPONENTS.get_or_init(|| {
            was_init = true;
            let mut instance = Self::default();
            init(&mut instance);
            instance
        });

        assert!(was_init, "KnownComponents already initialized");
    }

    pub fn register<T: RegisteredComponent>(&mut self) {
        self.register_handler(Arc::new(T::component_handler()));
    }

    #[allow(clippy::needless_pass_by_value)]
    pub fn register_handler(&mut self, handler: Arc<dyn ComponentHandler>) {
        self.all.register_handler(handler.clone());
        for tag in handler.meta().tags() {
            self.by_tag
                .entry(*tag)
                .or_default()
                .register_handler(handler.clone());
        }
    }

    #[inline]
    #[must_use]
    pub fn get_by_id(&self, id: &str) -> Option<&Arc<dyn ComponentHandler>> {
        self.all.get_by_id(id)
    }

    #[inline]
    #[must_use]
    pub fn get_by_type(&self, type_id: &TypeId) -> Option<&Arc<dyn ComponentHandler>> {
        self.all.get_by_type(type_id)
    }

    #[inline]
    #[must_use]
    pub fn with_tag(&self, tag: &ComponentTag) -> KnownComponentsRef<'_> {
        self.by_tag
            .get(tag)
            .map_or(KnownComponentsRef(None), |x| KnownComponentsRef(Some(x)))
    }

    pub fn remove_all_with_tag(
        &self,
        tag: &ComponentTag,
        world: &mut World,
        ent: Entity,
    ) -> Result<(), hecs::NoSuchEntity> {
        let handlers = self.with_tag(tag);

        let comps = world.entity(ent)?.component_types().collect::<Vec<_>>();

        for x in comps {
            let Some(handler) = handlers.get_by_type(&x) else {
                continue;
            };

            handler
                .remove(world, ent)
                .expect("entity is present and has the component");
        }

        Ok(())
    }

    #[inline]
    #[must_use]
    pub fn is_type_registered(&self, type_id: TypeId) -> bool {
        self.all.by_type.contains_key(&type_id)
    }
}

impl KnownComponentsRef<'_> {
    #[inline]
    #[must_use]
    pub fn get_by_id(&self, id: &str) -> Option<&Arc<dyn ComponentHandler>> {
        self.0?.get_by_id(id)
    }

    #[inline]
    #[must_use]
    pub fn get_by_type(&self, type_id: &TypeId) -> Option<&Arc<dyn ComponentHandler>> {
        self.0?.get_by_type(type_id)
    }
}

impl KnownComponentsStore {
    #[inline]
    #[must_use]
    fn get_by_id(&self, id: &str) -> Option<&Arc<dyn ComponentHandler>> {
        self.by_id.get(id)
    }

    #[inline]
    #[must_use]
    fn get_by_type(&self, type_id: &TypeId) -> Option<&Arc<dyn ComponentHandler>> {
        self.by_type.get(type_id)
    }

    #[allow(clippy::needless_pass_by_value)] // can't use ref here due to dynamic dispatch
    fn register_handler(&mut self, handler: Arc<dyn ComponentHandler>) {
        let id = handler.id();
        let type_id = handler.type_id();

        if let Some(other) = self.by_id.insert(id, handler.clone()) {
            assert_eq!(
                other.type_id(),
                type_id,
                "Failed to register component handler {:?}, because id {:?} is already occupied by handler {:?}",
                &*handler,
                id,
                &*other
            );
        }

        if let Some(other) = self.by_type.insert(type_id, handler.clone()) {
            assert_eq!(
                other.type_id(),
                type_id,
                "Failed to register component handler {:?}, because type_id {:?} is already occupied by handler {:?}",
                &*handler,
                type_id,
                &*other
            );
        }
    }
}
