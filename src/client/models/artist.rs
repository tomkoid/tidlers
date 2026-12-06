use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::client::models::{
    album::Album,
    openapi::{OpenApiExternalLink, OpenApiLinks, OpenApiRelationships},
};

use super::{album::ArtistAlbum, track::Track};

/// Represents an artist's role category
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtistRole {
    pub category: String,
    pub category_id: i32,
}

// "artistRoles": null,
// "artistTypes": [
//   "ARTIST",
//   "CONTRIBUTOR"
// ],
// "banner": null,
// "handle": null,
// "id": 15078437,
// "mixes": {
//   "ARTIST_MIX": "000914bdf1141cb958e3a0aefc8a92"
// },
// "name": "Natori",
// "picture": null,
// "popularity": 0,
// "relationType": "SIMILAR_ARTIST",
// "selectedAlbumCoverFallback": null,
// "spotlighted": false,
// "type": null,
// "url": "http://www.tidal.com/artist/15078437",
// "userId": null

/// Represents a music artist
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Artist {
    pub id: u64,
    pub name: String,
    pub handle: Option<String>,
    pub picture: Option<String>,

    // TODO implement these fields:
    // mixes
    // banner
    // selectedAlbumCoverFallback
    pub user_id: Option<u64>,
    #[serde(rename = "type")]
    pub artist_type: Option<String>,
    pub artist_roles: Option<Vec<ArtistRole>>,
    // TODO: make a type for artist type
    pub artist_types: Option<Vec<String>>,
    #[serde(default)]
    pub mixes: Option<HashMap<String, String>>,
    #[serde(default)]
    pub popularity: Option<f64>,
    #[serde(default)]
    pub double_popularity: Option<f64>,
    #[serde(default)]
    pub banner: Option<String>,
    #[serde(default)]
    pub selected_album_cover_fallback: Option<String>,
    // TODO: make a type for relation type
    pub relation_type: Option<String>,
    pub spotlighted: Option<bool>,
    pub url: Option<String>,
}

/// Detailed artist information response
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtistResponse {
    pub artist_roles: Vec<ArtistRole>,
    pub artist_types: Vec<String>,
    pub handle: Option<String>,
    pub id: u64,
    pub mixes: Option<HashMap<String, String>>,
    pub name: String,
    pub picture: Option<String>,
    pub popularity: u32,
    pub selected_album_cover_fallback: Option<String>,
    pub spotlighted: bool,
    pub url: String,
    pub user_id: Option<u64>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtistTopTracksResponse {
    pub limit: u32,
    pub offset: u32,
    pub total_number_of_items: u32,
    pub items: Vec<Track>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtistBiographyResponse {
    pub source: String,
    pub last_updated: String,
    pub text: Option<String>,
    pub summary: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtistExternalLink {
    pub url: String,
    pub site_name: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtistLinksResponse {
    pub limit: u32,
    pub offset: u32,
    pub total_number_of_items: u32,
    pub items: Vec<ArtistExternalLink>,
    pub source: String,
}

/// Public OpenAPI v2 artist document, optionally including biography and
/// profile artwork resources.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenApiArtistProfileResponse {
    pub data: OpenApiArtistResource,
    #[serde(default)]
    pub included: Vec<OpenApiArtistIncludedResource>,
    #[serde(default)]
    pub links: Option<OpenApiLinks>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenApiArtistResource {
    pub id: String,
    #[serde(rename = "type")]
    pub resource_type: String,
    #[serde(default)]
    pub attributes: Option<OpenApiArtistAttributes>,
    #[serde(default)]
    pub relationships: Option<OpenApiRelationships>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenApiArtistAttributes {
    #[serde(default)]
    pub contributions_enabled: Option<bool>,
    #[serde(default)]
    pub external_links: Vec<OpenApiExternalLink>,
    #[serde(default)]
    pub handle: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub number_of_followers: Option<u64>,
    #[serde(default)]
    pub owner_type: Option<String>,
    #[serde(default)]
    pub popularity: Option<f64>,
    #[serde(default)]
    pub spotlighted: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenApiArtistIncludedResource {
    pub id: String,
    #[serde(rename = "type")]
    pub resource_type: String,
    pub attributes: Option<OpenApiArtistIncludedAttributes>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum OpenApiArtistIncludedAttributes {
    Artwork(OpenApiArtworkAttributes),
    Biography(OpenApiArtistBiographyAttributes),
    Unknown(serde_json::Value),
}

impl<'de> Deserialize<'de> for OpenApiArtistIncludedResource {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = serde_json::Value::deserialize(deserializer)?;
        let id = value
            .get("id")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| serde::de::Error::missing_field("id"))?
            .to_owned();
        let resource_type = value
            .get("type")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| serde::de::Error::missing_field("type"))?
            .to_owned();
        let attributes =
            value
                .get("attributes")
                .cloned()
                .map(|attributes| match resource_type.as_str() {
                    "artworks" => serde_json::from_value(attributes)
                        .map(OpenApiArtistIncludedAttributes::Artwork)
                        .map_err(serde::de::Error::custom),
                    "artistBiographies" => serde_json::from_value(attributes)
                        .map(OpenApiArtistIncludedAttributes::Biography)
                        .map_err(serde::de::Error::custom),
                    _ => Ok(OpenApiArtistIncludedAttributes::Unknown(attributes)),
                });
        let attributes = attributes.transpose()?;
        Ok(Self {
            id,
            resource_type,
            attributes,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenApiArtistBiographyAttributes {
    #[serde(default)]
    pub last_updated_at: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub text: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenApiArtworkAttributes {
    #[serde(default)]
    pub files: Vec<OpenApiArtworkFile>,
    #[serde(default)]
    pub media_type: Option<String>,
    #[serde(default)]
    pub visual_metadata: Option<OpenApiArtworkVisualMetadata>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenApiArtworkFile {
    pub href: String,
    #[serde(default)]
    pub meta: Option<OpenApiArtworkFileMeta>,
    #[serde(default, rename = "type")]
    pub file_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenApiArtworkFileMeta {
    #[serde(default)]
    pub height: Option<u32>,
    #[serde(default)]
    pub width: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenApiArtworkVisualMetadata {
    #[serde(default)]
    pub blur_hash: Option<String>,
    #[serde(default)]
    pub selected_palette_color: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtistAlbumsResponse {
    pub limit: u32,
    pub offset: u32,
    pub total_number_of_items: u32,
    pub items: Vec<ArtistAlbum>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ArtistAlbumsFilter {
    Albums,
    EpsAndSingles,
    Compilations,
}

impl std::fmt::Display for ArtistAlbumsFilter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ArtistAlbumsFilter::Albums => write!(f, "ALBUMS"),
            ArtistAlbumsFilter::EpsAndSingles => write!(f, "EPSANDSINGLES"),
            ArtistAlbumsFilter::Compilations => write!(f, "COMPILATIONS"),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtistVideo {
    pub id: u64,
    pub title: String,
    pub volume_number: u32,
    pub track_number: u32,
    pub release_date: String,
    pub image_path: Option<String>,
    pub image_id: Option<String>,
    pub vibrant_color: Option<String>,
    pub duration: u32,
    pub quality: String,
    pub stream_ready: bool,
    pub ad_supported_stream_ready: bool,
    pub dj_ready: bool,
    pub stem_ready: bool,
    pub stream_start_date: String,
    pub allow_streaming: bool,
    pub explicit: bool,
    pub popularity: u32,
    #[serde(rename = "type")]
    pub video_type: String,
    pub ads_url: Option<String>,
    pub ads_pre_paywall_only: bool,
    pub artist: Artist,
    pub artists: Vec<Artist>,
    pub album: Option<Album>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtistVideosResponse {
    pub limit: u32,
    pub offset: u32,
    pub total_number_of_items: u32,
    pub items: Vec<ArtistVideo>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SimilarArtistsResponse {
    pub limit: u32,
    pub offset: u32,
    pub total_number_of_items: u32,
    pub items: Vec<Artist>,
}

#[cfg(test)]
mod tests {
    use super::{OpenApiArtistIncludedAttributes, OpenApiArtistProfileResponse};

    #[test]
    fn parses_artist_profile_and_editor_artwork_included_resources() {
        let response: OpenApiArtistProfileResponse = serde_json::from_value(serde_json::json!({
            "data": {
                "id": "42",
                "type": "artists",
                "attributes": {
                    "contributionsEnabled": false,
                    "externalLinks": [{
                        "href": "https://example.test/artist",
                        "meta": {"type": "OFFICIAL_HOMEPAGE"}
                    }],
                    "name": "Artist",
                    "numberOfFollowers": 123,
                    "ownerType": "ARTIST",
                    "popularity": 0.4,
                    "spotlighted": false
                },
                "relationships": {
                    "biography": {"data": null, "links": {"self": "/artist/42/bio"}},
                    "profileArt": {
                        "data": [{"id": "art-1", "type": "artworks"}],
                        "links": {"self": "/artist/42/art"}
                    },
                    "bannerArt": {"data": [], "links": {"self": "/artist/42/banner"}}
                }
            },
            "included": [
                {
                    "id": "art-1",
                    "type": "artworks",
                    "attributes": {
                        "files": [{
                            "href": "https://example.test/image.jpg",
                            "meta": {"height": 750, "width": 750},
                            "type": "image/jpeg"
                        }],
                        "mediaType": "IMAGE",
                        "visualMetadata": {
                            "blurHash": "hash",
                            "selectedPaletteColor": "#000000",
                            "status": "OK"
                        }
                    }
                },
                {
                    "id": "bio-1",
                    "type": "artistBiographies",
                    "attributes": {"text": "Biography"}
                }
            ],
            "links": {"self": "/artists/42"}
        }))
        .unwrap();
        let attributes = response.data.attributes.unwrap();
        assert_eq!(attributes.number_of_followers, Some(123));
        assert_eq!(
            attributes.external_links[0].meta.link_type,
            "OFFICIAL_HOMEPAGE"
        );
        assert_eq!(response.included.len(), 2);
        let OpenApiArtistIncludedAttributes::Artwork(artwork) =
            response.included[0].attributes.as_ref().unwrap()
        else {
            panic!("expected included artwork");
        };
        assert_eq!(artwork.files[0].meta.as_ref().unwrap().width, Some(750));
        let OpenApiArtistIncludedAttributes::Biography(biography) =
            response.included[1].attributes.as_ref().unwrap()
        else {
            panic!("expected included biography");
        };
        assert_eq!(biography.text.as_deref(), Some("Biography"));
    }
}
