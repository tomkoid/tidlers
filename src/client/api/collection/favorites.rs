use crate::{
    TidalClient, TidalError,
    client::models::{
        ResourceType, favorites::FavoriteArtistsResponse, mix::FavoriteMixesResponse,
    },
    urls::API_V1_LOCATION,
};

impl TidalClient {
    /// Retrieves a page of the user's favorite mixes and radio entries.
    ///
    /// The v2 endpoint currently returns several possible resource envelopes,
    /// so the original JSON response is preserved.
    pub async fn get_favorite_mixes(
        &self,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<FavoriteMixesResponse, TidalError> {
        self.request(reqwest::Method::GET, "/favorites/mixes")
            .with_country_code()
            .with_pagination(limit.unwrap_or(50), offset.unwrap_or(0))
            .with_base_url(crate::urls::API_V2_LOCATION)
            .send()
            .await
    }

    /// Retrieves a page of the current user's favorite artists.
    ///
    /// Returns the API response unchanged because each favorite wraps its
    /// artist resource with additional favorite metadata.
    pub async fn get_favorite_artists(
        &self,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<FavoriteArtistsResponse, TidalError> {
        self.request(
            reqwest::Method::GET,
            format!("/users/{}/favorites/artists", self.user_id()?),
        )
        .with_country_code()
        .with_param("order", "DATE")
        .with_param("orderDirection", "DESC")
        .with_pagination(limit.unwrap_or(50), offset.unwrap_or(0))
        .with_base_url(API_V1_LOCATION)
        .send()
        .await
    }

    /// Retrieves a page of playlist IDs from the current user's favorites.
    ///
    /// The API returns playlist UUIDs (with IDs accepted as a fallback) rather
    /// than full playlist details.
    pub async fn get_favorite_playlist_ids(
        &self,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<Vec<String>, TidalError> {
        let user_id = self.user_id()?;
        let response: serde_json::Value = self
            .request(
                reqwest::Method::GET,
                format!("/users/{user_id}/favorites/playlists"),
            )
            .with_country_code()
            .with_pagination(limit.unwrap_or(100), offset.unwrap_or(0))
            .with_base_url(API_V1_LOCATION)
            .send()
            .await?;

        Ok(response
            .get("items")
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|entry| {
                let item = entry.get("item")?;
                item.get("uuid")
                    .and_then(serde_json::Value::as_str)
                    .or_else(|| item.get("id").and_then(serde_json::Value::as_str))
                    .map(str::to_owned)
            })
            .collect())
    }

    /// Retrieves a page of video IDs from the current user's favorites.
    ///
    /// Results are ordered by favorite date, newest first. This method returns
    /// IDs only; use a video endpoint to retrieve full video details.
    pub async fn get_favorite_video_ids(
        &self,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<Vec<u64>, TidalError> {
        let user_id = self.user_id()?;
        let response: serde_json::Value = self
            .request(
                reqwest::Method::GET,
                format!("/users/{user_id}/favorites/videos"),
            )
            .with_country_code()
            .with_param("order", "DATE")
            .with_param("orderDirection", "DESC")
            .with_pagination(limit.unwrap_or(100), offset.unwrap_or(0))
            .with_base_url(API_V1_LOCATION)
            .send()
            .await?;

        Ok(response
            .get("items")
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|entry| {
                entry
                    .get("item")
                    .and_then(|item| item.get("id"))
                    .and_then(serde_json::Value::as_u64)
            })
            .collect())
    }

    fn get_resource_id_param(&self, resource: &ResourceType) -> &'static str {
        match resource {
            ResourceType::Tracks => "trackIds",
            ResourceType::Videos => "videoIds",
            ResourceType::Albums => "albumIds",
            ResourceType::Artists => "artistIds",
            ResourceType::Playlists => "uuid",
        }
    }

    /// Adds a track, video, album, artist, or playlist to the current user's favorites.
    ///
    /// `resource_id` is the TIDAL ID for the selected resource type. Playlist
    /// IDs are UUIDs; numeric resources can also be supplied as strings.
    ///
    /// # Errors
    ///
    /// Returns [`TidalError::NotAuthenticated`] when the session has no user ID,
    /// or a request error when TIDAL rejects or cannot process the request.
    pub async fn add_to_favorites(
        &self,
        resource: ResourceType,
        resource_id: impl Into<String>,
    ) -> Result<(), TidalError> {
        let user_id = self
            .session
            .auth
            .user_id
            .ok_or_else(|| TidalError::NotAuthenticated)?;

        let resource_id_param = self.get_resource_id_param(&resource);

        let url = format!("/users/{user_id}/favorites/{resource}");
        self.request(reqwest::Method::POST, url)
            .with_country_code()
            .with_form_param(resource_id_param, resource_id)
            .with_base_url(API_V1_LOCATION)
            .send_raw()
            .await?;

        Ok(())
    }

    /// Removes a track, video, album, artist, or playlist from the current user's favorites.
    ///
    /// `resource_id` is the TIDAL ID for the selected resource type. Playlist
    /// IDs are UUIDs; numeric resources can also be supplied as strings.
    ///
    /// # Errors
    ///
    /// Returns [`TidalError::NotAuthenticated`] when the session has no user ID,
    /// or a request error when TIDAL rejects or cannot process the request.
    pub async fn remove_from_favorites(
        &self,
        resource: ResourceType,
        resource_id: impl Into<String>,
    ) -> Result<(), TidalError> {
        let user_id = self
            .session
            .auth
            .user_id
            .ok_or_else(|| TidalError::NotAuthenticated)?;

        let resource_id_param = self.get_resource_id_param(&resource);
        let res_id = resource_id.into();

        let url = format!("/users/{user_id}/favorites/{resource}/{res_id}");
        self.request(reqwest::Method::DELETE, url)
            .with_country_code()
            .with_param(resource_id_param, res_id)
            .with_base_url(API_V1_LOCATION)
            .send_raw()
            .await?;

        Ok(())
    }
}
