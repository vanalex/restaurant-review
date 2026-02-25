use restaurant_review::service::reviews::{ReviewSearch, SerpApiReviewSearch};
use restaurant_review::service::http_client::MockHttpClient;
use std::sync::Arc;

#[tokio::test]
async fn test_fetch_reviews_success() {
    let mock_response = r#"{
        "reviews": [
            {
                "rating": 5.0,
                "date": "2024-01-15",
                "snippet": "Amazing food and great service!",
                "user": {
                    "name": "John Doe"
                }
            },
            {
                "rating": 4.0,
                "date": "2024-01-10",
                "snippet": "Good experience overall.",
                "user": {
                    "name": "Jane Smith"
                }
            }
        ]
    }"#;

    let mock_client = MockHttpClient::new()
        .with_response("https://serpapi.com/search", 200, mock_response.to_string());

    let searcher = SerpApiReviewSearch::new("test_api_key".to_string(), Arc::new(mock_client));

    let result = searcher.fetch_reviews("test_data_id").await;

    assert!(result.is_ok());
    let reviews = result.unwrap();
    assert_eq!(reviews.len(), 2);
    assert_eq!(reviews[0].rating, Some(5.0));
    assert_eq!(reviews[0].snippet, Some("Amazing food and great service!".to_string()));
    assert_eq!(reviews[1].rating, Some(4.0));
}

#[tokio::test]
async fn test_fetch_reviews_empty() {
    let mock_response = r#"{
        "reviews": []
    }"#;

    let mock_client = MockHttpClient::new()
        .with_response("https://serpapi.com/search", 200, mock_response.to_string());

    let searcher = SerpApiReviewSearch::new("test_api_key".to_string(), Arc::new(mock_client));

    let result = searcher.fetch_reviews("test_data_id").await;

    assert!(result.is_ok());
    let reviews = result.unwrap();
    assert_eq!(reviews.len(), 0);
}

#[tokio::test]
async fn test_fetch_reviews_no_reviews_field() {
    let mock_response = r#"{}"#;

    let mock_client = MockHttpClient::new()
        .with_response("https://serpapi.com/search", 200, mock_response.to_string());

    let searcher = SerpApiReviewSearch::new("test_api_key".to_string(), Arc::new(mock_client));

    let result = searcher.fetch_reviews("test_data_id").await;

    assert!(result.is_ok());
    let reviews = result.unwrap();
    assert_eq!(reviews.len(), 0);
}

#[tokio::test]
async fn test_fetch_reviews_api_error() {
    let mock_error = r#"{"error": "Invalid data_id"}"#;

    let mock_client = MockHttpClient::new()
        .with_response("https://serpapi.com/search", 400, mock_error.to_string());

    let searcher = SerpApiReviewSearch::new("test_api_key".to_string(), Arc::new(mock_client));

    let result = searcher.fetch_reviews("invalid_id").await;

    assert!(result.is_err());
    let error = result.unwrap_err();
    assert!(error.to_string().contains("400"));
}

#[tokio::test]
async fn test_fetch_reviews_with_missing_fields() {
    let mock_response = r#"{
        "reviews": [
            {
                "rating": 4.5
            },
            {
                "snippet": "Great place!"
            }
        ]
    }"#;

    let mock_client = MockHttpClient::new()
        .with_response("https://serpapi.com/search", 200, mock_response.to_string());

    let searcher = SerpApiReviewSearch::new("test_api_key".to_string(), Arc::new(mock_client));

    let result = searcher.fetch_reviews("test_data_id").await;

    assert!(result.is_ok());
    let reviews = result.unwrap();
    assert_eq!(reviews.len(), 2);
    assert_eq!(reviews[0].rating, Some(4.5));
    assert_eq!(reviews[0].snippet, None);
    assert_eq!(reviews[1].rating, None);
    assert_eq!(reviews[1].snippet, Some("Great place!".to_string()));
}

#[tokio::test]
async fn test_fetch_reviews_unauthorized() {
    let mock_error = r#"{"error": "Invalid API key"}"#;

    let mock_client = MockHttpClient::new()
        .with_response("https://serpapi.com/search", 401, mock_error.to_string());

    let searcher = SerpApiReviewSearch::new("invalid_key".to_string(), Arc::new(mock_client));

    let result = searcher.fetch_reviews("test_data_id").await;

    assert!(result.is_err());
    let error = result.unwrap_err();
    assert!(error.to_string().contains("401"));
}
