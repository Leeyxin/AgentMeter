use crate::models::TokenMetrics;

/// Estimates API-equivalent USD cost for observability & budgeting.
/// Rates are per 1M tokens (input / cached input / output) and represent
/// approximate public list prices for comparative telemetry.
pub fn estimate_cost_usd(model: Option<&str>, tokens: &TokenMetrics) -> f64 {
    let m = model.unwrap_or("default").to_ascii_lowercase();

    let (input_per_m, cached_per_m, output_per_m) = if m.contains("flash-lite") {
        (0.10, 0.025, 0.40)
    } else if m.contains("flash") {
        (0.30, 0.075, 2.50)
    } else if m.contains("gemini") || m.contains("neon") || m.contains("antigravity") {
        (1.25, 0.31, 10.00)
    } else if m.contains("o3") || m.contains("codex") || m.contains("gpt-5") {
        (2.00, 0.50, 8.00)
    } else if m.contains("opus") {
        (15.00, 1.50, 75.00)
    } else if m.contains("sonnet") || m.contains("claude") {
        (3.00, 0.30, 15.00)
    } else {
        (1.50, 0.35, 6.00)
    };

    let uncached_input = tokens.input_tokens.saturating_sub(tokens.cached_input_tokens);
    let cost = (uncached_input as f64 / 1_000_000.0) * input_per_m
        + (tokens.cached_input_tokens as f64 / 1_000_000.0) * cached_per_m
        + (tokens.output_tokens as f64 / 1_000_000.0) * output_per_m;

    (cost * 10_000.0).round() / 10_000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_cached_discount() {
        let mut metrics = TokenMetrics {
            input_tokens: 1_000_000,
            cached_input_tokens: 800_000,
            output_tokens: 100_000,
            reasoning_tokens: 0,
            total_tokens: 1_100_000,
            cache_hit_rate_percent: 80.0,
            estimated_cost_usd: 0.0,
        };
        let cost = estimate_cost_usd(Some("gpt-5-codex"), &metrics);
        // uncached 0.2M * 2.0 = 0.40, cached 0.8M * 0.5 = 0.40, output 0.1M * 8.0 = 0.80 => 1.60
        assert!((cost - 1.60).abs() < 0.01);
        metrics.estimated_cost_usd = cost;
        assert!(metrics.estimated_cost_usd > 1.5);
    }
}
