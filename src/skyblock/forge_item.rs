use std::{fs::File, io::Read};

use serde::Deserialize;
use serde_json::{Value, from_str};

use crate::{error::Error, skyblock::Item};

/// A forge recipe
#[derive(Debug, Deserialize, PartialEq, Eq)]
pub struct ForgeRecipe {
    /// Duration in seconds
    pub duration: u32,

    /// Symbolizes data that i don't find useful to be named
    #[serde(flatten)]
    pub extra: Value,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
pub struct ForgeItem {
    /// Name of the item i.e `REFINED_MITHRIL`
    #[serde(rename = "internalname")]
    pub internal_name: String,

    /// List of recipes for the item
    pub recipes: Vec<ForgeRecipe>,

    /// Symbolizes data that i don't find useful to be named
    #[serde(flatten)]
    pub extra: Value,
}

impl Item for ForgeItem {
    fn from_file<P: AsRef<std::path::Path>>(path: P) -> Result<Self, Error> {
        let mut file = File::open(path)?;
        let mut buf = String::new();

        file.read_to_string(&mut buf)?;

        Ok(from_str(buf.as_str())?)
    }

    fn from_string(string: impl ToString) -> Result<Self, Error> {
        Ok(from_str(string.to_string().as_str())?)
    }
}
