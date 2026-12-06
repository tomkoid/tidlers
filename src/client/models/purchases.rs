use serde::{Deserialize, Deserializer, Serialize};

/// A page of the user's purchase history.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseHistoryResponse {
    pub items: Vec<PurchaseItem>,
    pub total_number_of_items: Option<u32>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

impl<'de> Deserialize<'de> for PurchaseHistoryResponse {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = serde_json::Value::deserialize(deserializer)?;
        let items = value
            .get("items")
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
            .cloned()
            .map(serde_json::from_value)
            .collect::<Result<Vec<_>, _>>()
            .map_err(serde::de::Error::custom)?;
        Ok(Self {
            items,
            total_number_of_items: json_u32(value.get("totalNumberOfItems")),
            limit: json_u32(value.get("limit")),
            offset: json_u32(value.get("offset")),
        })
    }
}

/// A purchase-history entry normalized across the media types TIDAL returns.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseItem {
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub item_type: String,
    pub artwork: Option<String>,
    pub artists: Vec<String>,
    pub duration: Option<u64>,
    pub explicit: Option<bool>,
    pub audio_quality: Option<String>,
    pub album_title: Option<String>,
    pub release_type: Option<String>,
    pub created: Option<String>,
}

impl<'de> Deserialize<'de> for PurchaseItem {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = serde_json::Value::deserialize(deserializer)?;
        let item = value.get("item").unwrap_or(&value);
        let id = item
            .get("id")
            .and_then(json_id)
            .or_else(|| {
                item.get("uuid")
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_owned)
            })
            .filter(|id| !id.is_empty())
            .ok_or_else(|| serde::de::Error::missing_field("id or uuid"))?;
        let title = item
            .get("title")
            .or_else(|| item.get("name"))
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let mut item_type = item
            .get("type")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("UNKNOWN")
            .to_ascii_uppercase();
        let release_type = match item_type.as_str() {
            "EP" | "SINGLE" => {
                let release = item_type.clone();
                item_type = "ALBUM".to_owned();
                Some(release)
            }
            _ => None,
        };
        let artwork = ["cover", "squareImage", "image", "picture"]
            .iter()
            .find_map(|key| item.get(*key).and_then(serde_json::Value::as_str))
            .map(str::to_owned);
        let mut artists: Vec<String> = item
            .get("artists")
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|artist| artist.get("name").and_then(serde_json::Value::as_str))
            .map(str::to_owned)
            .collect();
        if artists.is_empty()
            && let Some(name) = item
                .pointer("/artist/name")
                .and_then(serde_json::Value::as_str)
        {
            artists.push(name.to_owned());
        }

        Ok(Self {
            id,
            title,
            subtitle: item
                .get("subtitle")
                .or_else(|| item.get("subTitle"))
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned),
            item_type,
            artwork,
            artists,
            duration: item.get("duration").and_then(serde_json::Value::as_u64),
            explicit: item.get("explicit").and_then(serde_json::Value::as_bool),
            audio_quality: item
                .get("audioQuality")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned),
            album_title: item
                .pointer("/album/title")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned),
            release_type,
            created: value
                .get("created")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned),
        })
    }
}

fn json_id(value: &serde_json::Value) -> Option<String> {
    match value {
        serde_json::Value::String(value) => Some(value.clone()),
        serde_json::Value::Number(value) => Some(value.to_string()),
        _ => None,
    }
}

fn json_u32(value: Option<&serde_json::Value>) -> Option<u32> {
    value
        .and_then(serde_json::Value::as_u64)
        .and_then(|value| u32::try_from(value).ok())
}

#[cfg(test)]
mod tests {
    use super::PurchaseHistoryResponse;

    #[test]
    fn parses_wrapped_media_entries() {
        let page: PurchaseHistoryResponse = serde_json::from_value(serde_json::json!({
            "items": [{
                "created": "2026-01-02T03:04:05Z",
                "item": {
                    "id": 7,
                    "title": "Bought Album",
                    "type": "ALBUM",
                    "cover": "cover-7",
                    "artist": {"name": "Example Artist"}
                }
            }],
            "totalNumberOfItems": 1,
            "limit": 50,
            "offset": 0
        }))
        .unwrap();
        assert_eq!(page.items[0].id, "7");
        assert_eq!(page.items[0].item_type, "ALBUM");
        assert_eq!(page.items[0].artwork.as_deref(), Some("cover-7"));
        assert_eq!(page.items[0].artists, ["Example Artist"]);
        assert_eq!(
            page.items[0].created.as_deref(),
            Some("2026-01-02T03:04:05Z")
        );
    }

    #[test]
    fn parses_playlist_uuid_entries_and_release_types() {
        let page: PurchaseHistoryResponse = serde_json::from_value(serde_json::json!({
            "items": [
                {"uuid": "playlist-1", "title": "Purchased playlist", "type": "PLAYLIST"},
                {"id": 9, "title": "Single", "type": "SINGLE"}
            ]
        }))
        .unwrap();
        assert_eq!(page.items[0].id, "playlist-1");
        assert_eq!(page.items[0].item_type, "PLAYLIST");
        assert_eq!(page.items[1].item_type, "ALBUM");
        assert_eq!(page.items[1].release_type.as_deref(), Some("SINGLE"));
    }
}
