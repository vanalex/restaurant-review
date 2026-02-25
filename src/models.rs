use serde::{Deserialize, Serialize};

// SerpAPI Search Response Structures
#[derive(Debug, Deserialize)]
pub struct SerpApiSearchResponse {
    pub local_results: Option<Vec<Place>>,
}

#[derive(Debug, Deserialize)]
pub struct Place {
    pub title: String,
    pub reviews: Option<i32>,
    pub rating: Option<f32>,
    pub data_id: Option<String>,
    pub address: Option<String>,
}

// SerpAPI Reviews Response Structures
#[derive(Debug, Deserialize)]
pub struct SerpApiReviewsResponse {
    pub reviews: Option<Vec<Review>>,
}

#[derive(Debug, Deserialize)]
pub struct Review {
    pub user: Option<User>,
    pub rating: Option<f32>,
    pub date: Option<String>,
    pub snippet: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct User {
    pub name: Option<String>,
}

// Analysis Result Structure
#[derive(Debug, Serialize, Deserialize)]
pub struct ReviewAnalysis {
    pub summary: String,
    pub sentiment: String,
    pub key_points: Vec<String>,
    pub overall_rating: String,
}