/// Execute a web search tool call
pub async fn execute_web_search(query: &str) -> Result<String, String> {
    // Use DuckDuckGo HTML search (no API key required)
    let url = format!("https://html.duckduckgo.com/html/?q={}", urlencoding::encode(query));

    let client = reqwest::Client::new();
    let response = client
        .get(&url)
        .header("User-Agent", "Mozilla/5.0 (compatible)")
        .send()
        .await
        .map_err(|e| format!("Search request failed: {}", e))?;

    if !response.status().is_success() {
        return Err(format!("Search failed with status: {}", response.status()));
    }

    let html = response.text().await.map_err(|e| e.to_string())?;

    // Extract search results with URLs from HTML
    let search_results = extract_search_results_with_urls(&html);

    if search_results.is_empty() {
        return Ok(format!("No results found for query: {}", query));
    }

    // Format search results summary (first 10)
    let mut output = String::from("Search Results:\n\n");
    for (i, result) in search_results.iter().enumerate().take(10) {
        output.push_str(&format!("{}. {}\n   {}\n\n",
            i + 1,
            result.title.as_deref().unwrap_or("No title"),
            result.url
        ));
    }

    // Fetch content from URLs until we have 5 successful fetches
    output.push_str("\n--- Detailed Content from Top Results ---\n\n");

    let mut successful_fetches = 0;
    let target_fetches = 5;

    for (i, result) in search_results.iter().enumerate() {
        if successful_fetches >= target_fetches {
            break;
        }

        tracing::info!("Fetching content from: {} (attempt {}/{})", result.url, i + 1, search_results.len());

        match fetch_page_content(&result.url).await {
            Ok(content) => {
                successful_fetches += 1;
                output.push_str(&format!("=== Result {}: {} ===\n", successful_fetches, result.url));
                output.push_str(&format!("{}\n\n", content));
            }
            Err(e) => {
                tracing::warn!("Failed to fetch {} ({}), trying next URL...", result.url, e);
            }
        }
    }

    if successful_fetches < target_fetches {
        output.push_str(&format!("\n[Note: Only {} out of {} target results could be fetched successfully]\n",
            successful_fetches, target_fetches));
    }

    Ok(output)
}

/// Represents a search result with URL
#[derive(Debug, Clone)]
struct SearchResult {
    url: String,
    title: Option<String>,
}

/// Extract search results with URLs from DuckDuckGo HTML
fn extract_search_results_with_urls(html: &str) -> Vec<SearchResult> {
    let mut results = Vec::new();

    // Split by result divs
    for part in html.split("result__a") {
        // Try to extract URL from href
        let url = if let Some(href_start) = part.find("href=\"") {
            let url_start = href_start + 6;
            if let Some(url_end) = part[url_start..].find("\"") {
                let raw_url = &part[url_start..url_start + url_end];

                // DuckDuckGo uses redirect URLs, extract the actual URL
                if raw_url.contains("uddg=") {
                    if let Some(uddg_start) = raw_url.find("uddg=") {
                        let actual_url_start = uddg_start + 5;
                        urlencoding::decode(&raw_url[actual_url_start..])
                            .ok()
                            .map(|s| s.to_string())
                    } else {
                        None
                    }
                } else {
                    Some(raw_url.to_string())
                }
            } else {
                None
            }
        } else {
            None
        };

        if let Some(url) = url {
            // Skip if not a valid HTTP(S) URL
            if !url.starts_with("http://") && !url.starts_with("https://") {
                continue;
            }

            results.push(SearchResult {
                url,
                title: None,
            });

            // Limit to top 20 results
            if results.len() >= 20 {
                break;
            }
        }
    }

    results
}

/// Fetch and extract text content from a web page
async fn fetch_page_content(url: &str) -> Result<String, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| e.to_string())?;

    let response = client
        .get(url)
        .header("User-Agent", "Mozilla/5.0 (compatible)")
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    if !response.status().is_success() {
        return Err(format!("HTTP {}", response.status()));
    }

    let html = response.text().await.map_err(|e| e.to_string())?;

    // Extract readable text from HTML
    let content = extract_text_from_html(&html);

    // Limit content length to avoid overwhelming the model
    const MAX_CONTENT_LENGTH: usize = 4000;
    if content.len() > MAX_CONTENT_LENGTH {
        // Find a valid UTF-8 character boundary to safely truncate
        let truncate_at = find_char_boundary(&content, MAX_CONTENT_LENGTH);
        Ok(format!("{}...\n\n[Content truncated - {} characters total]",
            &content[..truncate_at],
            content.len()))
    } else {
        Ok(content)
    }
}

/// Find a valid UTF-8 character boundary at or before the given index
fn find_char_boundary(s: &str, max_index: usize) -> usize {
    let mut index = max_index.min(s.len());

    // Search backwards for a valid character boundary
    while index > 0 && !s.is_char_boundary(index) {
        index -= 1;
    }

    index
}

/// Extract readable text content from HTML
fn extract_text_from_html(html: &str) -> String {
    let mut text = String::new();
    let mut in_tag = false;
    let mut in_script = false;
    let mut in_style = false;
    let mut chars = html.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '<' {
            in_tag = true;

            // Check if this is a script or style tag
            let remaining: String = chars.clone().take(10).collect();
            if remaining.to_lowercase().starts_with("script") {
                in_script = true;
            } else if remaining.to_lowercase().starts_with("style") {
                in_style = true;
            } else if remaining.to_lowercase().starts_with("/script") {
                in_script = false;
            } else if remaining.to_lowercase().starts_with("/style") {
                in_style = false;
            }
            continue;
        }

        if c == '>' {
            in_tag = false;
            continue;
        }

        if !in_tag && !in_script && !in_style {
            text.push(c);
        }
    }

    // Clean up the text
    text = text
        .replace("&quot;", "\"")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", " ")
        .replace("\n\n\n", "\n\n")
        .replace("\t", " ");

    // Remove multiple spaces
    let words: Vec<&str> = text.split_whitespace().collect();
    words.join(" ")
}

/// Execute a tool call and return the result as a message
pub async fn execute_tool_call(
    tool_call: &crate::ollama::ToolCall,
) -> crate::ollama::Message {
    tracing::debug!("Processing tool call: {:?}", tool_call);

    let tool_name = &tool_call.function.name;

    match tool_name.as_str() {
        "web_search" => {
            tracing::debug!("Tool call arguments: {:?}", tool_call.function.arguments);

            // Extract query from arguments
            if let Some(query) = tool_call.function.arguments.get("query").and_then(|v| v.as_str()) {
                tracing::info!("Executing web search for: {}", query);

                // Execute web search
                match execute_web_search(query).await {
                    Ok(results) => {
                        crate::ollama::Message {
                            role: "tool".to_string(),
                            content: results,
                            tool_calls: None,
                        }
                    }
                    Err(e) => {
                        tracing::error!("Web search failed: {}", e);
                        crate::ollama::Message {
                            role: "tool".to_string(),
                            content: format!("Search failed: {}", e),
                            tool_calls: None,
                        }
                    }
                }
            } else {
                tracing::error!("Web search tool call missing 'query' argument");
                crate::ollama::Message {
                    role: "tool".to_string(),
                    content: "Error: Missing 'query' parameter".to_string(),
                    tool_calls: None,
                }
            }
        }
        _ => {
            tracing::warn!("Unknown tool: {}", tool_name);
            crate::ollama::Message {
                role: "tool".to_string(),
                content: format!("Error: Unknown tool '{}'", tool_name),
                tool_calls: None,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_search_results_with_urls_empty() {
        let html = "No matching result links in this HTML";
        let results = extract_search_results_with_urls(html);
        assert_eq!(results.len(), 0);
    }

    #[test]
    fn test_extract_search_results_with_urls() {
        let html = r#"
            <a class="result__a" href="https://example.com/page1">Result 1</a>
            <a class="result__a" href="https://example.com/page2">Result 2</a>
        "#;
        let results = extract_search_results_with_urls(html);
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].url, "https://example.com/page1");
        assert_eq!(results[1].url, "https://example.com/page2");
    }

    #[test]
    fn test_extract_search_results_filters_non_http() {
        let html = r#"
            <a class="result__a" href="https://example.com/good">Result</a>
            <a class="result__a" href="javascript:void(0)">Bad</a>
            <a class="result__a" href="mailto:test@example.com">Email</a>
        "#;
        let results = extract_search_results_with_urls(html);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].url, "https://example.com/good");
    }

    #[test]
    fn test_extract_text_from_html_basic() {
        let html = "<html><body><p>Hello world</p></body></html>";
        let text = extract_text_from_html(html);
        assert!(text.contains("Hello world"));
    }

    #[test]
    fn test_extract_text_from_html_removes_scripts() {
        let html = r#"
            <html>
            <body>
                <p>Visible text</p>
                <script>console.log("hidden");</script>
                <p>More text</p>
            </body>
            </html>
        "#;
        let text = extract_text_from_html(html);
        assert!(text.contains("Visible text"));
        assert!(text.contains("More text"));
        assert!(!text.contains("console.log"));
    }

    #[test]
    fn test_extract_text_from_html_html_entities() {
        let html = "<p>&quot;Hello&quot; &amp; &lt;world&gt;</p>";
        let text = extract_text_from_html(html);
        assert!(text.contains("\"Hello\" & <world>"));
    }

    #[test]
    fn test_extract_text_from_html_removes_tags() {
        let html = "<p>This is <strong>bold</strong> and <em>italic</em> text</p>";
        let text = extract_text_from_html(html);
        assert_eq!(text, "This is bold and italic text");
    }

    #[test]
    fn test_extract_search_results_limits_to_20() {
        // Create HTML with 25 results
        let mut html = String::new();
        for i in 1..=25 {
            html.push_str(&format!(
                r#"<a class="result__a" href="https://example.com/page{}">Result {}</a>"#,
                i, i
            ));
        }

        let results = extract_search_results_with_urls(&html);
        // Should only extract 20 results
        assert_eq!(results.len(), 20);
        assert_eq!(results[0].url, "https://example.com/page1");
        assert_eq!(results[19].url, "https://example.com/page20");
    }

    #[test]
    fn test_truncate_utf8_safely() {
        // Create a string with multi-byte UTF-8 characters (emoji, Chinese, etc.)
        let mut text = String::new();
        // Add text up to just before 4000 bytes
        for _ in 0..1000 {
            text.push_str("Test "); // 5 bytes each
        }
        // This creates a 5000 byte string

        // Add some multi-byte characters near the boundary
        text.push_str("Hello 你好 🚀 World");

        // Simulate what fetch_page_content does
        const MAX_CONTENT_LENGTH: usize = 4000;
        if text.len() > MAX_CONTENT_LENGTH {
            let truncate_at = find_char_boundary(&text, MAX_CONTENT_LENGTH);
            let truncated = &text[..truncate_at];

            // Should not panic and should be valid UTF-8
            assert!(truncate_at <= MAX_CONTENT_LENGTH);
            assert!(truncated.is_empty() || truncated.len() <= MAX_CONTENT_LENGTH);
            // This will panic if truncation was done incorrectly
            let _test_valid = truncated.to_string();
        }
    }

    #[test]
    fn test_find_char_boundary() {
        // Test with ASCII
        let ascii = "Hello World";
        assert_eq!(find_char_boundary(ascii, 5), 5);
        assert_eq!(find_char_boundary(ascii, 100), 11); // Beyond end

        // Test with multi-byte UTF-8
        let utf8 = "Hello 你好 🚀"; // 你 and 好 are 3 bytes each, 🚀 is 4 bytes
        // "Hello " = 6 bytes
        // "你" = 3 bytes (6-8)
        // "好" = 3 bytes (9-11)
        // " " = 1 byte (12)
        // "🚀" = 4 bytes (13-16)

        // Try to cut in middle of 你 (byte 7 or 8)
        let boundary = find_char_boundary(utf8, 7);
        assert!(utf8.is_char_boundary(boundary));
        assert_eq!(boundary, 6); // Should back up to before 你

        // Try to cut in middle of 🚀 (byte 14 or 15)
        let boundary = find_char_boundary(utf8, 14);
        assert!(utf8.is_char_boundary(boundary));
        assert_eq!(boundary, 13); // Should back up to before 🚀
    }
}
