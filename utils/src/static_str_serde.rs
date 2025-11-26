use serde::{Deserialize, Serialize};
use std::fmt::{Debug, Display};
use std::ops::Deref;
use ustr::Ustr;

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize)]
#[serde(transparent)]
pub struct SerdeStr(pub &'static str);

impl Debug for SerdeStr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

impl Display for SerdeStr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<&'static str> for SerdeStr {
    fn from(s: &'static str) -> Self {
        SerdeStr(s)
    }
}

impl From<SerdeStr> for &'static str {
    fn from(s: SerdeStr) -> Self {
        s.0
    }
}

impl From<SerdeStr> for Ustr {
    fn from(s: SerdeStr) -> Self {
        Ustr::from(s.0)
    }
}

impl Deref for SerdeStr {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        self.0
    }
}

impl<'de> Deserialize<'de> for SerdeStr {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s: &str = Deserialize::deserialize(deserializer)?;
        let s = Ustr::from(s);
        Ok(SerdeStr(s.as_str()))
    }
}
