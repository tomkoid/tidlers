use crate::{
    client::{
        TidalClient,
        models::{mix::Mix, page::PageResponse},
    },
    error::TidalError,
};

impl TidalClient {
    /// Retrieves a page by its slug
    pub async fn get_page(&self, slug: impl Into<String>) -> Result<PageResponse, TidalError> {
        self.request(reqwest::Method::GET, format!("/pages/{}", slug.into()))
            .with_country_code()
            .with_locale()
            .with_web_stuff()
            .send()
            .await
    }

    /// Retrieves the explore page
    pub async fn get_explore_page(&self) -> Result<PageResponse, TidalError> {
        self.get_page("explore").await
    }

    /// Retrieves TIDAL's personalized discovery page.
    pub async fn get_for_you_page(&self) -> Result<PageResponse, TidalError> {
        self.get_page("for_you").await
    }

    /// Retrieves the authenticated user's mixes and radio page.
    pub async fn get_my_mixes_page(&self) -> Result<PageResponse, TidalError> {
        self.get_page("my_collection_my_mixes").await
    }

    /// Retrieves the rows/modules page for an artist.
    pub async fn get_artist_page(
        &self,
        artist_id: impl Into<crate::ids::ArtistId>,
    ) -> Result<PageResponse, TidalError> {
        self.request(reqwest::Method::GET, "/pages/artist")
            .with_param("artistId", artist_id.into().to_string())
            .with_country_code()
            .with_locale()
            .with_web_stuff()
            .send()
            .await
    }

    /// Retrieves a mix's complete page payload, including its header and
    /// mixed track/video rows.
    pub async fn get_mix_page(
        &self,
        mix_id: impl Into<crate::ids::MixId>,
    ) -> Result<PageResponse, TidalError> {
        self.request(reqwest::Method::GET, "/pages/mix")
            .with_param("mixId", mix_id.into().to_string())
            .with_country_code()
            .with_locale()
            .with_web_stuff()
            .send()
            .await
    }

    /// Retrieves the page-level metadata for a mix (title, type, and artwork).
    pub async fn get_mix_info(
        &self,
        mix_id: impl Into<crate::ids::MixId>,
    ) -> Result<Mix, TidalError> {
        let mix_id = mix_id.into().to_string();
        let page = self.get_mix_page(mix_id.clone()).await?;
        mix_info_from_page(page, mix_id)
    }

    /// Removes the leading `/`, `v1/`, and `pages/` from a page slug, if present
    pub fn normalize_page_slug(&self, slug: impl Into<String>) -> String {
        slug.into()
            .trim_start_matches('/')
            .trim_start_matches("v1/")
            .trim_start_matches("pages/")
            .to_string()
    }
}

fn mix_info_from_page(page: PageResponse, mix_id: String) -> Result<Mix, TidalError> {
    let header = page
        .rows
        .iter()
        .flat_map(|row| row.modules.iter())
        .find_map(|module| module.mix.as_ref())
        .ok_or_else(|| {
            TidalError::InvalidResponse(
                "mix page response did not contain a mix header".to_string(),
            )
        })?;
    let image = header
        .images
        .as_ref()
        .and_then(|images| {
            images
                .get("MEDIUM")
                .or_else(|| images.get("LARGE"))
                .or_else(|| images.get("SMALL"))
        })
        .map(|image| image.url.clone());
    Ok(Mix {
        id: header.id.clone().unwrap_or(mix_id),
        title: header
            .title
            .clone()
            .or_else(|| {
                page.rows
                    .iter()
                    .flat_map(|row| row.modules.iter())
                    .find_map(|module| module.title.clone())
            })
            .unwrap_or_default(),
        sub_title: header.sub_title.clone(),
        mix_type: header.mix_type.clone(),
        image,
    })
}

#[cfg(test)]
mod tests {
    use super::mix_info_from_page;
    use crate::{TidalError, client::models::page::PageResponse};

    #[test]
    fn extracts_typed_mix_info_from_the_page_header() {
        let page: PageResponse = serde_json::from_value(serde_json::json!({
            "id": "mix-page",
            "title": "Mix",
            "rows": [{
                "modules": [{
                    "type": "MIX_HEADER",
                    "title": "Daily Mix",
                    "mix": {
                        "id": "mix-123",
                        "title": "Mix title",
                        "subTitle": "For you",
                        "mixType": "DAILY",
                        "images": {"MEDIUM": {"url": "https://example.test/mix.jpg"}}
                    }
                }]
            }]
        }))
        .unwrap();

        let mix = mix_info_from_page(page, "requested-mix".to_string()).unwrap();
        assert_eq!(mix.id, "mix-123");
        assert_eq!(mix.title, "Mix title");
        assert_eq!(mix.sub_title.as_deref(), Some("For you"));
        assert_eq!(mix.mix_type.as_deref(), Some("DAILY"));
        assert_eq!(mix.image.as_deref(), Some("https://example.test/mix.jpg"));
    }

    #[test]
    fn reports_missing_mix_header() {
        let page: PageResponse = serde_json::from_value(serde_json::json!({
            "id": "mix-page",
            "title": "Mix",
            "rows": []
        }))
        .unwrap();

        assert!(matches!(
            mix_info_from_page(page, "requested-mix".to_string()),
            Err(TidalError::InvalidResponse(_))
        ));
    }
}
