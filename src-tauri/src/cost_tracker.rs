use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// Token usage for a single session or aggregated
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TokenUsage {
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_read_tokens: u64,
    pub cache_creation_tokens: u64,
}

impl TokenUsage {
    pub fn total(&self) -> u64 {
        self.input_tokens + self.output_tokens
    }
}

/// Cost summary returned to the frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CostSummary {
    pub total_input_tokens: u64,
    pub total_output_tokens: u64,
    pub total_tokens: u64,
    pub estimated_cost_usd: f64,
    pub model_breakdown: Vec<ModelCost>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelCost {
    pub model: String,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cost_usd: f64,
}

/// Per-model pricing (USD per 1M tokens)
struct ModelPricing {
    input_per_1m: f64,
    output_per_1m: f64,
}

fn pricing_table() -> HashMap<&'static str, ModelPricing> {
    let mut m = HashMap::new();
    // Claude models
    m.insert("claude-sonnet-4-5-20250929", ModelPricing { input_per_1m: 3.0, output_per_1m: 15.0 });
    m.insert("claude-sonnet-4-5-thinking", ModelPricing { input_per_1m: 3.0, output_per_1m: 15.0 });
    m.insert("claude-haiku-4-5-20251001", ModelPricing { input_per_1m: 0.80, output_per_1m: 4.0 });
    m.insert("claude-sonnet-4-20250514", ModelPricing { input_per_1m: 3.0, output_per_1m: 15.0 });
    m.insert("claude-opus-4-20250514", ModelPricing { input_per_1m: 15.0, output_per_1m: 75.0 });
    m.insert("claude-3-5-sonnet-20241022", ModelPricing { input_per_1m: 3.0, output_per_1m: 15.0 });
    m.insert("claude-3-5-haiku-20241022", ModelPricing { input_per_1m: 0.80, output_per_1m: 4.0 });
    // OpenAI / Codex models
    m.insert("o4-mini", ModelPricing { input_per_1m: 1.10, output_per_1m: 4.40 });
    m.insert("o3", ModelPricing { input_per_1m: 2.0, output_per_1m: 8.0 });
    m.insert("gpt-4.1", ModelPricing { input_per_1m: 2.0, output_per_1m: 8.0 });
    m.insert("gpt-4.1-mini", ModelPricing { input_per_1m: 0.40, output_per_1m: 1.60 });
    m.insert("gpt-4.1-nano", ModelPricing { input_per_1m: 0.10, output_per_1m: 0.40 });
    // Gemini & GLM
    m.insert("gemini-2.5-pro", ModelPricing { input_per_1m: 1.25, output_per_1m: 10.0 });
    m.insert("gemini-2.5-flash", ModelPricing { input_per_1m: 0.15, output_per_1m: 0.60 });
    m.insert("gemini-2.0-flash", ModelPricing { input_per_1m: 0.10, output_per_1m: 0.40 });
    m.insert("glm-4", ModelPricing { input_per_1m: 0.15, output_per_1m: 0.60 }); // Approx fallback for GLM-4 series
    m
}

fn estimate_cost(model: &str, input_tokens: u64, output_tokens: u64) -> f64 {
    let table = pricing_table();
    // Try exact match first, then prefix match
    let pricing = table.get(model).or_else(|| {
        table.iter()
            .find(|(k, _)| model.starts_with(*k) || k.starts_with(model.split('-').next().unwrap_or("")))
            .map(|(_, v)| v)
    });

    match pricing {
        Some(p) => {
            (input_tokens as f64 / 1_000_000.0) * p.input_per_1m
                + (output_tokens as f64 / 1_000_000.0) * p.output_per_1m
        }
        None => {
            // Fallback: use a mid-range estimate ($3/1M input, $15/1M output)
            (input_tokens as f64 / 1_000_000.0) * 3.0
                + (output_tokens as f64 / 1_000_000.0) * 15.0
        }
    }
}

/// Read Claude Code stats-cache.json for today's usage
fn read_claude_stats_cache() -> Vec<(u64, u64, String)> {
    let mut results = Vec::new();
    let path = match dirs::home_dir() {
        Some(p) => p.join(".claude/stats-cache.json"),
        None => return results,
    };
    
    let content = match std::fs::read_to_string(&path) {
        Ok(c) => c,
        Err(_) => return results,
    };
    let json: serde_json::Value = match serde_json::from_str(&content) {
        Ok(v) => v,
        Err(_) => return results,
    };

    let today_str = chrono::Local::now().format("%Y-%m-%d").to_string();

    // Parse dailyModelTokens array if present
    let mut found_today = false;
    if let Some(daily_tokens) = json.get("dailyModelTokens").and_then(|a| a.as_array()) {
        for day in daily_tokens {
            if day.get("date").and_then(|d| d.as_str()) == Some(&today_str) {
                found_today = true;
                if let Some(tokens_by_model) = day.get("tokensByModel").and_then(|m| m.as_object()) {
                    for (model_name, total_tokens_val) in tokens_by_model {
                        let tokens = total_tokens_val.as_u64().unwrap_or(0);
                        if tokens > 0 {
                            // Claude Code daily metrics combine input and output.
                            // Since 90%+ is typically input, we estimate 90% as input and 10% as output.
                            let input = (tokens as f64 * 0.9) as u64;
                            let output = (tokens as f64 * 0.1) as u64;
                            results.push((input, output, model_name.clone()));
                        }
                    }
                }
            }
        }
    }

    results
}

/// Scan Codex session JSONL files from today for token usage
fn read_codex_today_usage() -> Option<(u64, u64, String)> {
    let today = chrono::Local::now();
    let session_dir = dirs::home_dir()?
        .join(format!(".codex/sessions/{}", today.format("%Y/%m/%d")));

    if !session_dir.exists() {
        return None;
    }

    let mut total_input = 0u64;
    let mut total_output = 0u64;
    let mut last_model = String::from("o4-mini");

    if let Ok(entries) = std::fs::read_dir(&session_dir) {
        for entry in entries.filter_map(Result::ok) {
            if entry.path().extension().map(|e| e == "jsonl").unwrap_or(false) {
                if let Ok(content) = std::fs::read_to_string(entry.path()) {
                    for line in content.lines() {
                        if let Ok(json) = serde_json::from_str::<serde_json::Value>(line) {
                            if json.get("type").and_then(|t| t.as_str()) == Some("turn.completed") {
                                if let Some(usage) = json.get("usage") {
                                    total_input += usage.get("input_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
                                    total_output += usage.get("output_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
                                }
                            }
                            if let Some(m) = json.get("model").and_then(|v| v.as_str()) {
                                last_model = m.to_string();
                            }
                        }
                    }
                }
            }
        }
    }

    if total_input > 0 || total_output > 0 {
        Some((total_input, total_output, last_model))
    } else {
        None
    }
}

/// Get a combined cost summary across all known agents
pub fn get_cost_summary() -> CostSummary {
    let mut models: Vec<ModelCost> = Vec::new();
    let mut total_in = 0u64;
    let mut total_out = 0u64;
    let mut total_cost = 0.0f64;

    // Claude Code
    for (input, output, model) in read_claude_stats_cache() {
        let cost = estimate_cost(&model, input, output);
        total_in += input;
        total_out += output;
        total_cost += cost;
        models.push(ModelCost {
            model,
            input_tokens: input,
            output_tokens: output,
            cost_usd: cost,
        });
    }

    // Codex
    if let Some((input, output, model)) = read_codex_today_usage() {
        let cost = estimate_cost(&model, input, output);
        total_in += input;
        total_out += output;
        total_cost += cost;
        models.push(ModelCost {
            model,
            input_tokens: input,
            output_tokens: output,
            cost_usd: cost,
        });
    }

    CostSummary {
        total_input_tokens: total_in,
        total_output_tokens: total_out,
        total_tokens: total_in + total_out,
        estimated_cost_usd: total_cost,
        model_breakdown: models,
    }
}
