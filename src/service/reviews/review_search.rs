use crate::models::Review;
use async_trait::async_trait;

#[async_trait]
pub trait ReviewSearch {
    async fn fetch_reviews(
        &self,
        data_id: &str,
    ) -> anyhow::Result<Vec<Review>>;
}
