use restaurant_review::service::search::{RestaurantSearch, SerpApiSearch};
use restaurant_review::service::http_client::MockHttpClient;
use std::sync::Arc;

#[tokio::test]
async fn test_search_restaurants_success() {
    // Mock response from SerpAPI
    let mock_response = r#"{
        "local_results": [
            {
                "title": "Test Restaurant",
                "rating": 4.5,
                "reviews": 100,
                "address": "123 Test St",
                "data_id": "test_id_123"
            }
        ]
    }"#;

    let mock_client = MockHttpClient::new()
        .with_response("https://serpapi.com/search", 200, mock_response.to_string());

    let searcher = SerpApiSearch::new("test_api_key".to_string(), Arc::new(mock_client));

    let result = searcher.search_restaurants("pizza").await;

    assert!(result.is_ok());
    let places = result.unwrap();
    assert_eq!(places.len(), 1);
    assert_eq!(places[0].title, "Test Restaurant");
    assert_eq!(places[0].rating, Some(4.5));
    assert_eq!(places[0].reviews, Some(100));
}

#[tokio::test]
async fn test_search_restaurants_empty_results() {
    let mock_response = r#"{
        "local_results": []
    }"#;

    let mock_client = MockHttpClient::new()
        .with_response("https://serpapi.com/search", 200, mock_response.to_string());

    let searcher = SerpApiSearch::new("test_api_key".to_string(), Arc::new(mock_client));

    let result = searcher.search_restaurants("nonexistent").await;

    assert!(result.is_ok());
    let places = result.unwrap();
    assert_eq!(places.len(), 0);
}

#[tokio::test]
async fn test_search_restaurants_api_error() {
    let mock_error = r#"{"error": "Invalid API key"}"#;

    let mock_client = MockHttpClient::new()
        .with_response("https://serpapi.com/search", 401, mock_error.to_string());

    let searcher = SerpApiSearch::new("invalid_key".to_string(), Arc::new(mock_client));

    let result = searcher.search_restaurants("pizza").await;

    assert!(result.is_err());
    let error = result.unwrap_err();
    assert!(error.to_string().contains("401"));
}

#[tokio::test]
async fn test_search_restaurants_multiple_results() {
    let mock_response = r#"{
        "local_results": [
            {
                "title": "Restaurant 1",
                "rating": 4.5,
                "reviews": 100,
                "address": "123 Test St",
                "data_id": "id_1"
            },
            {
                "title": "Restaurant 2",
                "rating": 4.0,
                "reviews": 50,
                "address": "456 Test Ave",
                "data_id": "id_2"
            },
            {
                "title": "Restaurant 3",
                "rating": 4.8,
                "reviews": 200,
                "address": "789 Test Blvd",
                "data_id": "id_3"
            }
        ]
    }"#;

    let mock_client = MockHttpClient::new()
        .with_response("https://serpapi.com/search", 200, mock_response.to_string());

    let searcher = SerpApiSearch::new("test_api_key".to_string(), Arc::new(mock_client));

    let result = searcher.search_restaurants("restaurant").await;

    assert!(result.is_ok());
    let places = result.unwrap();
    assert_eq!(places.len(), 3);
    assert_eq!(places[0].title, "Restaurant 1");
    assert_eq!(places[1].title, "Restaurant 2");
    assert_eq!(places[2].title, "Restaurant 3");
}

#[tokio::test]
async fn test_search_restaurants_missing_optional_fields() {
    let mock_response = r#"{
        "local_results": [
            {
                "title": "Minimal Restaurant"
            }
        ]
    }"#;

    let mock_client = MockHttpClient::new()
        .with_response("https://serpapi.com/search", 200, mock_response.to_string());

    let searcher = SerpApiSearch::new("test_api_key".to_string(), Arc::new(mock_client));

    let result = searcher.search_restaurants("minimal").await;

    assert!(result.is_ok());
    let places = result.unwrap();
    assert_eq!(places.len(), 1);
    assert_eq!(places[0].title, "Minimal Restaurant");
    assert_eq!(places[0].rating, None);
    assert_eq!(places[0].reviews, None);
    assert_eq!(places[0].address, None);
}
