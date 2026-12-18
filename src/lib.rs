mod api;
pub use api::HypixelAPI;
mod error;
pub use error::Error;
pub mod skyblock;
pub use error::ErrorResponse;
pub use jiff;

#[cfg(test)]
mod tests {
    use jiff::{SignedDuration, Timestamp};

    use crate::api::HypixelAPI;

    #[tokio::test]
    async fn test_skyblock_player() {
        let api = HypixelAPI::new(&"token".to_string());

        let player = api
            .skyblock_player("fa08a8eb-ad97-4ce2-917b-49670fbcd46f", "Lemon")
            .await;

        let process = player
            .as_ref()
            .unwrap()
            .get_forge_processes()
            .unwrap()
            .unwrap()
            .get("1")
            .cloned()
            .unwrap();

        println!(
            "{:#?}",
            player
                .as_ref()
                .unwrap()
                .is_forge_entry_finished(
                    &process,
                    SignedDuration::from_millis(21_600_000),
                    Timestamp::now()
                )
                .unwrap()
        );
    }
}
