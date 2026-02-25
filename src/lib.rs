pub mod models;
pub mod service;
pub mod prompts;
use std::io::{self, Write};
use async_openai::{
    types::{ChatCompletionRequestUserMessageArgs, CreateChatCompletionRequestArgs},
    Client as OpenAIClient,
};
use log::info;
use models::{Review, ReviewAnalysis};
use service::reviews::{ReviewSearch, SerpApiReviewSearch};
use service::http_client::ReqwestHttpClient;
use std::sync::Arc;
use std::collections::HashMap;

pub async fn fetch_reviews(
    api_key: &str,
    data_id: &str,
) -> anyhow::Result<Vec<Review>> {
    let http_client = Arc::new(ReqwestHttpClient::new()?);
    let review_searcher = SerpApiReviewSearch::new(api_key.to_string(), http_client);
    review_searcher.fetch_reviews(data_id).await
}

pub async fn analyze_reviews_with_openai(
    restaurant_name: &str,
    reviews: &[Review],
) -> anyhow::Result<ReviewAnalysis> {
    let client = OpenAIClient::new();

    // Combine reviews into a structured format
    let reviews_text: Vec<String> = reviews
        .iter()
        .filter_map(|r| {
            r.snippet.as_ref().map(|snippet| {
                format!(
                    "Rating: {}/5 - {} - \"{}\"",
                    r.rating.unwrap_or(0.0),
                    r.date.as_deref().unwrap_or("Unknown date"),
                    snippet
                )
            })
        })
        .collect();

    if reviews_text.is_empty() {
        anyhow::bail!("No review text available to analyze");
    }

    let combined_reviews = reviews_text.join("\n\n");

    // Fill the prompt template with actual values
    let mut prompt_values = HashMap::new();
    prompt_values.insert("restaurant_name", restaurant_name);
    prompt_values.insert("reviews", combined_reviews.as_str());
    let prompt = prompts::fill_prompt(prompts::REVIEW_ANALYSIS_PROMPT, prompt_values);

    info!("🤖 Analyzing reviews with OpenAI...");
    eprintln!("DEBUG: Calling OpenAI API...");

    let request = CreateChatCompletionRequestArgs::default()
        .model("gpt-4o-mini")
        .messages([ChatCompletionRequestUserMessageArgs::default()
            .content(prompt)
            .build()?
            .into()])
        .temperature(1.0)
        .build()?;

    eprintln!("DEBUG: Sending request to OpenAI...");
    let response = client.chat().create(request).await?;
    eprintln!("DEBUG: Got response from OpenAI");
    let content = response.choices[0]
        .message
        .content
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("No content in response"))?;

    // Try to extract JSON from the response
    let json_content = if let Some(start) = content.find('{') {
        if let Some(end) = content.rfind('}') {
            &content[start..=end]
        } else {
            content
        }
    } else {
        content
    };

    let analysis: ReviewAnalysis = serde_json::from_str(json_content)
        .map_err(|e| anyhow::anyhow!("Failed to parse analysis JSON: {}. Content: {}", e, json_content))?;

    Ok(analysis)
}

pub fn print_review_summary(review: &Review) {
    info!("\n  ⭐ Rating: {}/5", review.rating.unwrap_or(0.0));
    if let Some(user) = &review.user {
        if let Some(name) = &user.name {
            info!("  👤 By: {}", name);
        }
    }
    if let Some(date) = &review.date {
        info!("  📅 Date: {}", date);
    }
    if let Some(snippet) = &review.snippet {
        info!("  💬 \"{}\"\n", snippet);
    }
}

pub async fn get_auto_location() -> anyhow::Result<(String, String)> {
    eprintln!("DEBUG: Building HTTP client...");
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(3))
        .connect_timeout(std::time::Duration::from_secs(3))
        .build()?;

    eprintln!("DEBUG: Making request to ip-api.com...");
    // Use IP-based geolocation with timeout
    let response = tokio::time::timeout(
        std::time::Duration::from_secs(5),
        client.get("http://ip-api.com/json/").send()
    )
    .await
    .map_err(|_| {
        eprintln!("DEBUG: Request timed out!");
        anyhow::anyhow!("Location detection timed out")
    })?
    .map_err(|e| {
        eprintln!("DEBUG: Request failed: {}", e);
        anyhow::anyhow!("Failed to get location: {}", e)
    })?;

    eprintln!("DEBUG: Got response, parsing JSON...");
    let data: serde_json::Value = response.json().await?;

    eprintln!("DEBUG: Parsed JSON: {:?}", data);
    let lat = data["lat"].as_f64().ok_or_else(|| anyhow::anyhow!("Failed to get latitude"))?;
    let lon = data["lon"].as_f64().ok_or_else(|| anyhow::anyhow!("Failed to get longitude"))?;
    let city = data["city"].as_str().unwrap_or("Unknown");
    let region = data["regionName"].as_str().unwrap_or("");
    let country = data["country"].as_str().unwrap_or("");

    let location_name = format!("{}, {}, {}", city, region, country);
    let coordinates = format!("@{},{},15z", lat, lon);

    eprintln!("DEBUG: Location detected: {}", location_name);
    Ok((coordinates, location_name))
}

pub fn get_user_input(prompt: &str) -> anyhow::Result<String> {
    eprint!("{}", prompt);
    io::stderr().flush()?;
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input.trim().to_string())
}