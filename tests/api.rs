use std::time::Duration;

use hypixel_api_wrapper::{Error, HypixelAPI};
use reqwest::Response;

mod utils;

async fn call_api_wrapper(api: HypixelAPI) -> Result<Response, Error> {
    let params: Vec<(&str, &str)> = vec![];
    api.call_get_api("/v2/skyblock/profiles", params, Duration::ZERO)
        .await
}

mod skyblock_player {
    use std::collections::HashMap;

    use httpmock::{Method::GET, MockServer};
    use hypixel_api_wrapper::HypixelAPI;
    use serde_json::{Value, from_str};

    use crate::utils::{
        PlayerHelper,
        forge::{ForgeEntryHelper, ForgeHelper, SkyblockForgeHelper},
        skill_tree::{SkillNodeHelper, SkillTreeDataHelper},
    };

    const FAKE_UUID: &str = "00000000000000000000000000000001";
    const FAKE_PROFILE_NAME: &str = "Lemon";

    #[tokio::test]
    async fn good() {
        let server = MockServer::start_async().await;

        let body: Value = from_str(include_str!("assets/profiles-good-mock.json")).unwrap();

        let mock = server.mock(|when, then| {
            when.method(GET)
                .path("/v2/skyblock/profiles")
                .query_param("uuid", FAKE_UUID);
            then.status(200).json_body(body);
        });

        let api = HypixelAPI::new_with_url(&"token", &server.base_url());

        let mut actual = api
            .skyblock_player(FAKE_UUID, FAKE_PROFILE_NAME)
            .await
            .unwrap();

        let expected = PlayerHelper::default()
            .with_forge(
                SkyblockForgeHelper::default().add_forge(
                    ForgeHelper::default()
                        .add_entry(
                            ForgeEntryHelper::default()
                                .kind(&"REFINING")
                                .id(&"REFINED_MITHRIL")
                                .start_time(1_766_300_000_000)
                                .slot(1)
                                .build(),
                            1,
                        )
                        .add_entry(
                            ForgeEntryHelper::default()
                                .kind(&"REFINING")
                                .id(&"REFINED_MITHRIL")
                                .start_time(1_766_200_000_000)
                                .slot(3)
                                .build(),
                            2,
                        ),
                    &"forge_1",
                ),
            )
            .with_skill_tree(
                SkillTreeDataHelper::default()
                    .add_node(
                        SkillNodeHelper::default()
                            .node_name(&"mining")
                            .add_skill("quick_forge", 20),
                    )
                    .add_node(
                        SkillNodeHelper::default()
                            .node_name(&"mining_2")
                            .add_skill("quick_forge", 5),
                    )
                    .add_node(SkillNodeHelper::default().node_name(&"foraging"))
                    .add_selected_skill_tree_slot("mining", 1),
            )
            .build();

        mock.assert();

        actual.extra = HashMap::new(); // clean data i dont use

        assert_eq!(actual, expected);
    }

    #[tokio::test]
    #[should_panic = "NoProfile { uuid: \"00000000000000000000000000000001\", profile_name: \"Lemon\" }"]
    async fn no_profile() {
        let server = MockServer::start_async().await;

        let body: Value = from_str(include_str!("assets/profiles-no-profiles-mock.json")).unwrap();

        let mock = server.mock(|when, then| {
            when.method(GET)
                .path("/v2/skyblock/profiles")
                .query_param("uuid", FAKE_UUID);
            then.status(200).json_body(body);
        });

        let api = HypixelAPI::new_with_url(&"token", &server.base_url());

        let actual = api.skyblock_player(FAKE_UUID, FAKE_PROFILE_NAME).await;

        mock.assert();

        actual.unwrap();
    }

    #[tokio::test]
    #[should_panic = "MissingProfilePlayer { uuid: \"00000000000000000000000000000001\", profile_name: \"Lemon\" }"]
    async fn missing_profile() {
        let server = MockServer::start_async().await;

        let body: Value =
            from_str(include_str!("assets/profiles-missing-profile-mock.json")).unwrap();

        let mock = server.mock(|when, then| {
            when.method(GET)
                .path("/v2/skyblock/profiles")
                .query_param("uuid", FAKE_UUID);
            then.status(200).json_body(body);
        });

        let api = HypixelAPI::new_with_url(&"token", &server.base_url());

        let actual = api.skyblock_player(FAKE_UUID, FAKE_PROFILE_NAME).await;

        mock.assert();

        actual.unwrap();
    }
}

mod call_api {
    use std::time::Duration;

    use httpmock::{Method::GET, MockServer};
    use hypixel_api_wrapper::HypixelAPI;
    use serde_json::{Value, json};

    use crate::call_api_wrapper;

    #[tokio::test]
    async fn good() {
        let server = MockServer::start_async().await;

        let mock = server.mock(|when, then| {
            when.method(GET).path("/v2/skyblock/profiles");
            then.status(200);
        });

        let api = HypixelAPI::new_with_url(&"token", &server.base_url());

        let params: Vec<(&str, &str)> = vec![];

        let actual = api
            .call_get_api("v2/skyblock/profiles", params, Duration::ZERO)
            .await
            .unwrap(); // also test the / guard

        mock.assert();

        assert_eq!(actual.status().as_u16(), 200);
    }

    #[tokio::test]
    #[should_panic = "Api { code: 429, cause: \"rate-limited\" }"]
    async fn limited() {
        let server = MockServer::start_async().await;

        let body: Value = json!(
            {
            "success": false,
            "cause": "rate-limited"
        }
        );

        let mock = server.mock(|when, then| {
            when.method(GET).path("/v2/skyblock/profiles");
            then.status(429).json_body(body);
        });

        let api = HypixelAPI::new_with_url(&"token", &server.base_url());

        let actual = call_api_wrapper(api).await;

        mock.assert_calls(5);

        actual.unwrap();
    }

    #[tokio::test]
    async fn limited_but_fixed_after() {
        let server = MockServer::start_async().await;

        let body: Value = json!(
            {
            "success": false,
            "cause": "rate-limited"
        }
        );

        let limited = server.mock(|when, then| {
            when.method(GET).path("/v2/skyblock/profiles");
            then.status(429).json_body(body).up_to_n_times(3);
        });
        let not_limited = server.mock(|when, then| {
            when.method(GET).path("/v2/skyblock/profiles");
            then.status(200);
        });

        let api = HypixelAPI::new_with_url(&"token", &server.base_url());

        let actual = call_api_wrapper(api).await.unwrap();

        limited.assert_calls(3);
        not_limited.assert();

        assert_eq!(actual.status().as_u16(), 200);
    }

    #[tokio::test]
    #[should_panic = "Api { code: 500, cause: \"internal error\" }"]
    async fn error_500_with_cause() {
        let server = MockServer::start_async().await;

        let body: Value = json!(
            {
            "success": false,
            "cause": "internal error"
        }
        );

        let limited = server.mock(|when, then| {
            when.method(GET).path("/v2/skyblock/profiles");
            then.status(500).json_body(body);
        });

        let api = HypixelAPI::new_with_url(&"token", &server.base_url());

        let actual = call_api_wrapper(api).await;

        limited.assert();

        actual.unwrap();
    }

    #[tokio::test]
    #[should_panic = "Api { code: 500, cause: \"Error 500, no cause provided\" }"]
    async fn error_500_no_cause() {
        let server = MockServer::start_async().await;

        let limited = server.mock(|when, then| {
            when.method(GET).path("/v2/skyblock/profiles");
            then.status(500);
        });

        let api = HypixelAPI::new_with_url(&"token", &server.base_url());

        let actual = call_api_wrapper(api).await;

        limited.assert();

        actual.unwrap();
    }
}
