use crate::{
    TidalClient, TidalError,
    client::models::feed::{ActivityFeedResponse, FeedActivity},
    urls::API_V2_LOCATION,
};
use reqwest::header::{HeaderMap, HeaderValue};

impl TidalClient {
    /// Retrieves the raw activity feed payload.
    pub async fn get_activity_feed_raw(&self) -> Result<ActivityFeedResponse, TidalError> {
        self.request(reqwest::Method::GET, "/feed/activities")
            .with_country_code()
            .with_locale()
            .with_base_url(API_V2_LOCATION)
            .send()
            .await
    }

    /// Retrieves the activity feed as a flat list of activities.
    pub async fn get_activity_feed(&self) -> Result<Vec<FeedActivity>, TidalError> {
        let response = self.get_activity_feed_raw().await?;
        Ok(response.into_activities())
    }

    /// Marks all activity feed entries as seen for the current user.
    ///
    /// Uses the authenticated user's ID and the TIDAL v2 feed endpoint. This
    /// does not fetch or return the updated feed; call [`get_activity_feed`]
    /// afterward if the latest feed contents are needed.
    ///
    /// # Errors
    ///
    /// Returns [`TidalError::NotAuthenticated`] if the client has no user ID,
    /// or a request error if TIDAL rejects the update.
    pub async fn mark_activity_feed_seen(&self) -> Result<(), TidalError> {
        let user_id = self.user_id()?;
        let mut headers = HeaderMap::new();
        headers.insert(
            "x-tidal-client-version",
            HeaderValue::from_static("2026.1.6"),
        );

        self.request(reqwest::Method::PUT, "/feed/activities/seen")
            .with_param("userId", user_id.to_string())
            .with_country_code()
            .with_headers(headers)
            .with_base_url(API_V2_LOCATION)
            .send_raw()
            .await?;

        Ok(())
    }
}
