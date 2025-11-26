use schemars::JsonSchema;

pub mod opt_color {
    
    use serde::{Deserialize as _, Deserializer, Serialize as _, Serializer};

    pub fn serialize<S>(c: &Option<macroquad::color::Color>, s: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        c.map(|c| c.to_vec().to_array()).serialize(s)
    }

    pub fn deserialize<'de, D>(d: D) -> Result<Option<macroquad::color::Color>, D::Error>
    where
        D: Deserializer<'de>,
    {
        match Option::<super::color::ColorDataSerialized>::deserialize(d)? {
            None => {
                Ok(None)
            }
            Some(data) => {
                Ok(Some(data.into_color::<D>()?))
            }
        }
    }
}

pub mod color {
    use schemars::JsonSchema;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use serde::de::Error as _;

    pub fn serialize<S>(c: &macroquad::color::Color, s: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        c.to_vec().to_array().serialize(s)
    }

    pub fn deserialize<'de, D>(d: D) -> Result<macroquad::color::Color, D::Error>
    where
        D: Deserializer<'de>,
    {
        ColorDataSerialized::deserialize(d)?.into_color::<D>()
    }

    #[derive(Serialize, Deserialize, Debug, Clone, JsonSchema)]
    #[serde(untagged)]
    pub enum ColorDataSerialized {
        String(String),
        Array([f32; 4]),
        Obj { r: f32, g: f32, b: f32, a: f32 },
    }

    impl ColorDataSerialized {
        pub fn into_color<'de, D: Deserializer<'de>>(self) -> Result<macroquad::color::Color, D::Error> {
            match self {
                ColorDataSerialized::String(string) => {
                    let data = csscolorparser::parse(&string)
                        .map_err(|e| D::Error::custom(format!("color format error: {e}")))?;
                    Ok(macroquad::color::Color::new(data.r, data.g, data.b, data.a))
                }
                ColorDataSerialized::Array(array) => Ok(macroquad::color::Color::from(array)),
                ColorDataSerialized::Obj { r, g, b, a } => Ok(macroquad::color::Color::new(r, g, b, a)),
            }
        }
    }
}

#[derive(JsonSchema)]
pub struct IVec2Schema {
    pub x: i32,
    pub y: i32,
}