use std::io;

use serde::Deserialize;
use serde_json::Value;
use thiserror::Error;

/// Error response from the API
#[derive(Debug, Deserialize)]
pub struct ErrorResponse {
    /// Cause of the error
    pub cause: String,

    /// Symbolizes data that i don't find useful to be named
    #[serde(flatten)]
    pub extra: Value,
}

/// Error enum
#[derive(Error, Debug)]
pub enum Error {
    /// Error when doing a request, comes from [`reqwest`]
    #[error("Reqwest Error `{0}`")]
    Request(#[from] reqwest::Error),

    /// Error parsing an url, comes from [`url`]
    #[error("Url parse error `{0}`")]
    UrlParse(#[from] url::ParseError),

    /// Error when a field is missing from the json data
    #[error("Field `{0}` is missing from the data")]
    FieldMissing(String),

    /// Error that comes from the hypixel api
    #[error("Api Error code {code}: {cause}")]
    Api { code: u16, cause: String },

    /// Error when a call to [`crate::api::HypixelAPI::skyblock_player`] is made with a player is not present in the  given `profile`
    #[error("Player with uuid : {uuid} is missing from the profile {profile_name}")]
    MissingProfilePlayer { uuid: String, profile_name: String },

    /// Error when a call to [`crate::api::HypixelAPI::skyblock_player`] is made with a player that does not have the given `profile`
    #[error("No profile name {profile_name} is associated with player {uuid}")]
    NoProfile { uuid: String, profile_name: String },

    /// Error relating to dates and time, comes from [`jiff`]
    #[error("Jiff Error `{0}`")]
    Jiff(#[from] jiff::Error),

    /// Error relating to Io, comes from [`io`]
    #[error("IO Error `{0}`")]
    IO(#[from] io::Error),

    /// Error relating to json, comes from [`serde`]
    #[error("Serde error `{0}`")]
    Serde(#[from] serde_json::Error),
}
