use crate::debug::debug_entity;
use crate::registry::KnownComponents;
use hecs::{Entity, Query, World};
use std::any::TypeId;
use std::fmt::{Display, Formatter};
use std::sync::OnceLock;
use thiserror::Error;
use tracing::instrument;
use utils::map::HashMap;

#[derive(Debug, Default, Error)]
pub struct Halt {
    pub message: Option<String>,
}

impl Halt {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: Some(message.into()),
        }
    }
}

impl Display for Halt {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        if let Some(message) = &self.message {
            write!(f, "Halt state encountered: {message}")
        } else {
            write!(
                f,
                "Halt state encountered, check the logs above for details"
            )
        }
    }
}

pub type HaltResult<T> = Result<T, Halt>;

#[instrument(skip_all, level = "error")]
pub fn check_unregistered_components(world: &World) -> HaltResult<()> {
    if !cfg!(debug_assertions) {
        return Ok(());
    }
    let mut has_unregistered = false;
    let mut has_unmet_dependencies = false;
    let handler = KnownComponents::instance();
    let mut unmet_requirements = HashMap::<&'static str, Vec<&'static str>>::default();
    let mut types: Vec<TypeId> = vec![TypeId::of::<()>()];
    for x in world.iter() {
        unmet_requirements.clear();
        types.clear();
        types.extend(x.component_types());

        let mut has_local_unregistered = false;
        for ty in &types {
            let Some(known) = handler.get_by_type(ty) else {
                has_local_unregistered = true;
                continue;
            };

            for req in known.meta().requirements() {
                if !types.contains(req) {
                    unmet_requirements
                        .entry(known.id())
                        .or_default()
                        .push(handler.get_by_type(req).map_or("<unknown>", |h| h.id()));
                }
            }
        }

        if has_local_unregistered {
            has_unregistered = true;
            tracing::error!(
                id = ?x.entity(),
                entity = ?debug_entity(x),
                "Entity contains unregistered component types"
            );
        }
        if !unmet_requirements.is_empty() {
            has_unmet_dependencies = true;
            tracing::error!(
                id = ?x.entity(),
                entity = ?debug_entity(x),
                requirements = ?unmet_requirements,
                "Entity contains components with unmet requirements",
            );
        }
    }

    if has_unregistered {
        return Err(Halt::new("World contains unregistered components"));
    }
    if has_unmet_dependencies {
        return Err(Halt::new("World contains unmet dependencies"));
    }

    Ok(())
}

#[instrument(skip_all, level = "error")]
pub fn assert_query_empty<Q: Query>(world: &mut World, msg: impl FnOnce(&[Entity]) -> String) {
    let ids: Vec<_> = world
        .query_mut::<()>()
        .with::<Q>()
        .into_iter()
        .map(|x| x.0)
        .collect();

    if !ids.is_empty() {
        world_assertion_failed(world, msg(&ids));
    }
}

static PANIC_WORLD_INFO: OnceLock<Vec<u8>> = OnceLock::new();

pub fn get_panic_world_info() -> Option<&'static [u8]> {
    PANIC_WORLD_INFO.get().map(Vec::as_slice)
}

fn world_assertion_failed(world: &World, message: impl Display) {
    set_world_panic_info(world);

    panic!("{}", message)
}
fn set_world_panic_info(world: &World) {
    let w = crate::serde::WoldSerialize(world);
    match serde_json::to_vec(&w) {
        Ok(data) => {
            let _ = PANIC_WORLD_INFO.set(data);
        }
        Err(err) => {
            tracing::error!(?err, "Failed to serialize world");
        }
    }
}

#[macro_export]
macro_rules! halt_assert {
    ($condition:expr; $($arg:tt)*) => {
        if !$condition {
            $crate::halt!($($arg)*);
        }
    };
}

#[macro_export]
macro_rules! halt_assert_eq {
    ($left:expr; $right:expr, $($arg:tt)*) => {
        if $left != $right {
            $crate::halt!($($arg)*);
        }
    };
}

#[macro_export]
macro_rules! halt_assert_ne {
    ($left:expr; $right:expr, $($arg:tt)*) => {
        if $left == $right {
            $crate::halt!($($arg)*);
        }
    };
}

#[macro_export]
macro_rules! halt {
    () => {
        return Err($crate::checks::Halt::default());
    };
    ($($arg:tt)*) => {
        tracing::error!($($arg)*);
        return Err($crate::checks::Halt::default());
    };
}
