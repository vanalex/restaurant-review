use crate::models::Place;
use async_trait::async_trait;

#[async_trait]
pub trait RestaurantSearch {
    async fn search_restaurants(
        &self,
        query: &str,
    ) -> anyhow::Result<Vec<Place>>;
}


