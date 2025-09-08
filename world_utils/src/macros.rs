pub use paste;

#[macro_export]
macro_rules! __inner__count_tts {
    () => { 0 };
    ($odd:tt $($a:tt $b:tt)*) => { ($crate::__inner__count_tts!($($a)*) << 1) | 1 };
    ($($a:tt $even:tt)*) => { $crate::__inner__count_tts!($($a)*) << 1 };
}

#[macro_export]
macro_rules! component {
    ($ty:ty $( : $($req:path),+ $(,)? )? $( { $($field_name:ident: $field_value:expr;)* } )?) => {
        $crate::macros::paste::paste! {
            mod [<$ty:lower _handler>] {
                use super::*;

                impl $crate::handler::RegisteredComponent for $ty {
                    fn component_handler() -> impl $crate::handler::ComponentHandler {
                        Handler
                    }
                }

                #[derive(Debug)]
                struct Handler;

                static METADATA: std::sync::LazyLock::<$crate::handler::ComponentMetadata> =
                    std::sync::LazyLock::new(|| {
                        let b = $crate::handler::ComponentMetadata::builder();

                        $(
                            let b = b.requirements([$(std::any::TypeId::of::<$req>(),)*].into());
                        )*

                        $(
                            $(
                                let b = b.$field_name($field_value);
                            )*
                        )*
                        b.build()
                    });

                impl Handler {
                    const fn dyn_factory() -> $crate::handler::ComponentHandlerFactory {
                        $crate::handler::ComponentHandlerFactory(|| std::sync::Arc::new(Self))
                    }
                }

                inventory::submit! {
                    Handler::dyn_factory()
                }

                impl $crate::handler::ComponentHandler for Handler {
                    fn type_id(&self) -> std::any::TypeId {
                        std::any::TypeId::of::<$ty>()
                    }

                    fn id(&self) -> &'static str {
                        stringify!($ty)
                    }

                    fn meta(&self) -> &$crate::handler::ComponentMetadata {
                        &*METADATA
                    }

                    fn remove(&self, world: &mut hecs::World, ent: hecs::Entity) -> Result<(), hecs::ComponentError> {
                        world.remove_one::<$ty>(ent)?;
                        Ok(())
                    }

                    fn debug(&self, ent: hecs::EntityRef, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        std::fmt::Debug::fmt(&ent.get::<&$ty>().unwrap(), f)
                    }

                    fn serialize(&self, ent: hecs::EntityRef) -> Result<$crate::serde::DynValue, $crate::serde::DynValueError> {
                        $crate::serde::to_dyn_value(&*ent.get::<&$ty>().unwrap())
                    }

                    fn deserialize(&self, ent: &mut hecs::EntityBuilder, value: $crate::serde::DynValue) -> Result<(), $crate::serde::DynValueError> {
                        ent.add($crate::serde::from_dyn_value::<$ty>(value)?);
                        Ok(())
                    }
                }
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use crate::handler::ComponentTag;
    use serde::{Deserialize, Serialize};

    const TAG_A: ComponentTag = ComponentTag::new("a");

    #[derive(Debug, Serialize, Deserialize)]
    struct TestComponent {
        a: i32,
        b: String,
    }

    component!(TestComponent {
        tags: &[TAG_A];
    });
}
