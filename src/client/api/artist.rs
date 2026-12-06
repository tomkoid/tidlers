use crate::{
    client::{
        TidalClient,
        models::{
            artist::{
                ArtistAlbumsFilter, ArtistAlbumsResponse, ArtistBiographyResponse,
                ArtistLinksResponse, ArtistResponse, ArtistTopTracksResponse, ArtistVideosResponse,
                OpenApiArtistProfileResponse, SimilarArtistsResponse,
            },
            mixes::TrackMixResponse,
        },
    },
    error::TidalError,
    ids::ArtistId,
};
use reqwest::{
    Method,
    header::{CONTENT_TYPE, HeaderMap, HeaderValue},
};
use serde_json::Value;

impl TidalClient {
    /// Retrieves an artist profile.
    pub async fn get_artist(
        &self,
        artist_id: impl Into<ArtistId>,
    ) -> Result<ArtistResponse, TidalError> {
        let artist_id = artist_id.into();
        self.request(reqwest::Method::GET, format!("/artists/{}", artist_id))
            .with_country_code()
            .send()
            .await
    }

    /// Retrieves an artist biography.
    pub async fn get_artist_bio(
        &self,
        artist_id: impl Into<ArtistId>,
    ) -> Result<ArtistBiographyResponse, TidalError> {
        let artist_id = artist_id.into();
        self.request(reqwest::Method::GET, format!("/artists/{}/bio", artist_id))
            .with_country_code()
            .send()
            .await
    }

    /// Retrieves external links for an artist.
    pub async fn get_artist_links(
        &self,
        artist_id: impl Into<ArtistId>,
    ) -> Result<ArtistLinksResponse, TidalError> {
        let artist_id = artist_id.into();
        self.request(
            reqwest::Method::GET,
            format!("/artists/{}/links", artist_id),
        )
        .with_country_code()
        .send()
        .await
    }

    /// Retrieves an artist's top tracks.
    pub async fn get_artist_tracks(
        &self,
        artist_id: impl Into<ArtistId>,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<ArtistTopTracksResponse, TidalError> {
        let artist_id = artist_id.into();
        let limit = limit.unwrap_or(50);
        let offset = offset.unwrap_or(0);

        if limit > 100 {
            return Err(TidalError::InvalidArgument(
                "limit cannot be greater than 100".to_string(),
            ));
        }

        self.request(
            reqwest::Method::GET,
            format!("/artists/{}/toptracks", artist_id),
        )
        .with_country_code()
        .with_pagination(limit, offset)
        .send()
        .await
    }

    /// Retrieves an artist's radio station tracks.
    pub async fn get_artist_radio(
        &self,
        artist_id: impl Into<ArtistId>,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<ArtistTopTracksResponse, TidalError> {
        let artist_id = artist_id.into();
        let limit = limit.unwrap_or(50);
        let offset = offset.unwrap_or(0);

        if limit > 100 {
            return Err(TidalError::InvalidArgument(
                "limit cannot be greater than 100".to_string(),
            ));
        }

        self.request(
            reqwest::Method::GET,
            format!("/artists/{}/radio", artist_id),
        )
        .with_country_code()
        .with_pagination(limit, offset)
        .send()
        .await
    }

    /// Retrieves albums for an artist.
    pub async fn get_artist_albums(
        &self,
        artist_id: impl Into<ArtistId>,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<ArtistAlbumsResponse, TidalError> {
        let artist_id = artist_id.into();
        let limit = limit.unwrap_or(50);
        let offset = offset.unwrap_or(0);

        if limit > 100 {
            return Err(TidalError::InvalidArgument(
                "limit cannot be greater than 100".to_string(),
            ));
        }

        self.request(
            reqwest::Method::GET,
            format!("/artists/{}/albums", artist_id),
        )
        .with_country_code()
        .with_pagination(limit, offset)
        .send()
        .await
    }

    /// Retrieves a filtered page of an artist's discography.
    ///
    /// `filter` is one of TIDAL's discography categories: `"ALBUMS"`,
    /// `"EPSANDSINGLES"`, or `"COMPILATIONS"`.
    pub async fn get_artist_albums_filtered(
        &self,
        artist_id: impl Into<ArtistId>,
        filter: ArtistAlbumsFilter,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<ArtistAlbumsResponse, TidalError> {
        let artist_id = artist_id.into();
        let limit = limit.unwrap_or(50);
        let offset = offset.unwrap_or(0);

        if limit > 100 {
            return Err(TidalError::InvalidArgument(
                "limit cannot be greater than 100".to_string(),
            ));
        }

        self.request(
            reqwest::Method::GET,
            format!("/artists/{}/albums", artist_id),
        )
        .with_country_code()
        .with_param("filter", filter.to_string())
        .with_pagination(limit, offset)
        .send()
        .await
    }

    /// Retrieves videos for an artist.
    pub async fn get_artist_videos(
        &self,
        artist_id: impl Into<ArtistId>,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<ArtistVideosResponse, TidalError> {
        let artist_id = artist_id.into();
        let limit = limit.unwrap_or(50);
        let offset = offset.unwrap_or(0);

        if limit > 100 {
            return Err(TidalError::InvalidArgument(
                "limit cannot be greater than 100".to_string(),
            ));
        }

        self.request(
            reqwest::Method::GET,
            format!("/artists/{}/videos", artist_id),
        )
        .with_country_code()
        .with_pagination(limit, offset)
        .send()
        .await
    }

    /// Gets a list of similar artists to the given artist
    pub async fn get_similar_artists(
        &self,
        artist_id: impl Into<ArtistId>,
        limit: Option<u32>,
    ) -> Result<SimilarArtistsResponse, TidalError> {
        let artist_id = artist_id.into();
        self.request(
            reqwest::Method::GET,
            format!("/artists/{}/similar", artist_id),
        )
        .with_param("limit", limit.unwrap_or(50).to_string())
        .with_country_code()
        .send()
        .await
    }

    /// Retrieves the mix associated with an artist.
    pub async fn get_artist_mix(
        &self,
        artist_id: impl Into<ArtistId>,
    ) -> Result<TrackMixResponse, TidalError> {
        let artist_id = artist_id.into();
        self.request(reqwest::Method::GET, format!("/artists/{}/mix", artist_id))
            .with_country_code()
            .send()
            .await
    }

    /// Retrieves the public OpenAPI artist document, including biography,
    /// external links, and follower metadata when available.
    pub async fn get_artist_profile(
        &self,
        artist_id: impl Into<ArtistId>,
    ) -> Result<OpenApiArtistProfileResponse, TidalError> {
        let artist_id = artist_id.into();
        self.request(reqwest::Method::GET, format!("/artists/{artist_id}"))
            .with_country_code()
            .with_param("include", "biography")
            .with_base_url(crate::urls::OPEN_API_V2_LOCATION)
            .send()
            .await
    }

    /// Retrieves editable artist profile fields and artwork relationships.
    pub async fn get_editable_artist_profile(
        &self,
        artist_id: impl Into<ArtistId>,
    ) -> Result<OpenApiArtistProfileResponse, TidalError> {
        let artist_id = artist_id.into();
        self.request(Method::GET, format!("/artists/{artist_id}"))
            .with_country_code()
            .with_param("include", "biography,profileArt,bannerArt,logoArt")
            .with_base_url(crate::urls::OPEN_API_V2_LOCATION)
            .send()
            .await
    }

    /// Updates the artist's display name and/or handle.
    ///
    /// Fields set to `None` are left unchanged. TIDAL's JSON:API endpoint
    /// requires the artist's resource ID and the public OpenAPI host.
    pub async fn update_artist_profile(
        &self,
        artist_id: impl Into<ArtistId>,
        name: Option<String>,
        handle: Option<String>,
    ) -> Result<(), TidalError> {
        let artist_id = artist_id.into();
        let mut attributes = serde_json::Map::new();
        if let Some(name) = name {
            attributes.insert("name".to_string(), Value::String(name));
        }
        if let Some(handle) = handle {
            attributes.insert("handle".to_string(), Value::String(handle));
        }
        if attributes.is_empty() {
            return Ok(());
        }

        let mut headers = HeaderMap::new();
        headers.insert(
            CONTENT_TYPE,
            HeaderValue::from_static("application/vnd.api+json"),
        );
        self.request(Method::PATCH, format!("/artists/{artist_id}"))
            .with_country_code()
            .with_body(serde_json::json!({
                "data": {
                    "id": artist_id.to_string(),
                    "type": "artists",
                    "attributes": attributes
                }
            }))
            .with_headers(headers)
            .with_base_url(crate::urls::OPEN_API_V2_LOCATION)
            .send_raw()
            .await?;
        Ok(())
    }

    /// Replaces the artist biography text.
    pub async fn update_artist_biography(
        &self,
        biography_id: impl Into<String>,
        text: impl Into<String>,
    ) -> Result<(), TidalError> {
        let biography_id = biography_id.into();
        let mut headers = HeaderMap::new();
        headers.insert(
            CONTENT_TYPE,
            HeaderValue::from_static("application/vnd.api+json"),
        );
        self.request(Method::PATCH, format!("/artistBiographies/{biography_id}"))
            .with_country_code()
            .with_body(serde_json::json!({
                "data": {
                    "id": biography_id,
                    "type": "artistBiographies",
                    "attributes": {"text": text.into()}
                }
            }))
            .with_headers(headers)
            .with_base_url(crate::urls::OPEN_API_V2_LOCATION)
            .send_raw()
            .await?;
        Ok(())
    }

    /// Clears an artist's profile, banner, or logo artwork relationship.
    ///
    /// `relationship` must be one of `"profileArt"`, `"bannerArt"`, or
    /// `"logoArt"`.
    pub async fn clear_artist_art(
        &self,
        artist_id: impl Into<ArtistId>,
        relationship: &str,
    ) -> Result<(), TidalError> {
        if !matches!(relationship, "profileArt" | "bannerArt" | "logoArt") {
            return Err(TidalError::InvalidArgument(
                "relationship must be profileArt, bannerArt, or logoArt".to_string(),
            ));
        }
        let artist_id = artist_id.into();
        let mut headers = HeaderMap::new();
        headers.insert(
            CONTENT_TYPE,
            HeaderValue::from_static("application/vnd.api+json"),
        );
        self.request(
            Method::PATCH,
            format!("/artists/{artist_id}/relationships/{relationship}"),
        )
        .with_country_code()
        .with_body(serde_json::json!({"data": []}))
        .with_headers(headers)
        .with_base_url(crate::urls::OPEN_API_V2_LOCATION)
        .send_raw()
        .await?;
        Ok(())
    }
}
