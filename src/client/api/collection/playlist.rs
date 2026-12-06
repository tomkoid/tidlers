use crate::{
    client::{
        TidalClient,
        models::{
            OrderDirection,
            collection::{SharingLevel, playlist::CollectionPlaylistEntry},
            playlist::{
                PlaylistItemsOrder, PlaylistItemsResponse, PlaylistItemsWithEtag,
                PlaylistMetadataResponse, PlaylistResponse, PublicUserPlaylistsResponse,
                UserPlaylistsResponse,
            },
        },
    },
    error::TidalError,
    ids::PlaylistId,
    urls::API_V2_LOCATION,
};
use reqwest::header::{HeaderMap, HeaderValue, IF_NONE_MATCH};

impl TidalClient {
    /// Creates a new playlist in the user's collection
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use tidlers::TidalClient;
    /// # use tidlers::auth::TidalAuth;
    /// # use tidlers::client::models::collection::SharingLevel;
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// # let auth = TidalAuth::with_oauth();
    /// # let client = TidalClient::new(&auth);
    /// let playlist = client.create_playlist(
    ///     "My Playlist",
    ///     "A cool playlist",
    ///     Some(SharingLevel::Private),
    ///     None
    /// ).await?;
    /// println!("Created playlist: {}", playlist.data.title);
    /// # Ok(())
    /// # }
    /// ```
    pub async fn create_playlist(
        &self,
        title: impl Into<String>,
        description: impl Into<String>,
        sharing_level: Option<SharingLevel>,
        parent_id: Option<String>,
    ) -> Result<CollectionPlaylistEntry, TidalError> {
        self.request(
            reqwest::Method::PUT,
            "/my-collection/playlists/folders/create-playlist",
        )
        .with_country_code()
        .with_param("name", title.into())
        .with_param("description", description.into())
        .with_param("folderId", parent_id.unwrap_or("root".to_string()))
        .with_param(
            "isPublic",
            (sharing_level.unwrap_or(SharingLevel::Private) == SharingLevel::Public).to_string(),
        )
        .with_base_url(API_V2_LOCATION)
        .send()
        .await
    }

    /// Updates a playlist's name, description, and access type.
    ///
    /// The request uses the OpenAPI v2 playlist resource endpoint.
    /// `playlist_id` is the playlist's UUID.
    /// `access_type` is typically `"PUBLIC"` or
    /// `"PRIVATE"`. The method returns after a successful update and does not
    /// fetch the updated playlist representation.
    ///
    /// # Errors
    ///
    /// Returns an authentication, request, or API response error if the update
    /// cannot be completed.
    pub async fn update_playlist(
        &self,
        playlist_id: impl Into<PlaylistId>,
        title: impl Into<String>,
        description: impl Into<String>,
        access_type: impl Into<String>,
    ) -> Result<(), TidalError> {
        let playlist_id = playlist_id.into();
        let mut headers = HeaderMap::new();
        headers.insert(
            reqwest::header::CONTENT_TYPE,
            HeaderValue::from_static("application/vnd.api+json"),
        );

        self.request(
            reqwest::Method::PATCH,
            format!("/playlists/{}", playlist_id),
        )
        .with_country_code()
        .with_body(serde_json::json!({
            "data": {
                "id": playlist_id.to_string(),
                "type": "playlists",
                "attributes": {
                    "name": title.into(),
                    "description": description.into(),
                    "accessType": access_type.into()
                }
            }
        }))
        .with_headers(headers)
        .with_base_url(crate::urls::OPEN_API_V2_LOCATION)
        .send_raw()
        .await?;

        Ok(())
    }

    /// Sets a playlist's public visibility.
    ///
    /// `playlist_id` is the playlist's UUID.
    pub async fn set_playlist_public(
        &self,
        playlist_id: impl Into<PlaylistId>,
        is_public: bool,
    ) -> Result<(), TidalError> {
        let action = if is_public {
            "set-public"
        } else {
            "set-private"
        };
        self.request(
            reqwest::Method::PUT,
            format!("/playlists/{}/{action}", playlist_id.into()),
        )
        .with_country_code()
        .with_locale()
        .with_base_url(API_V2_LOCATION)
        .send_raw()
        .await?;
        Ok(())
    }

    /// Deletes a playlist from the user's collection.
    ///
    /// `playlist_id` is the playlist's UUID.
    pub async fn delete_playlist(
        &self,
        playlist_id: impl Into<PlaylistId>,
    ) -> Result<(), TidalError> {
        self.request(
            reqwest::Method::PUT,
            "/my-collection/playlists/folders/remove",
        )
        .with_country_code()
        .with_param("trns", format!("trn:playlist:{}", playlist_id.into()))
        .with_base_url(API_V2_LOCATION)
        .send_raw()
        .await?;

        Ok(())
    }

    /// Lists all playlists for the authenticated user
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use tidlers::{TidalClient, auth::TidalAuth};
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// # let auth = TidalAuth::with_oauth();
    /// # let client = TidalClient::new(&auth);
    /// let playlists = client.list_playlists().await?;
    /// for playlist in playlists.items {
    ///     println!("{}: {} tracks", playlist.title, playlist.number_of_tracks);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn list_playlists(&self) -> Result<UserPlaylistsResponse, TidalError> {
        self.list_playlists_page(50, 0).await
    }

    /// Lists a page of playlists for the authenticated user.
    pub async fn list_playlists_page(
        &self,
        limit: u32,
        offset: u32,
    ) -> Result<UserPlaylistsResponse, TidalError> {
        let url = format!("/users/{}/playlists", self.user_id()?);

        self.request(reqwest::Method::GET, url)
            .with_country_code()
            .with_pagination(limit, offset)
            .send()
            .await
    }

    /// Lists public playlists for a specific user
    pub async fn list_public_playlists(
        &self,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<PublicUserPlaylistsResponse, TidalError> {
        self.get_user_public_playlists(self.user_id()?.to_string(), limit, offset)
            .await
    }

    /// Lists public playlists for a user ID.
    pub async fn get_user_public_playlists(
        &self,
        user_id: impl Into<String>,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<PublicUserPlaylistsResponse, TidalError> {
        let url = format!("/user-playlists/{}/public", user_id.into());
        self.request(reqwest::Method::GET, url)
            .with_country_code()
            .with_pagination(limit.unwrap_or(50), offset.unwrap_or(0))
            .with_base_url(API_V2_LOCATION)
            .send()
            .await
    }

    /// Retrieves a playlist by ID.
    pub async fn get_playlist(
        &self,
        playlist_id: impl Into<PlaylistId>,
    ) -> Result<PlaylistResponse, TidalError> {
        let playlist_id = playlist_id.into();
        self.request(reqwest::Method::GET, format!("/playlists/{}/", playlist_id))
            .with_country_code()
            .send()
            .await
    }

    /// Retrieves playlist metadata
    pub async fn get_playlist_metadata(
        &self,
        playlist_id: impl Into<PlaylistId>,
    ) -> Result<PlaylistMetadataResponse, TidalError> {
        self.request(
            reqwest::Method::GET,
            "/my-collection/playlists/folders/metadata",
        )
        .with_country_code()
        .with_param("trns", format!("trn:playlist:{}", playlist_id.into()))
        .with_base_url(API_V2_LOCATION)
        .send()
        .await
    }

    /// Retrieves the items in a playlist.
    pub async fn get_playlist_items(
        &self,
        playlist_id: impl Into<PlaylistId>,
        limit: Option<u32>,
        offset: Option<u32>,
        order: Option<PlaylistItemsOrder>,
        order_direction: Option<OrderDirection>,
    ) -> Result<PlaylistItemsResponse, TidalError> {
        let response = self
            .get_playlist_items_with_etag(playlist_id, limit, offset, order, order_direction)
            .await?;
        Ok(response.items)
    }

    /// Retrieves playlist items together with the response ETag.
    pub async fn get_playlist_items_with_etag(
        &self,
        playlist_id: impl Into<PlaylistId>,
        limit: Option<u32>,
        offset: Option<u32>,
        order: Option<PlaylistItemsOrder>,
        order_direction: Option<OrderDirection>,
    ) -> Result<PlaylistItemsWithEtag, TidalError> {
        let playlist_id = playlist_id.into();
        let limit = limit.unwrap_or(20);
        let offset = offset.unwrap_or(0);

        if limit > 100 {
            return Err(TidalError::InvalidArgument(
                "limit cannot be greater than 100".to_string(),
            ));
        }

        let (items, etag) = self
            .request(
                reqwest::Method::GET,
                format!("/playlists/{}/items", playlist_id),
            )
            .with_country_code()
            .with_param(
                "order",
                order.unwrap_or(PlaylistItemsOrder::Index).to_string(),
            )
            .with_param(
                "orderDirection",
                order_direction
                    .unwrap_or(OrderDirection::Ascending)
                    .to_string(),
            )
            .with_pagination(limit, offset)
            .send_with_etag()
            .await?;

        let etag = etag.ok_or_else(|| {
            TidalError::InvalidResponse(
                "missing ETag header in get_playlist_items response".to_string(),
            )
        })?;

        Ok(PlaylistItemsWithEtag { items, etag })
    }

    /// Adds items to a playlist using the current ETag.
    pub async fn add_items_to_playlist(
        &self,
        playlist_id: impl Into<PlaylistId>,
        item_ids: Vec<String>,
        index: Option<u64>,
    ) -> Result<(), TidalError> {
        let playlist_id = playlist_id.into();
        let playlist_items = self
            .get_playlist_items_with_etag(playlist_id.clone(), Some(1), Some(0), None, None)
            .await?;
        self.add_items_to_playlist_with_etag(playlist_id, item_ids, index, &playlist_items.etag)
            .await?;

        Ok(())
    }

    /// Removes items queried by index from playlist
    /// NOTE: Index numbers are counted from 0!
    pub async fn remove_items_from_playlist(
        &self,
        playlist_id: impl Into<PlaylistId>,
        indices: Vec<u64>,
        order: Option<PlaylistItemsOrder>,
        order_direction: Option<OrderDirection>,
    ) -> Result<(), TidalError> {
        let playlist_id = playlist_id.into();
        let playlist_items = self
            .get_playlist_items_with_etag(playlist_id.clone(), Some(1), Some(0), None, None)
            .await?;
        self.remove_items_from_playlist_with_etag(
            playlist_id,
            indices,
            order,
            order_direction,
            &playlist_items.etag,
        )
        .await?;

        Ok(())
    }

    /// Adds items to a playlist using a provided ETag.
    pub async fn add_items_to_playlist_with_etag(
        &self,
        playlist_id: impl Into<PlaylistId>,
        item_ids: Vec<String>,
        index: Option<u64>,
        etag: &str,
    ) -> Result<(), TidalError> {
        let playlist_id = playlist_id.into();
        let mut headers = HeaderMap::new();
        let etag_value = HeaderValue::from_str(etag).map_err(|error| {
            TidalError::InvalidArgument(format!("invalid etag header value: {error}"))
        })?;
        headers.insert(IF_NONE_MATCH, etag_value);

        self.request(
            reqwest::Method::POST,
            format!("/playlists/{}/items", playlist_id),
        )
        .with_country_code()
        .with_locale()
        .with_form_param("itemIds", item_ids.join(","))
        .with_form_param("toIndex", index.unwrap_or(0).to_string())
        .with_form_param("onArtifactNotFound", "SKIP".to_string())
        .with_headers(headers)
        .send_raw()
        .await?;

        Ok(())
    }

    /// Removes item queried by index from playlist with an ETag
    /// NOTE: Index numbers are counted from 0!
    pub async fn remove_items_from_playlist_with_etag(
        &self,
        playlist_id: impl Into<PlaylistId>,
        indices: Vec<u64>,
        order: Option<PlaylistItemsOrder>,
        order_direction: Option<OrderDirection>,
        etag: &str,
    ) -> Result<(), TidalError> {
        let playlist_id = playlist_id.into();
        let mut headers = HeaderMap::new();
        let etag_value = HeaderValue::from_str(etag).map_err(|error| {
            TidalError::InvalidArgument(format!("invalid etag header value: {error}"))
        })?;
        headers.insert(IF_NONE_MATCH, etag_value);

        self.request(
            reqwest::Method::DELETE,
            format!(
                "/playlists/{}/items/{}",
                playlist_id,
                indices
                    .iter()
                    .map(|n| n.to_string())
                    .collect::<Vec<String>>()
                    .join(",")
            ),
        )
        .with_country_code()
        .with_locale()
        .with_param(
            "order",
            order.unwrap_or(PlaylistItemsOrder::Index).to_string(),
        )
        .with_param(
            "orderDirection",
            order_direction
                .unwrap_or(OrderDirection::Ascending)
                .to_string(),
        )
        .with_headers(headers)
        .send_raw()
        .await?;

        Ok(())
    }

    /// Retrieves recommended items for a playlist.
    pub async fn get_playlist_recommendations_items(
        &self,
        playlist_id: impl Into<PlaylistId>,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<PlaylistItemsResponse, TidalError> {
        let playlist_id = playlist_id.into();
        let limit = limit.unwrap_or(20);
        let offset = offset.unwrap_or(0);

        if limit > 100 {
            return Err(TidalError::InvalidArgument(
                "limit cannot be greater than 100".to_string(),
            ));
        }

        self.request(
            reqwest::Method::GET,
            format!("/playlists/{}/recommendations/items", playlist_id),
        )
        .with_country_code()
        .with_pagination(limit, offset)
        .send()
        .await
    }

    /// Moves playlist rows to a new zero-based index.
    ///
    /// `indices` are the current zero-based row positions to move. The method
    /// fetches the playlist's current ETag and sends it with the move request,
    /// as required by TIDAL's playlist mutation endpoint. `playlist_id` is the
    /// playlist's UUID.
    pub async fn move_playlist_items(
        &self,
        playlist_id: impl Into<PlaylistId>,
        indices: Vec<u64>,
        to_index: u64,
    ) -> Result<(), TidalError> {
        let playlist_id = playlist_id.into();
        if indices.is_empty() {
            return Ok(());
        }

        let playlist_items = self
            .get_playlist_items_with_etag(playlist_id.clone(), Some(1), Some(0), None, None)
            .await?;
        let mut headers = HeaderMap::new();
        let etag = HeaderValue::from_str(&playlist_items.etag).map_err(|error| {
            TidalError::InvalidArgument(format!("invalid etag header value: {error}"))
        })?;
        headers.insert(IF_NONE_MATCH, etag);

        self.request(
            reqwest::Method::POST,
            format!(
                "/playlists/{}/items/{}",
                playlist_id,
                indices
                    .iter()
                    .map(u64::to_string)
                    .collect::<Vec<_>>()
                    .join(",")
            ),
        )
        .with_country_code()
        .with_locale()
        .with_form_param("toIndex", to_index.to_string())
        .with_headers(headers)
        .send_raw()
        .await?;

        Ok(())
    }

    /// Restores removed playlist rows at their original zero-based indices.
    ///
    /// `rows` contains `(index, track_id)` pairs captured before removal.
    /// Consecutive rows are reinserted together, in ascending index order;
    /// repeated track IDs are preserved. `playlist_id` is the playlist's UUID.
    pub async fn restore_playlist_items(
        &self,
        playlist_id: impl Into<PlaylistId>,
        rows: &[(u64, u64)],
    ) -> Result<(), TidalError> {
        if rows.is_empty() {
            return Ok(());
        }

        let mut rows = rows.to_vec();
        rows.sort_by_key(|(index, _)| *index);
        let mut runs: Vec<(u64, Vec<String>)> = Vec::new();
        for (index, track_id) in rows {
            match runs.last_mut() {
                Some((start, ids)) if *start + ids.len() as u64 == index => {
                    ids.push(track_id.to_string());
                }
                _ => runs.push((index, vec![track_id.to_string()])),
            }
        }

        let playlist_id = playlist_id.into();
        for (index, track_ids) in runs {
            self.add_items_to_playlist(playlist_id.clone(), track_ids, Some(index))
                .await?;
        }
        Ok(())
    }
}
