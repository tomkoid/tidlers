use reqwest::{
    Method,
    header::{CONTENT_TYPE, HeaderMap, HeaderValue},
};

use crate::{
    TidalClient, TidalError,
    client::models::shares::{PlaylistMembersResponse, PlaylistShareResponse},
    ids::PlaylistId,
    urls::OPEN_API_V2_LOCATION,
};

impl TidalClient {
    /// Creates a collaborator invitation for a playlist.
    ///
    /// The returned JSON:API document contains TIDAL's share code and expiry
    /// metadata. The playlist ID is its UUID.
    pub async fn create_playlist_invite(
        &self,
        playlist_id: impl Into<PlaylistId>,
    ) -> Result<PlaylistShareResponse, TidalError> {
        let playlist_id = playlist_id.into();
        let mut headers = HeaderMap::new();
        headers.insert(
            CONTENT_TYPE,
            HeaderValue::from_static("application/vnd.api+json"),
        );

        self.request(Method::POST, "/shares")
            .with_country_code()
            .with_body(serde_json::json!({
                "data": {
                    "type": "shares",
                    "attributes": {"role": "COLLABORATOR"},
                    "relationships": {
                        "sharedResources": {
                            "data": [{"type": "playlists", "id": playlist_id.to_string()}]
                        }
                    }
                }
            }))
            .with_headers(headers)
            .with_base_url(OPEN_API_V2_LOCATION)
            .send()
            .await
    }

    /// Deletes an invitation or share by its share ID.
    ///
    /// Removing a share invalidates its invitation link; it does not revoke
    /// access already granted to collaborators.
    pub async fn delete_share(&self, share_id: impl Into<String>) -> Result<(), TidalError> {
        self.request(Method::DELETE, format!("/shares/{}", share_id.into()))
            .with_country_code()
            .with_base_url(OPEN_API_V2_LOCATION)
            .send_raw()
            .await?;
        Ok(())
    }

    /// Retrieves the owner and collaborators of a playlist.
    ///
    /// Returns the OpenAPI relationship document so callers can inspect
    /// resource attributes that TIDAL may add over time.
    pub async fn get_playlist_members(
        &self,
        playlist_id: impl Into<PlaylistId>,
    ) -> Result<PlaylistMembersResponse, TidalError> {
        let playlist_id = playlist_id.into();
        self.request(
            Method::GET,
            format!("/playlists/{playlist_id}/relationships/collaborators"),
        )
        .with_country_code()
        .with_param("include", "collaborators")
        .with_base_url(OPEN_API_V2_LOCATION)
        .send()
        .await
    }
}
