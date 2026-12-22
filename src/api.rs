use std::{borrow::Borrow, time::Duration};

use reqwest::{Client, Response, Url};
use tokio::time::sleep;

use crate::{
    ErrorResponse,
    error::Error,
    skyblock::{SkyblockPlayer, SkyblockProfilesData},
};

/// Base API
#[derive(Debug)]
pub struct HypixelAPI {
    token: String,
    url: String,
}

const DEFAULT_DURATION: Duration = Duration::from_mins(1);

impl Default for HypixelAPI {
    fn default() -> Self {
        Self {
            token: String::default(),
            url: "https://api.hypixel.net".to_string(),
        }
    }
}

impl HypixelAPI {
    /// New instance of [`HypixelAPI`] \
    /// DOES NOT CHECK IF THE TOKEN IS CORRECT, YOU WILL KNOW WHEN DOING YOUR FIRST API CALL
    #[must_use]
    pub fn new(token: &impl ToString) -> Self {
        Self {
            token: token.to_string(),
            ..Default::default()
        }
    }

    pub fn new_with_url(token: &impl ToString, url: &impl ToString) -> Self {
        Self {
            token: token.to_string(),
            url: url.to_string(),
        }
    }

    /// Call get `path` on `BASE_URL` (default: <https://api.hypixel.net>) with `params` as parameters. \
    /// It will try to do the call 6 times in total (1 first try, 5 retries) if the api returns 429, it will retry every minute. \
    /// If any other code is returned, will return an `Err`
    ///
    /// # Errors
    ///
    /// Will return `Err` if api call takes more than 5 tries with error 429 or if response return any status other than 200 \
    /// Will also return `Err` if the `url` (`path` + `params`) is not parsed correctly.
    pub async fn call_get_api<I, K, V>(
        &self,
        path: impl ToString,
        params: I,
        time_between_calls: Duration,
    ) -> Result<Response, Error>
    where
        I: IntoIterator,
        I::Item: Borrow<(K, V)>,
        K: AsRef<str>,
        V: AsRef<str>,
    {
        let mut path = path.to_string();

        if !path.starts_with('/') {
            path.insert(0, '/');
        }

        let url = Url::parse_with_params(&format!("{}{path}", self.url), params)?;
        let mut tries = 1;
        let client = Client::new();
        let mut response = client
            .get(url.clone())
            .header("API-Key", self.token.clone())
            .send()
            .await?;
        let mut status = response.status().as_u16();

        while status != 200 && tries != 5 {
            sleep(time_between_calls).await;
            let Ok(data) = response.json::<ErrorResponse>().await else {
                return Err(Error::Api {
                    code: status,
                    cause: format!("Error {status}, no cause provided"),
                });
            };
            if status != 429 {
                return Err(Error::Api {
                    code: status,
                    cause: data.cause,
                });
            }

            response = client
                .get(url.clone())
                .header("API-Key", self.token.clone())
                .send()
                .await?;

            status = response.status().as_u16();
            tries += 1;
        }

        if tries == 5 && status == 429 {
            let data: ErrorResponse = response.json().await?;

            Err(Error::Api {
                code: status,
                cause: data.cause,
            })
        } else {
            Ok(response)
        }
    }

    /// Gets an instance of [`SkyblockPlayer`]
    ///
    /// # Errors
    ///
    /// Will return `Err` if api call takes more than 5 tries with error 429 or if response return any status other than 200 \
    /// Will also return `Err` if the `url` (`path` + `params`) is not parsed correctly.
    pub async fn skyblock_player(
        &self,
        uuid: impl ToString,
        profile_name: impl ToString,
    ) -> Result<SkyblockPlayer, Error> {
        let uuid = uuid.to_string();
        let profile_name = profile_name.to_string();

        let params = [("uuid", uuid.clone())];

        let response = self
            .call_get_api("/v2/skyblock/profiles", params, DEFAULT_DURATION)
            .await?;

        let data: SkyblockProfilesData = response.json().await?;

        let mut correct_profile = None;
        for profile in data.profiles {
            if profile.cute_name == profile_name {
                correct_profile = Some(profile);
                break;
            }
        }

        let Some(correct_profile) = correct_profile else {
            return Err(Error::NoProfile { uuid, profile_name });
        };

        let player = correct_profile.members.get(&uuid.replace('-', "")).cloned();

        player.map_or_else(
            || Err(Error::MissingProfilePlayer { uuid, profile_name }),
            Ok,
        )
    }
}

#[cfg(test)]
mod new {
    use crate::HypixelAPI;

    #[test]
    fn good() {
        let api = HypixelAPI::new(&"token");

        assert_eq!(api.token, "token");
    }
}
