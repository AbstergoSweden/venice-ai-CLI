use crate::api::VeniceClient;
use crate::cache::Cache;
use crate::config::Config;
use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    pub name: String,
}

pub async fn list_models(client: &VeniceClient, cache: &mut Cache, cfg: &Config) -> Result<Vec<Model>> {
    if let Err(err) = models_refresh(client, cache, cfg, false).await {
        eprintln!("models refresh failed: {err}; using cached data");
    }
    let (_, models) = cache.models_get()?;
    let mut out = Vec::new();
    
    let arr = if let Some(a) = models.as_array() {
        a
    } else if let Some(a) = models.get("data").and_then(|v| v.as_array()) {
        a
    } else {
        return Ok(vec![]);
    };

    for m in arr {
        let id = m.get("id").and_then(|v| v.as_str()).unwrap_or("-").to_string();
        let name = m.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
        out.push(Model { id, name });
    }
    Ok(out)
}


pub async fn models_refresh(
    client: &VeniceClient,
    cache: &mut Cache,
    _cfg: &Config,
    force: bool,
) -> Result<()> {
    let stale = cache.models_is_stale(_cfg.models_ttl_hours)?;
    if !force && !stale {
        return Ok(());
    }
    let url = client.url("/models");
    let resp = client
        .execute_with_retry(client.client.get(url))
        .await?
        .error_for_status()?;
    let json: Value = resp.json().await?;
    cache.models_put(json)?;
    Ok(())
}

pub async fn models_list(client: &VeniceClient, cache: &mut Cache, cfg: &Config) -> Result<()> {
    if let Err(err) = models_refresh(client, cache, cfg, false).await {
        eprintln!("models refresh failed: {err}; using cached data");
    }
    let (fetched_at, models) = cache.models_get()?;
    println!("Fetched at: {}", fetched_at);
    if let Some(arr) = models.as_array() {
        for m in arr {
            let id = m.get("id").and_then(|v| v.as_str()).unwrap_or("-");
            let name = m.get("name").and_then(|v| v.as_str()).unwrap_or("");
            println!("{id}\t{name}");
        }
    } else {
        // Some APIs return {data:[...]} style; handle best-effort.
        let arr = models
            .get("data")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        for m in arr {
            let id = m.get("id").and_then(|v| v.as_str()).unwrap_or("-");
            let name = m.get("name").and_then(|v| v.as_str()).unwrap_or("");
            println!("{id}\t{name}");
        }
    }
    Ok(())
}

pub async fn models_diff(client: &VeniceClient, cache: &mut Cache, _cfg: &Config) -> Result<()> {
    // Diff cached vs fresh
    let (old_at, old) = cache.models_get()?;
    let url = client.url("/models");
    let resp = client
        .execute_with_retry(client.client.get(url))
        .await?
        .error_for_status()?;
    let fresh: Value = resp.json().await?;
    let fresh_at: DateTime<Utc> = Utc::now();

    let old_ids = extract_ids(&old);
    let new_ids = extract_ids(&fresh);

    let added: Vec<_> = new_ids.difference(&old_ids).cloned().collect();
    let removed: Vec<_> = old_ids.difference(&new_ids).cloned().collect();

    println!("Cached: {old_at}");
    println!("Fresh : {fresh_at}");
    if added.is_empty() && removed.is_empty() {
        println!("No changes.");
    } else {
        if !added.is_empty() {
            println!("Added:");
            for id in &added {
                println!("  {id}");
            }
        }
        if !removed.is_empty() {
            println!("Removed:");
            for id in &removed {
                println!("  {id}");
            }
        }
    }

    cache.models_put(fresh)?;
    Ok(())
}

pub fn models_contains(cache: &Cache, id: &str) -> Result<bool> {
    let (_, models) = cache.models_get()?;
    let mut iter: Vec<Value> = vec![];
    if let Some(arr) = models.as_array() {
        iter = arr.clone();
    } else if let Some(arr) = models.get("data").and_then(|v| v.as_array()) {
        iter = arr.clone();
    }
    for m in iter {
        if m.get("id").and_then(|v| v.as_str()) == Some(id) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn extract_ids(v: &Value) -> std::collections::HashSet<String> {
    use std::collections::HashSet;
    let mut out = HashSet::new();
    if let Some(arr) = v.as_array() {
        for m in arr {
            if let Some(id) = m.get("id").and_then(|x| x.as_str()) {
                out.insert(id.to_string());
            }
        }
        return out;
    }
    if let Some(arr) = v.get("data").and_then(|x| x.as_array()) {
        for m in arr {
            if let Some(id) = m.get("id").and_then(|x| x.as_str()) {
                out.insert(id.to_string());
            }
        }
    }
    out
}
