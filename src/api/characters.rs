use crate::api::VeniceClient;
use crate::cache::Cache;
use crate::config::Config;
use anyhow::Result;
use serde_json::Value;

pub async fn characters_refresh(
    client: &VeniceClient,
    cache: &mut Cache,
    cfg: &Config,
    force: bool,
) -> Result<()> {
    let stale = cache.characters_is_stale(cfg.characters_ttl_hours)?;
    if !force && !stale {
        return Ok(());
    }
    let url = client.url("/characters");
    let resp = client
        .execute_with_retry(client.client.get(url))
        .await?
        .error_for_status()?;
    let json: Value = resp.json().await?;
    cache.characters_put(json)?;
    Ok(())
}

pub async fn characters_list(client: &VeniceClient, cache: &mut Cache, cfg: &Config) -> Result<()> {
    if let Err(err) = characters_refresh(client, cache, cfg, false).await {
        eprintln!("characters refresh failed: {err}; using cached data");
    }
    let (fetched_at, json) = cache.characters_get()?;
    println!("Fetched at: {}", fetched_at);
    if let Some(arr) = json.as_array() {
        for c in arr {
            let slug = c.get("slug").and_then(|v| v.as_str()).unwrap_or("-");
            let name = c.get("name").and_then(|v| v.as_str()).unwrap_or("");
            println!("{slug}\t{name}");
        }
    } else if let Some(arr) = json.get("data").and_then(|v| v.as_array()) {
        for c in arr {
            let slug = c.get("slug").and_then(|v| v.as_str()).unwrap_or("-");
            let name = c.get("name").and_then(|v| v.as_str()).unwrap_or("");
            println!("{slug}\t{name}");
        }
    } else {
        println!("{}", serde_json::to_string_pretty(&json)?);
    }
    Ok(())
}

pub async fn characters_get(client: &VeniceClient, slug: &str) -> Result<()> {
    let mut url = reqwest::Url::parse(&client.url("/characters/"))?;
    {
        let mut segments = url
            .path_segments_mut()
            .map_err(|_| anyhow::anyhow!("failed to build character url"))?;
        segments.push(slug);
    }
    let url = url.to_string();
    let resp = client
        .execute_with_retry(client.client.get(url))
        .await?
        .error_for_status()?;
    let json: Value = resp.json().await?;
    println!("{}", serde_json::to_string_pretty(&json)?);
    Ok(())
}
