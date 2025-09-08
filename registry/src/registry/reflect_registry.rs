use crate::path::FieldPath;
use crate::registry::TraverseRegistry;
use crate::registry::id::{IdRef, RawId};
use crate::registry::shaped_map::{ShapedMap, ShapedStorage, shaped_default};
use facet::{CloneIntoFn, Facet, PtrConst, PtrMut, Shape};
use facet_reflect::Peek;
use itertools::Itertools as _;
use std::any::TypeId;
use std::collections::BTreeSet;
use std::collections::hash_map::Entry;
use std::error::Error;
use std::fmt::{Debug, Display, Formatter};
use std::ops::Index;
use ustr::{UstrMap, UstrSet};

#[derive(Debug)]
pub struct ReflectRegistry {
    ids: ShapedMap<UstrMap<Vec<FieldPath>>>,
    entries: ShapedMap<UstrMap<(FieldPath, PtrConst<'static>)>>,
    singletons: ShapedMap<(FieldPath, PtrConst<'static>)>,
}

impl ReflectRegistry {
    #[must_use]
    pub fn singleton<T: Sized + Facet<'static>>(&self) -> &T {
        self.try_singleton()
            .expect("Singleton of type T should be present in the registry")
    }

    #[must_use]
    pub fn try_singleton<'a, T: Sized + Facet<'static>>(&'a self) -> Option<&'a T> {
        let type_id = TypeId::of::<T>();
        let storage = self.singletons.get(&type_id)?;

        debug_assert_eq!(T::SHAPE, storage.shape());
        let ptr = &storage.data().1;

        let reference = unsafe {
            // SAFETY: we checked that the shape matches the type T
            ptr.get::<'a, T>()
        };
        Some(reference)
    }

    /// Returns a reference to the entry with the given `id` and type `T`
    #[must_use]
    pub fn get<'a, T: Sized + Facet<'static>>(&'a self, id: IdRef<T>) -> Option<&'a T> {
        let type_id = TypeId::of::<T>();
        let storage = self.entries.get(&type_id)?;

        debug_assert_eq!(T::SHAPE, storage.shape());
        let ptr = storage.data().get(&id.raw().0)?;

        let reference = unsafe {
            // SAFETY: we checked that the shape matches the type T
            ptr.1.get::<'a, T>()
        };
        Some(reference)
    }

    /// Returns an iterator over all entries of type `T` in the registry
    pub fn iter<'a, T: Sized + Facet<'static>>(
        &'a self,
    ) -> impl Iterator<Item = (IdRef<T>, (&'a FieldPath, &'a T))> {
        let type_id = TypeId::of::<T>();
        self.entries.get(&type_id).into_iter().flat_map(|storage| {
            let stor_shape = storage.shape();
            debug_assert_eq!(T::SHAPE, stor_shape);

            storage.data().iter().map(move |(id, (path, ptr))| {
                // SAFETY: we checked that the shape matches the type T
                let reference = unsafe { ptr.get::<'a, T>() };
                (IdRef::<T>::new(RawId::new(*id)), (path, reference))
            })
        })
    }

    #[must_use]
    pub fn has<T: Sized + Facet<'static>>(&self, id: IdRef<T>) -> bool {
        let type_id = TypeId::of::<T>();
        self.has_raw(type_id, id.raw())
    }

    #[must_use]
    pub fn ids_equal(&self, other: &Self) -> bool {
        for (ty, store) in &self.ids {
            let Some(other_store) = other.ids.get(ty) else {
                if !store.data().is_empty() {
                    return false; // other registry does not have this type
                }
                continue;
            };

            if store.data() != other_store.data() {
                return false;
            }
        }

        for (ty, store) in &other.entries {
            let Some(other_store) = self.entries.get(ty) else {
                if !store.data().is_empty() {
                    return false; // self registry does not have this type
                }
                continue;
            };

            let other_data = other_store.data();
            for (k, v) in store.data().iter() {
                if other_data.get(k).is_none_or(|ov| ov.0 != v.0) {
                    return false; // entries do not match
                }
            }
        }

        if self.singletons.keys().collect::<BTreeSet<_>>()
            != other.singletons.keys().collect::<BTreeSet<_>>()
        {
            return false; // singletons presence does not match
        }

        true
    }

    pub fn item_differences<T: Sized + Facet<'static> + PartialEq>(
        &self,
        other: &Self,
    ) -> impl Iterator<Item = IdRef<T>> {
        let mut differences = UstrSet::default();
        for (id, (_, item)) in self.iter::<T>() {
            let other_item = other.get(id);
            if Some(item) != other_item {
                differences.insert(id.raw().0);
            }
        }
        for (id, (_, item)) in other.iter::<T>() {
            if differences.contains(&id.raw().0) {
                continue; // already found in the first loop
            }
            let self_item = self.get(id);
            if Some(item) != self_item {
                differences.insert(id.raw().0);
            }
        }  

        differences
            .into_iter()
            .map(|id| IdRef::<T>::new(RawId::new(id.as_str())))
    }

    fn has_raw(&self, type_id: TypeId, id: &RawId) -> bool {
        if let Some(storage) = self.entries.get(&type_id) {
            storage.data().contains_key(&id.0)
        } else {
            false
        }
    }
}

impl<T: Sized + Facet<'static>> Index<IdRef<T>> for ReflectRegistry {
    type Output = T;

    fn index(&self, id: IdRef<T>) -> &Self::Output {
        self.get(id).expect("ID should be present in the registry")
    }
}
impl<T: Sized + Facet<'static>> Index<&IdRef<T>> for ReflectRegistry {
    type Output = T;

    fn index(&self, id: &IdRef<T>) -> &Self::Output {
        self.get(*id).expect("ID should be present in the registry")
    }
}

#[derive(Debug)]
pub struct BuildRegistryError {
    pub missing_ids: ShapedMap<UstrMap<Vec<FieldPath>>>,
    pub duplicate_entries: ShapedMap<UstrMap<Vec<FieldPath>>>,
    pub duplicate_singletons: ShapedMap<Vec<FieldPath>>,
    pub missing_singletons: Vec<&'static Shape>,
}

impl Display for BuildRegistryError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        if !self.missing_ids.is_empty() {
            write!(f, "Missing IDs:")?;
            for ids in self.missing_ids.values() {
                write!(f, "\n  {}: ", ids.shape().type_identifier)?;
                for (id, paths) in ids.data() {
                    write!(f, "\n{} ({})", id, paths.len())?;
                    if !paths.is_empty() {
                        write!(
                            f,
                            " at {}",
                            paths
                                .iter()
                                .map(super::super::path::FieldPath::format_path)
                                .join(", ")
                        )?;
                    }
                }
            }
        }

        if !self.duplicate_entries.is_empty() {
            write!(f, "Duplicate entries:")?;
            for entries in self.duplicate_entries.values() {
                write!(f, "\n  {}: ", entries.shape().type_identifier)?;
                for (id, paths) in entries.data() {
                    if !paths.is_empty() {
                        write!(f, "\n    {} ({})", id, paths.len())?;
                        write!(
                            f,
                            " at {}",
                            paths
                                .iter()
                                .map(super::super::path::FieldPath::format_path)
                                .join(", ")
                        )?;
                    }
                }
            }
        }

        if !self.duplicate_singletons.is_empty() {
            write!(f, "Duplicate singletons:")?;
            for paths in self.duplicate_singletons.values() {
                write!(f, "\n  {}: ", paths.shape().type_identifier)?;
                for path in paths.data() {
                    write!(f, "{}", path.format_path())?;
                }
            }
        }

        if !self.missing_singletons.is_empty() {
            write!(f, "Missing singletons:")?;
            for shape in &self.missing_singletons {
                write!(f, "\n  {}", shape.type_identifier)?;
            }
        }

        Ok(())
    }
}

impl Error for BuildRegistryError {}

#[derive(Debug)]
pub struct BuildReflectRegistry {
    registry: ReflectRegistry,
    error: BuildRegistryError,
}

impl Default for BuildReflectRegistry {
    fn default() -> Self {
        Self {
            registry: ReflectRegistry {
                ids: Default::default(),
                entries: Default::default(),
                singletons: Default::default(),
            },
            error: BuildRegistryError {
                missing_ids: Default::default(),
                duplicate_entries: Default::default(),
                duplicate_singletons: Default::default(),
                missing_singletons: Default::default(),
            },
        }
    }
}

impl BuildReflectRegistry {
    /// Returns the built registry if there are no ID errors, otherwise returns
    /// an error containing information about ID errors
    pub fn build(mut self) -> Result<ReflectRegistry, BuildRegistryError> {
        self.error.missing_ids.retain(|_, v| !v.data().is_empty());
        self.error
            .duplicate_entries
            .retain(|_, v| !v.data().is_empty());
        self.error
            .missing_singletons
            .retain(|s| !self.registry.singletons.contains_key(&s.id.get()));
        if self.error.missing_ids.is_empty()
            && self.error.duplicate_entries.is_empty()
            && self.error.missing_singletons.is_empty()
            && self.error.duplicate_singletons.is_empty()
        {
            Ok(self.registry)
        } else {
            Err(self.error)
        }
    }

    /// Indicates that the registry expects singletons of the given shapes to
    /// be present
    pub fn expect_singletons(&mut self, shapes: Vec<&'static Shape>) {
        self.error.missing_singletons.extend(shapes);
    }
}

impl TraverseRegistry for BuildReflectRegistry {
    fn id_ref_seen(
        &mut self,
        path: &FieldPath,
        ty_shape: &'static Shape,
        id: RawId,
    ) -> miette::Result<()> {
        let ty = ty_shape.id.get();

        shaped_default(&mut self.registry.ids, ty_shape)
            .entry(id.0)
            .or_default()
            .push(path.clone());

        if self.registry.has_raw(ty, &id) {
            // id is already present, do nothing
            return Ok(());
        }
        shaped_default(&mut self.error.missing_ids, ty_shape)
            .entry(id.0)
            .or_default()
            .push(path.clone());
        Ok(())
    }

    fn entry_seen(
        &mut self,
        path: &FieldPath,
        ty_shape: &'static Shape,
        id: RawId,
        entry: Peek,
    ) -> miette::Result<()> {
        debug_assert_eq!(ty_shape, entry.shape());

        let ty = ty_shape.id.get();

        let storage = shaped_default(&mut self.registry.entries, ty_shape);

        let result_ptr = clone_peek(entry);

        match storage.entry(id.0) {
            Entry::Occupied(e) => {
                let duplicates = shaped_default(&mut self.error.duplicate_entries, ty_shape)
                    .entry(*e.key())
                    .or_default();
                if duplicates.is_empty() {
                    duplicates.push(e.get().0.clone());
                }
                duplicates.push(path.clone());
            }
            Entry::Vacant(e) => {
                e.insert((path.clone(), result_ptr.as_const()));
            }
        }

        if let Some(ids) = self.error.missing_ids.get_mut(&ty) {
            ids.data_mut().remove(&id.0);
        }

        Ok(())
    }

    fn singleton_seen(
        &mut self,
        path: &FieldPath,
        ty_shape: &'static Shape,
        singleton: Peek,
    ) -> miette::Result<()> {
        debug_assert_eq!(ty_shape, singleton.shape());

        let ty = ty_shape.id.get();

        let cloned = clone_peek(singleton);

        match self.registry.singletons.entry(ty) {
            Entry::Vacant(e) => {
                e.insert(ShapedStorage::new(
                    (path.clone(), cloned.as_const()),
                    ty_shape,
                ));
                Ok(())
            }
            Entry::Occupied(e) => {
                let duplicates = shaped_default(&mut self.error.duplicate_singletons, ty_shape);
                if duplicates.is_empty() {
                    duplicates.push(e.get().data().0.clone());
                }
                duplicates.push(path.clone());
                Ok(())
            }
        }
    }
}

fn clone_peek(entry: Peek) -> PtrMut<'static> {
    let vtable = entry
        .vtable()
        .sized()
        .expect("Registry entries must be sized");
    let clone_into: CloneIntoFn =
        (vtable.clone_into)().expect("Registry data types must implement Clone");
    let ptr = entry
        .shape()
        .allocate()
        .expect("shape should be allocatable");
    let result_ptr: PtrMut<'static> = unsafe {
        // SAFETY: source pointer and destination pointers share the same shape
        // and the target pointer is allocated with the same shape as the source
        //
        // Safety of the newly allocated pointer is provided by Facet, and we depend on it
        clone_into(
            entry
                .data()
                .thin()
                .expect("Registry types must use thin pointers"),
            ptr,
        )
    };
    result_ptr
}
