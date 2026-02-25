use restaurant_review::prompts;
use std::collections::HashMap;

#[test]
fn test_fill_prompt() {
    let template = "Hello {name}, welcome to {place}!";
    let mut values = HashMap::new();
    values.insert("name", "John");
    values.insert("place", "Paris");

    let result = prompts::fill_prompt(template, values);
    assert_eq!(result, "Hello John, welcome to Paris!");
}

#[test]
fn test_fill_prompt_with_missing_placeholder() {
    let template = "Hello {name}, you are {age} years old.";
    let mut values = HashMap::new();
    values.insert("name", "Alice");

    let result = prompts::fill_prompt(template, values);
    assert_eq!(result, "Hello Alice, you are {age} years old.");
}

#[test]
fn test_fill_prompt_empty_template() {
    let template = "";
    let values = HashMap::new();

    let result = prompts::fill_prompt(template, values);
    assert_eq!(result, "");
}

#[test]
fn test_fill_prompt_multiple_same_placeholder() {
    let template = "Hello {name}, nice to meet you {name}!";
    let mut values = HashMap::new();
    values.insert("name", "Bob");

    let result = prompts::fill_prompt(template, values);
    assert_eq!(result, "Hello Bob, nice to meet you Bob!");
}

#[test]
fn test_review_analysis_prompt_constant() {
    let template = prompts::REVIEW_ANALYSIS_PROMPT;

    // Verify the template contains expected placeholders
    assert!(template.contains("{restaurant_name}"));
    assert!(template.contains("{reviews}"));

    // Verify it contains expected instructions
    assert!(template.contains("JSON format"));
    assert!(template.contains("summary"));
    assert!(template.contains("sentiment"));
    assert!(template.contains("key_points"));
}

#[test]
fn test_fill_review_analysis_prompt() {
    let mut values = HashMap::new();
    values.insert("restaurant_name", "Test Restaurant");
    values.insert("reviews", "Rating: 5/5 - Great food!");

    let filled = prompts::fill_prompt(prompts::REVIEW_ANALYSIS_PROMPT, values);

    assert!(filled.contains("Test Restaurant"));
    assert!(filled.contains("Rating: 5/5 - Great food!"));
    assert!(!filled.contains("{restaurant_name}"));
    assert!(!filled.contains("{reviews}"));
}

#[test]
fn test_review_analysis_prompt_with_empty_reviews() {
    let mut values = HashMap::new();
    values.insert("restaurant_name", "Empty Restaurant");
    values.insert("reviews", "");

    let filled = prompts::fill_prompt(prompts::REVIEW_ANALYSIS_PROMPT, values);

    assert!(filled.contains("Empty Restaurant"));
    assert!(filled.contains("Reviews:\n\n"));
}
