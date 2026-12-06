use serde::{Deserialize, Deserializer, Serialize};
use std::collections::HashMap;

pub enum FolderOrder {
    Date,
}

/// Order direction for sorting folders (backwards compatibility, reusing OrderDirection)
pub type FolderOrderDirection = crate::client::models::OrderDirection;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderListResponse {
    pub items: Vec<FolderCollectionEntry>,
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderCollectionEntry {
    pub added_at: String,
    pub data: FolderDetails,
    pub item_type: String,
    pub last_modified_at: String,
    pub name: String,
    pub parent: Option<String>,
    pub trn: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderDetails {
    pub created_at: String,
    pub id: String,
    pub item_type: String,
    pub last_modified_at: String,
    pub name: String,
    pub total_number_of_items: i64,
    pub trn: String,
}

/// Mixed folder contents returned by the v2 collection endpoint.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderItemsResponse {
    pub items: Vec<FolderItem>,
    pub cursor: Option<String>,
    pub last_modified_at: Option<String>,
    pub total_number_of_items: Option<u64>,
}

impl<'de> Deserialize<'de> for FolderItemsResponse {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Wire {
            #[serde(default)]
            items: Vec<FolderItem>,
            #[serde(default)]
            cursor: Option<String>,
            #[serde(default)]
            last_modified_at: Option<String>,
            #[serde(default)]
            total_number_of_items: Option<u64>,
        }

        let wire = Wire::deserialize(deserializer)?;
        Ok(Self {
            items: wire.items,
            cursor: wire.cursor,
            last_modified_at: wire.last_modified_at,
            total_number_of_items: wire.total_number_of_items,
        })
    }
}

/// One playlist or subfolder in a collection folder.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderItem {
    pub added_at: Option<String>,
    pub data: FolderItemData,
    pub item_type: String,
    pub last_modified_at: Option<String>,
    pub name: Option<String>,
    pub parent: Option<String>,
    pub trn: Option<String>,
}

impl<'de> Deserialize<'de> for FolderItem {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Wire {
            #[serde(default)]
            added_at: Option<String>,
            data: serde_json::Value,
            #[serde(default)]
            item_type: Option<String>,
            #[serde(default)]
            last_modified_at: Option<String>,
            #[serde(default)]
            name: Option<String>,
            #[serde(default)]
            parent: Option<String>,
            #[serde(default)]
            trn: Option<String>,
        }

        let wire = Wire::deserialize(deserializer)?;
        let item_type = wire
            .item_type
            .or_else(|| {
                wire.data
                    .get("itemType")
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_owned)
            })
            .unwrap_or_else(|| "UNKNOWN".to_owned());
        let data = match item_type.as_str() {
            "FOLDER" => FolderItemData::Folder(
                serde_json::from_value(wire.data).map_err(serde::de::Error::custom)?,
            ),
            "PLAYLIST" => FolderItemData::Playlist(Box::new(
                serde_json::from_value(wire.data).map_err(serde::de::Error::custom)?,
            )),
            _ => FolderItemData::Unknown(wire.data),
        };
        Ok(Self {
            added_at: wire.added_at,
            data,
            item_type,
            last_modified_at: wire.last_modified_at,
            name: wire.name,
            parent: wire.parent,
            trn: wire.trn,
        })
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum FolderItemData {
    Folder(FolderDetails),
    Playlist(Box<FolderPlaylist>),
    Unknown(serde_json::Value),
}

impl<'de> Deserialize<'de> for FolderItemData {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = serde_json::Value::deserialize(deserializer)?;
        match value
            .get("itemType")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("UNKNOWN")
        {
            "FOLDER" => serde_json::from_value(value)
                .map(Self::Folder)
                .map_err(serde::de::Error::custom),
            "PLAYLIST" => serde_json::from_value(value)
                .map(Box::new)
                .map(Self::Playlist)
                .map_err(serde::de::Error::custom),
            _ => Ok(Self::Unknown(value)),
        }
    }
}

/// Playlist metadata as embedded in a collection-folder listing.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderPlaylist {
    pub uuid: String,
    #[serde(rename = "type")]
    pub playlist_type: Option<String>,
    #[serde(default)]
    pub item_type: Option<String>,
    #[serde(default)]
    pub creator: Option<super::CollectionCreator>,
    #[serde(default)]
    pub curators: Vec<crate::client::models::playlist::Curator>,
    #[serde(default)]
    pub content_behavior: Option<String>,
    #[serde(default)]
    pub sharing_level: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub image: Option<String>,
    #[serde(default)]
    pub square_image: Option<String>,
    #[serde(default)]
    pub custom_image_url: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub created: Option<String>,
    #[serde(default)]
    pub last_updated: Option<String>,
    #[serde(default)]
    pub last_item_added_at: Option<String>,
    #[serde(default)]
    pub duration: Option<u64>,
    #[serde(default)]
    pub number_of_tracks: Option<u64>,
    #[serde(default)]
    pub number_of_videos: Option<u64>,
    #[serde(default)]
    pub promoted_artists: Vec<crate::client::models::playlist::Curator>,
    #[serde(default)]
    pub trn: Option<String>,
    #[serde(flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

#[cfg(test)]
mod tests {
    use super::{FolderItemData, FolderItemsResponse};

    #[test]
    fn parses_folder_and_playlist_entries_from_the_live_shape() {
        let response: FolderItemsResponse = serde_json::from_value(serde_json::json!({
            "cursor": null,
            "lastModifiedAt": "2026-01-02T03:04:05Z",
            "totalNumberOfItems": 2,
            "items": [
                {
                    "addedAt": "2026-01-02T03:04:05Z",
                    "itemType": "FOLDER",
                    "lastModifiedAt": "2026-01-02T03:04:05Z",
                    "name": "Folder",
                    "parent": null,
                    "trn": "trn:folder:f-1",
                    "data": {
                        "createdAt": "2026-01-02T03:04:05Z",
                        "id": "f-1",
                        "itemType": "FOLDER",
                        "lastModifiedAt": "2026-01-02T03:04:05Z",
                        "name": "Folder",
                        "totalNumberOfItems": 1,
                        "trn": "trn:folder:f-1"
                    }
                },
                {
                    "addedAt": "2026-01-02T03:04:05Z",
                    "itemType": "PLAYLIST",
                    "lastModifiedAt": "2026-01-02T03:04:05Z",
                    "name": "Playlist",
                    "parent": null,
                    "trn": "trn:playlist:p-1",
                    "data": {
                        "uuid": "p-1",
                        "itemType": "PLAYLIST",
                        "type": "USER",
                        "title": "Playlist",
                        "creator": {"id": 7, "name": "Owner", "picture": null, "type": "USER"},
                        "curators": [],
                        "contentBehavior": "UNRESTRICTED",
                        "sharingLevel": "PRIVATE",
                        "status": "READY",
                        "source": "USER",
                        "description": "",
                        "duration": 120,
                        "numberOfTracks": 1,
                        "numberOfVideos": 0,
                        "image": "image-id",
                        "squareImage": "image-id",
                        "url": "https://tidal.com/playlist/p-1",
                        "created": "2026-01-02T03:04:05Z",
                        "lastUpdated": "2026-01-02T03:04:05Z",
                        "promotedArtists": [],
                        "trn": "trn:playlist:p-1"
                    }
                }
            ]
        }))
        .unwrap();
        assert_eq!(response.items.len(), 2);
        assert!(matches!(response.items[0].data, FolderItemData::Folder(_)));
        let FolderItemData::Playlist(playlist) = &response.items[1].data else {
            panic!("expected playlist");
        };
        assert_eq!(playlist.uuid, "p-1");
        assert_eq!(playlist.title, "Playlist");
        assert_eq!(response.total_number_of_items, Some(2));
    }
}
