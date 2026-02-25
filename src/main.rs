use restaurant_review::{
    analyze_reviews_with_openai, fetch_reviews, get_user_input,
    print_review_summary,
};
use restaurant_review::service::search::{RestaurantSearch, SerpApiSearch};
use restaurant_review::service::http_client::ReqwestHttpClient;
use anyhow::Result;
use log::{info, warn, error};
use std::env;
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    env_logger::init();
    // Load API keys from environment
    let serpapi_key = env::var("SERPAPI_API_KEY")
        .expect("SERPAPI_API_KEY must be set");

    env::var("OPENAI_API_KEY")
        .expect("OPENAI_API_KEY must be set");

    info!("\n🍕 Restaurant Review Analyzer");
    info!("{}\n", "=".repeat(60));

    // Get user input for query only
    let query = match get_user_input("\n🔍 Enter search query (e.g., 'pizza restaurant', 'sushi'): ") {
        Ok(q) => {
            eprintln!("DEBUG: Query received: '{}'", q);
            q
        }
        Err(e) => {
            eprintln!("ERROR: Failed to read input: {}", e);
            return Err(e);
        }
    };

    if query.is_empty() {
        eprintln!("ERROR: Query is empty!");
        anyhow::bail!("Query cannot be empty");
    }

    let num_restaurants_to_analyze = 1; // Analyze first restaurant

    info!("Query received: '{}'", query);

    // Step 1: Search for restaurants
    eprintln!("DEBUG: About to call search_restaurants...");
    let http_client = Arc::new(ReqwestHttpClient::new()?);
    let searcher = SerpApiSearch::new(serpapi_key.clone(), http_client);
    let places = match searcher.search_restaurants(&query).await {
        Ok(p) => {
            eprintln!("DEBUG: Search succeeded, found {} places", p.len());
            p
        }
        Err(e) => {
            eprintln!("ERROR: Search failed: {}", e);
            return Err(e);
        }
    };

    if places.is_empty() {
        warn!("❌ No restaurants found!");
        return Ok(());
    }

    // Step 2: Process each restaurant
    for (idx, place) in places.iter().take(num_restaurants_to_analyze).enumerate() {
        info!("\n{}", "=".repeat(60));
        info!("🏪 Restaurant #{}: {}", idx + 1, place.title);
        info!("{}", "=".repeat(60));

        if let Some(address) = &place.address {
            info!("📍 Address: {}", address);
        }
        info!("⭐ Average Rating: {}/5", place.rating.unwrap_or(0.0));
        info!("📊 Total Reviews: {}", place.reviews.unwrap_or(0));

        // Check if we have a data_id to fetch reviews
        let data_id = match &place.data_id {
            Some(id) => id,
            None => {
                warn!("⚠️  No data_id available for this restaurant, skipping...");
                continue;
            }
        };

        // Step 3: Fetch reviews
        match fetch_reviews(&serpapi_key, data_id).await {
            Ok(reviews) => {
                if reviews.is_empty() {
                    warn!("⚠️  No reviews found for this restaurant");
                    continue;
                }

                info!("\n📋 Latest Reviews:");
                info!("{}", "-".repeat(60));

                // Display first few reviews
                for review in reviews.iter().take(5) {
                    print_review_summary(review);
                }

                // Step 4: Analyze with OpenAI
                info!("\n{}", "-".repeat(60));
                match analyze_reviews_with_openai(&place.title, &reviews).await {
                    Ok(analysis) => {
                        info!("\n✨ AI Analysis:");
                        info!("{}", "-".repeat(60));
                        info!("\n📝 Summary:\n   {}", analysis.summary);
                        info!("\n😊 Sentiment: {}", analysis.sentiment);
                        info!("\n🔑 Key Points:");
                        for (i, point) in analysis.key_points.iter().enumerate() {
                            info!("   {}. {}", i + 1, point);
                        }
                        info!("\n💡 Overall Assessment:\n   {}", analysis.overall_rating);
                    }
                    Err(e) => {
                        error!("❌ Error analyzing reviews: {}", e);
                    }
                }
            }
            Err(e) => {
                error!("❌ Error fetching reviews: {}", e);
            }
        }
    }

    info!("\n{}", "=".repeat(60));
    info!("✅ Analysis complete!\n");

    Ok(())
}