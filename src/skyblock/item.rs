use std::path::Path;

use crate::error::Error;

/// Trait to symbolize an item using the NEU repo (<https://github.com/NotEnoughUpdates/NotEnoughUpdates-REPO>) format.
pub trait Item {
    /// Create item from a file taken from a path
    ///
    /// # Errors
    /// Returns `Err` if reading the file fails or if the deserialization fails
    fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, Error>
    where
        Self: std::marker::Sized;

    /// Create item from a [`String`]
    ///
    /// # Errors
    /// Returns `Err` if the deserialization fails
    fn from_string(string: impl ToString) -> Result<Self, Error>
    where
        Self: std::marker::Sized;
}
