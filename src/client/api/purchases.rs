use crate::{TidalClient, TidalError, client::models::purchases::PurchaseHistoryResponse};

impl TidalClient {
    /// Retrieves a page of the authenticated user's purchase history.
    ///
    /// TIDAL's purchase response can contain several resource shapes, so this
    /// method returns the complete response as JSON rather than discarding
    /// fields that do not match a single media model.
    pub async fn get_purchases(
        &self,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<PurchaseHistoryResponse, TidalError> {
        self.request(
            reqwest::Method::GET,
            format!("/users/{}/purchases", self.user_id()?),
        )
        .with_country_code()
        .with_pagination(limit.unwrap_or(50), offset.unwrap_or(0))
        .send()
        .await
    }
}
