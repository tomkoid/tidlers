use tracing::debug;

use crate::{
    client::{
        TidalClient,
        models::{
            OrderDirection,
            collection::folder::{
                FolderCollectionEntry, FolderItemsResponse, FolderListResponse, FolderOrder,
            },
        },
    },
    error::TidalError,
    urls::API_V2_LOCATION,
};

impl TidalClient {
    /// Retrieves the items and pagination metadata for a collection folder.
    ///
    /// `folder_id` is the folder UUID, or `"root"` for the top-level
    /// collection. `include_only` filters returned item types (for example,
    /// `"FOLDER"`). `cursor` is an opaque continuation token from a previous
    /// response. Results are returned as raw JSON because the API response may
    /// contain multiple item types.
    #[allow(clippy::too_many_arguments)]
    pub async fn get_playlist_folders(
        &self,
        folder_id: impl Into<String>,
        include_only: Option<impl Into<String>>,
        limit: Option<u32>,
        offset: Option<u32>,
        order: Option<FolderOrder>,
        order_direction: Option<OrderDirection>,
        cursor: Option<impl Into<String>>,
    ) -> Result<FolderItemsResponse, TidalError> {
        let order = match order {
            Some(FolderOrder::Date) | None => "DATE",
        };
        let order_direction = order_direction
            .map(|direction| direction.to_string())
            .unwrap_or_else(|| "DESC".to_string());

        let request = self
            .request(reqwest::Method::GET, "/my-collection/playlists/folders")
            .with_country_code()
            .with_locale()
            .with_param("folderId", folder_id.into())
            .with_param("order", order)
            .with_param("orderDirection", order_direction)
            .with_pagination(limit.unwrap_or(50), offset.unwrap_or(0))
            .with_base_url(API_V2_LOCATION);
        let request = request.with_optional_param("includeOnly", include_only);
        request.with_optional_param("cursor", cursor).send().await
    }

    /// Creates a new collection folder.
    ///
    /// `parent_id` is an optional parent folder UUID; when omitted, the folder
    /// is created at the root. `trns` optionally identifies a playlist or
    /// folder to include in the created folder.
    pub async fn create_folder(
        &self,
        name: impl Into<String>,
        parent_id: Option<String>,
        trns: Option<String>,
    ) -> Result<FolderCollectionEntry, TidalError> {
        self.request(
            reqwest::Method::PUT,
            "/my-collection/playlists/folders/create-folder",
        )
        .with_country_code()
        .with_param("name", name.into())
        .with_param("folderId", parent_id.unwrap_or("root".to_string()))
        .with_optional_param("trns", trns)
        .with_base_url(API_V2_LOCATION)
        .send()
        .await
    }

    /// Removes a collection folder.
    ///
    /// `folder_trn` is the TRN of the folder to be removed. (e.g., "trn:folder:xxxx-xxx-xxx-xxxxx")
    pub async fn remove_folder(&self, folder_trn: impl Into<String>) -> Result<(), TidalError> {
        let res = self
            .request(
                reqwest::Method::PUT,
                "/my-collection/playlists/folders/remove",
            )
            .with_country_code()
            .with_param("trns", folder_trn.into())
            .with_base_url(API_V2_LOCATION)
            .send_raw()
            .await?;

        debug!("remove folder response: {}", res);

        Ok(())
    }

    /// Renames an existing collection folder.
    ///
    /// `folder_trn` is the folder's full TIDAL resource name (TRN), such as
    /// `"trn:folder:12345"`. The name is sent as a query parameter to the v2
    /// collection endpoint.
    pub async fn rename_playlist_folder(
        &self,
        folder_trn: impl Into<String>,
        name: impl Into<String>,
    ) -> Result<(), TidalError> {
        self.request(
            reqwest::Method::PUT,
            "/my-collection/playlists/folders/rename",
        )
        .with_country_code()
        .with_locale()
        .with_param("trn", folder_trn.into())
        .with_param("name", name.into())
        .with_base_url(API_V2_LOCATION)
        .send_raw()
        .await?;
        Ok(())
    }

    /// Moves multiple playlists into a collection folder.
    ///
    /// Each value in `playlist_ids` is a playlist UUID. An empty list is a
    /// no-op; otherwise the UUIDs are sent as a comma-separated TIDAL TRN list.
    pub async fn move_playlists_to_folder(
        &self,
        folder_id: impl Into<String>,
        playlist_ids: &[String],
    ) -> Result<(), TidalError> {
        if playlist_ids.is_empty() {
            return Ok(());
        }
        let trns = playlist_ids
            .iter()
            .map(|id| format!("trn:playlist:{id}"))
            .collect::<Vec<_>>()
            .join(",");
        self.request(
            reqwest::Method::PUT,
            "/my-collection/playlists/folders/move",
        )
        .with_country_code()
        .with_locale()
        .with_param("folderId", folder_id.into())
        .with_param("trns", trns)
        .with_base_url(API_V2_LOCATION)
        .send_raw()
        .await?;
        Ok(())
    }

    /// Retrieves all folders in a flat list.
    pub async fn flattened_folders(
        &self,
        limit: Option<u32>,
        offset: Option<u32>,
        order: Option<FolderOrder>,
        order_direction: Option<OrderDirection>,
    ) -> Result<FolderListResponse, TidalError> {
        let order = match order {
            Some(FolderOrder::Date) => "DATE",
            None => "DATE",
        };

        let order_direction = match order_direction {
            Some(a) => a.to_string(),
            None => "DESC".to_string(),
        };

        self.request(
            reqwest::Method::GET,
            "/my-collection/playlists/folders/flattened",
        )
        .with_country_code()
        .with_param("includeOnly", "FOLDER".to_string())
        .with_param("order", order)
        .with_param("orderDirection", order_direction)
        .with_pagination(limit.unwrap_or(50), offset.unwrap_or(0))
        .with_base_url(API_V2_LOCATION)
        .send()
        .await
    }
}
