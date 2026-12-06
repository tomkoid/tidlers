use crate::client::models::{responses::ApiLinks, track::Track};
use serde::{Deserialize, Deserializer, Serialize};

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct TrackMixResponse {
    pub id: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct Mixes {
    pub track_mix: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ArrivalMixResource {
    pub id: String,
    #[serde(rename = "type")]
    pub data_type: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MixItemsResponse {
    pub limit: u32,
    pub offset: u32,
    pub total_number_of_items: u32,
    #[serde(deserialize_with = "deserialize_mix_items")]
    pub items: Vec<Track>,
}

pub type ArrivalMixResourceLinks = ApiLinks;

#[derive(Debug, Deserialize)]
struct MixItemEnvelope {
    item: Track,
}

fn deserialize_mix_items<'de, D>(deserializer: D) -> Result<Vec<Track>, D::Error>
where
    D: Deserializer<'de>,
{
    let envelopes = Vec::<MixItemEnvelope>::deserialize(deserializer)?;
    Ok(envelopes.into_iter().map(|entry| entry.item).collect())
}

/// A favorite mix or radio entry in TIDAL's v2 collection endpoint.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Mix {
    pub id: String,
    pub title: String,
    pub sub_title: Option<String>,
    pub mix_type: Option<String>,
    pub image: Option<String>,
}

impl<'de> Deserialize<'de> for Mix {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = serde_json::Value::deserialize(deserializer)?;
        let mix = value
            .get("mix")
            .or_else(|| value.get("data"))
            .unwrap_or(&value);
        let id = mix
            .get("id")
            .and_then(json_id)
            .ok_or_else(|| serde::de::Error::missing_field("id"))?;
        let title = mix
            .get("title")
            .and_then(serde_json::Value::as_str)
            .or_else(|| {
                mix.pointer("/titleTextInfo/text")
                    .and_then(serde_json::Value::as_str)
            })
            .unwrap_or_default()
            .to_owned();
        let sub_title = mix
            .get("subTitle")
            .and_then(serde_json::Value::as_str)
            .or_else(|| {
                mix.pointer("/subtitleTextInfo/text")
                    .and_then(serde_json::Value::as_str)
            })
            .map(str::to_owned);
        let mix_type = mix
            .get("mixType")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned);
        let image = mix
            .pointer("/images/SMALL/url")
            .and_then(serde_json::Value::as_str)
            .or_else(|| {
                mix.pointer("/mixImages/0/url")
                    .and_then(serde_json::Value::as_str)
            })
            .or_else(|| mix.get("image").and_then(serde_json::Value::as_str))
            .map(str::to_owned);

        Ok(Self {
            id,
            title,
            sub_title,
            mix_type,
            image,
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

/// One page of the user's favorite mixes and radio entries.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FavoriteMixesResponse {
    pub items: Vec<Mix>,
    pub cursor: Option<String>,
    pub total_number_of_items: Option<u32>,
}

impl<'de> Deserialize<'de> for FavoriteMixesResponse {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = serde_json::Value::deserialize(deserializer)?;
        let page = value
            .get("data")
            .filter(|data| data.is_object())
            .unwrap_or(&value);
        let entries = page
            .get("items")
            .or_else(|| page.get("data"))
            .and_then(serde_json::Value::as_array)
            .or_else(|| value.get("data").and_then(serde_json::Value::as_array));
        let items = entries
            .into_iter()
            .flatten()
            .cloned()
            .map(serde_json::from_value)
            .collect::<Result<Vec<Mix>, _>>()
            .map_err(serde::de::Error::custom)?;
        let cursor = page
            .get("cursor")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned);
        let total_number_of_items = page
            .get("totalNumberOfItems")
            .and_then(serde_json::Value::as_u64)
            .map(|total| total.min(u32::MAX as u64) as u32);
        Ok(Self {
            items,
            cursor,
            total_number_of_items,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{FavoriteMixesResponse, MixItemsResponse};

    #[test]
    fn deserializes_mix_items_from_item_envelopes() {
        let payload = r#"{
            "limit": 1,
            "offset": 0,
            "totalNumberOfItems": 1,
            "items": [
                {
                    "item": {
                        "id": 304775901,
                        "title": "Thinking Spot",
                        "duration": 190,
                        "replayGain": -2.93,
                        "peak": 0.968414,
                        "allowStreaming": true,
                        "streamReady": true,
                        "payToStream": false,
                        "adSupportedStreamReady": true,
                        "djReady": true,
                        "stemReady": false,
                        "streamStartDate": "2023-07-13T00:00:00.000+0000",
                        "premiumStreamingOnly": false,
                        "trackNumber": 8,
                        "volumeNumber": 1,
                        "version": null,
                        "popularity": 23,
                        "copyright": "2022 Lofi Records",
                        "bpm": 73.0,
                        "key": "Bb",
                        "keyScale": "MAJOR",
                        "url": "http://www.tidal.com/track/304775901",
                        "isrc": "GBKQU2223264",
                        "editable": false,
                        "explicit": false,
                        "audioQuality": "LOSSLESS",
                        "audioModes": ["STEREO"],
                        "mediaMetadata": {"tags": ["LOSSLESS"]},
                        "upload": false,
                        "accessType": "PUBLIC",
                        "spotlighted": false,
                        "artist": {
                            "id": 9130815,
                            "name": "xander.",
                            "type": "MAIN"
                        },
                        "artists": [
                            {
                                "id": 9130815,
                                "name": "xander.",
                                "type": "MAIN"
                            }
                        ],
                        "album": {
                            "id": 304775893,
                            "title": "Forest Of Dreams",
                            "cover": "059a3281-4f34-464e-9f34-dbbccdc2b43b"
                        },
                        "mixes": {"TRACK_MIX": "0018b0352e33252ee96a692e1971f4"}
                    },
                    "type": "track"
                }
            ]
        }"#;

        let parsed: MixItemsResponse = serde_json::from_str(payload).expect("valid mix payload");
        assert_eq!(parsed.items.len(), 1);
        assert_eq!(parsed.items[0].id, 304775901);
    }

    #[test]
    fn parses_empty_favorite_mix_page_from_live_shape() {
        let response: FavoriteMixesResponse =
            serde_json::from_str(r#"{"cursor":null,"items":[]}"#).unwrap();
        assert!(response.items.is_empty());
        assert_eq!(response.cursor, None);
    }

    #[test]
    fn parses_wrapped_favorite_mix_variants() {
        let response: FavoriteMixesResponse = serde_json::from_value(serde_json::json!({
            "data": [{
                "mix": {
                    "id": "mix-1",
                    "titleTextInfo": {"text": "Daily"},
                    "subtitleTextInfo": {"text": "For you"},
                    "mixType": "DAILY_MIX",
                    "mixImages": [{"url": "https://example.test/mix.jpg"}]
                }
            }],
            "totalNumberOfItems": 1
        }))
        .unwrap();
        assert_eq!(response.items[0].id, "mix-1");
        assert_eq!(response.items[0].title, "Daily");
        assert_eq!(response.items[0].sub_title.as_deref(), Some("For you"));
        assert_eq!(
            response.items[0].image.as_deref(),
            Some("https://example.test/mix.jpg")
        );
        assert_eq!(response.total_number_of_items, Some(1));
    }
}
