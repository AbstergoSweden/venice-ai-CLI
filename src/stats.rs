use crate::cache::{Cache, ModelStats};
use anyhow::Result;

pub fn print_stats(cache: &Cache) -> Result<()> {
    let stats = cache.stats_list()?;
    if stats.is_empty() {
        println!("No stats recorded.");
        return Ok(());
    }

    let totals = aggregate(&stats);
    println!("Totals:");
    println!(
        "  requests: {}  errors: {}  avg_latency_ms: {:.1}",
        totals.request_count,
        totals.error_count,
        totals.avg_latency_ms
    );
    println!(
        "  prompt_tokens: {}  completion_tokens: {}  total_tokens: {}",
        totals.prompt_tokens, totals.completion_tokens, totals.total_tokens
    );
    println!(
        "  cached_tokens: {}  cache_creation_input_tokens: {}",
        totals.cached_tokens, totals.cache_creation_input_tokens
    );
    println!();
    println!(
        "Model\trequests\terrors\tavg_ms\tprompt\tcompletion\ttotal\tcached\tcache_write"
    );
    for row in stats {
        let avg = if row.request_count == 0 {
            0.0
        } else {
            row.total_latency_ms as f64 / row.request_count as f64
        };
        println!(
            "{}\t{}\t{}\t{:.1}\t{}\t{}\t{}\t{}\t{}",
            row.model,
            row.request_count,
            row.error_count,
            avg,
            row.prompt_tokens,
            row.completion_tokens,
            row.total_tokens,
            row.cached_tokens,
            row.cache_creation_input_tokens
        );
    }
    Ok(())
}

fn aggregate(rows: &[ModelStats]) -> ModelStats {
    let mut out = ModelStats::default();
    for r in rows {
        out.request_count += r.request_count;
        out.error_count += r.error_count;
        out.total_latency_ms += r.total_latency_ms;
        out.prompt_tokens += r.prompt_tokens;
        out.completion_tokens += r.completion_tokens;
        out.total_tokens += r.total_tokens;
        out.cached_tokens += r.cached_tokens;
        out.cache_creation_input_tokens += r.cache_creation_input_tokens;
    }
    if out.request_count > 0 {
        out.avg_latency_ms = out.total_latency_ms as f64 / out.request_count as f64;
    }
    out
}
