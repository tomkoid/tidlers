use serde::{Deserialize, Serialize};

use crate::client::models::artist::Artist;

/// One page of the user's favorite artists.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FavoriteArtistsResponse {
    #[serde(default)]
    pub items: Vec<FavoriteArtistEntry>,
    pub limit: u32,
    pub offset: u32,
    pub total_number_of_items: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FavoriteArtistEntry {
    #[serde(default)]
    pub created: Option<String>,
    pub item: Artist,
}

#[cfg(test)]
mod tests {
    use super::FavoriteArtistsResponse;

    #[test]
    fn parses_favorites_with_wrapped_artist_resources() {
        let response: FavoriteArtistsResponse = serde_json::from_value(serde_json::json!({
            "items": [{
                "created": "2026-01-02T03:04:05Z",
                "item": {
                    "id": 12,
                    "name": "Artist",
                    "artistRoles": [{"category": "Artist", "categoryId": -1}],
                    "artistTypes": ["ARTIST"],
                    "mixes": {"ARTIST_MIX": "mix-12"},
                    "popularity": 0.4,
                    "spotlighted": false,
                    "url": "https://tidal.com/artist/12"
                }
            }],
            "limit": 50,
            "offset": 0,
            "totalNumberOfItems": 1
        }))
        .unwrap();
        assert_eq!(response.items[0].item.id, 12);
        assert_eq!(
            response.items[0].item.mixes.as_ref().unwrap()["ARTIST_MIX"],
            "mix-12"
        );
        assert_eq!(response.items[0].item.popularity, Some(0.4));
        assert_eq!(response.total_number_of_items, 1);
    }
}
