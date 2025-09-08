use crate::path::{FieldPath, Segment};
use crate::registry::entry::Entry;
use crate::registry::id::{IdRef, RawId};
use crate::registry::TraverseRegistry;
use facet::{Def, Facet, ShapeAttribute, Type, UserType};
use facet_reflect::{HasFields as _, Peek};
use miette::bail;
use crate::registry::singleton::Singleton;

pub fn traverse<T: Facet<'static>>(
    item: &T,
    path: &FieldPath,
    registry: &mut impl TraverseRegistry,
) -> miette::Result<()> {
    let peek = Peek::new(item);
    let mut path = path.clone();
    traverse_inner(peek, &mut path, registry)
}

fn traverse_inner(
    item: Peek,
    path: &mut FieldPath,
    registry: &mut impl TraverseRegistry,
) -> miette::Result<()> {
    let item = item.innermost_peek();
    let shape = item.shape();
    match shape.def {
        Def::Undefined => {
            match shape.ty {
                Type::Primitive(_) => {
                    // nothing to do for primitives
                }
                Type::Sequence(_) => {
                    let item = item
                        .into_tuple()
                        .expect("shape declares a tuple as the last resort");
                    for (i, (_, value)) in item.fields().enumerate() {
                        path.with_segment(Segment::TupleIndex(i), |path| {
                            traverse_inner(value, path, registry)
                        })?;
                    }
                }
                Type::User(ty) => {
                    match ty {
                        UserType::Struct(_) => {
                            const ID_REF_NAME: &str = IdRef::<()>::SHAPE.type_identifier;
                            const ENTRY_NAME: &str = Entry::<()>::SHAPE.type_identifier;
                            const SINGLETON_NAME: &str = Singleton::<()>::SHAPE.type_identifier;

                            let item = item.into_struct().expect("shape declares a struct");

                            match shape.type_identifier {
                                ID_REF_NAME
                                    if shape
                                        .attributes
                                        .contains(&ShapeAttribute::Arbitrary("registry_id")) =>
                                {
                                    let id = item.field(0).expect("IdRef has first field as RawId");
                                    let id =
                                        id.get::<RawId>().expect("IdRef first field is a RawId");
                                    let ty_arg = shape.type_params[0].shape();
                                    registry.id_ref_seen(path, ty_arg, *id)?;
                                    return Ok(());
                                }
                                ENTRY_NAME
                                    if shape
                                        .attributes
                                        .contains(&ShapeAttribute::Arbitrary("registry_entry")) =>
                                {
                                    let ty_arg = shape.type_params[0].shape();
                                    let id = item.field(0).expect("Entry has first field as RawId");
                                    let id =
                                        id.get::<RawId>().expect("Entry first field is a RawId");
                                    let value =
                                        item.field(1).expect("Entry has second field as value");
                                    traverse_inner(value, path, registry)?;
                                    registry.entry_seen(path, ty_arg, *id, value)?;
                                    return Ok(());
                                }
                                SINGLETON_NAME
                                    if shape
                                        .attributes
                                        .contains(&ShapeAttribute::Arbitrary("registry_singleton")) =>
                                {
                                    let ty_arg = shape.type_params[0].shape();
                                    let value =
                                        item.field(0).expect("Entry has first field as value");
                                    traverse_inner(value, path, registry)?;
                                    registry.singleton_seen(path, ty_arg, value)?;
                                    return Ok(());
                                }
                                _ => {
                                    // proceed as usual
                                }
                            }
                            for (field, value) in item.fields() {
                                path.with_segment(
                                    Segment::Field(field.name.to_string()),
                                    |path| traverse_inner(value, path, registry),
                                )?;
                            }
                        }
                        UserType::Enum(_) => {
                            let item = item.into_enum().expect("shape declares an enum");
                            let variant_name = item
                                .variant_name_active()
                                .expect("enum has an active variant");
                            path.with_segment(
                                Segment::EnumVariant(variant_name.to_string()),
                                |path| -> miette::Result<()> {
                                    for (field, peek) in item.fields() {
                                        path.with_segment(
                                            Segment::Field(field.name.to_string()),
                                            |path| traverse_inner(peek, path, registry),
                                        )?;
                                    }
                                    Ok(())
                                },
                            )?;
                        }
                        UserType::Union(_) => {
                            bail!("Encountered a union type at path: {}", path.format_path());
                        }
                        UserType::Opaque => {
                            // Opaque types are not traversed
                            return Ok(());
                        }
                    }
                }
                Type::Pointer(_) => {
                    unreachable!()
                }
            }
        }
        Def::Scalar => {
            // nothing to do for scalars
        }
        Def::Map(_) => {
            let item = item.into_map().expect("shape declares a map");
            for (k, v) in item.iter() {
                path.with_segment(Segment::MapKey, |path| traverse_inner(k, path, registry))?;
                let key_name = name_of_peek(k);
                path.with_segment(Segment::MapEntry(key_name), |path| {
                    traverse_inner(v, path, registry)
                })?;
            }
        }
        Def::Set(_) => {
            let item = item.into_set().expect("shape declares a set");
            for v in item.iter() {
                path.with_segment(Segment::SetEntry, |path| traverse_inner(v, path, registry))?;
            }
        }
        Def::List(_) | Def::Array(_) | Def::Slice(_) => {
            let item = item
                .into_list_like()
                .expect("shape declares a list-like structure");
            for (i, v) in item.iter().enumerate() {
                path.with_segment(Segment::ListIndex(i), |path| {
                    traverse_inner(v, path, registry)
                })?;
            }
        }
        Def::Option(_) => {
            let item = item.into_option().expect("shape declares an option");
            if let Some(v) = item.value() {
                path.with_segment(Segment::EnumVariant("Some".to_string()), |path| {
                    traverse_inner(v, path, registry)
                })?;
            }
        }
        Def::Pointer(_) => {
            bail!("Encountered a pointer at path: {}", path.format_path());
        }
    }
    Ok(())
}

fn name_of_peek(k: Peek) -> String {
    k.to_string()
}
