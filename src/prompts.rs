use std::collections::HashMap;

/// Prompt template for analyzing restaurant reviews
pub const REVIEW_ANALYSIS_PROMPT: &str = r#"Analyze these reviews for "{restaurant_name}" and provide a comprehensive analysis.

Reviews:
{reviews}

Please provide your analysis in the following JSON format:
{{
  "summary": "A 2-3 sentence summary of the overall customer experience",
  "sentiment": "Overall sentiment (Positive/Negative/Neutral/Mixed)",
  "key_points": ["point 1", "point 2", "point 3"],
  "overall_rating": "Brief assessment of the restaurant based on reviews"
}}

Be specific and reference actual points from the reviews."#;

/// Replace placeholders in a prompt template with actual values
pub fn fill_prompt(template: &str, values: HashMap<&str, &str>) -> String {
    let mut result = template.to_string();
    for (key, value) in values {
        let placeholder = format!("{{{}}}", key);
        result = result.replace(&placeholder, value);
    }
    result
}
