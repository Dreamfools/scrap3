use facet::{Def, Facet, Shape, Type, UserType, ValueVTable, value_vtable};
use float_ord::FloatOrd;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::fmt::{Debug, Formatter};
use std::hash::{Hash, Hasher};
use std::ops::Deref;

#[derive(Copy, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ColorModel(
    #[serde(with = "utils::serde_with::color")]
    #[schemars(with = "utils::serde_with::color::ColorDataSerialized")]
    pub macroquad::color::Color,
);

#[inline]
#[must_use]
pub const fn default_white() -> ColorModel {
    ColorModel(macroquad::color::WHITE)
}

#[inline]
#[must_use]
pub fn is_default_white(c: &ColorModel) -> bool {
    c.0 == macroquad::color::WHITE
}

impl Hash for ColorModel {
    fn hash<H: Hasher>(&self, state: &mut H) {
        FloatOrd(self.r).hash(state);
        FloatOrd(self.g).hash(state);
        FloatOrd(self.b).hash(state);
        FloatOrd(self.a).hash(state);
    }
}

impl PartialEq for ColorModel {
    fn eq(&self, other: &Self) -> bool {
        FloatOrd(self.r) == FloatOrd(other.r)
            && FloatOrd(self.g) == FloatOrd(other.g)
            && FloatOrd(self.b) == FloatOrd(other.b)
            && FloatOrd(self.a) == FloatOrd(other.a)
    }
}

impl Eq for ColorModel {}

impl PartialOrd for ColorModel {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ColorModel {
    fn cmp(&self, other: &Self) -> Ordering {
        FloatOrd(self.r)
            .cmp(&FloatOrd(other.r))
            .then_with(|| FloatOrd(self.g).cmp(&FloatOrd(other.g)))
            .then_with(|| FloatOrd(self.b).cmp(&FloatOrd(other.b)))
            .then_with(|| FloatOrd(self.a).cmp(&FloatOrd(other.a)))
    }
}

impl Debug for ColorModel {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let rgba: [u8; 4] = self.0.into();
        if self.a == 1.0 {
            write!(f, "#{:02x}{:02x}{:02x}", rgba[0], rgba[1], rgba[2])
        } else {
            write!(
                f,
                "RGBA#{:02x}{:02x}{:02x}{:02x}",
                rgba[0], rgba[1], rgba[2], rgba[3]
            )
        }
    }
}

impl Deref for ColorModel {
    type Target = macroquad::color::Color;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

unsafe impl Facet<'static> for ColorModel {
    const SHAPE: &'static Shape = &const {
        Shape::builder_for_sized::<Self>()
            .def(Def::Undefined)
            .type_identifier("ColorModel")
            .ty(Type::User(UserType::Opaque))
            .build()
    };

    const VTABLE: &'static ValueVTable = &const {
        let vtable = value_vtable!(ColorModel, |f, _opts| write!(
            f,
            "{}",
            Self::SHAPE.type_identifier
        ));
        vtable
    };
}
