use crate::api::VeniceClient;
use crate::cache::Cache;
use anyhow::Result;
use serde_json::Value;

pub async fn characters_list(client: &VeniceClient, cache: &mut Cache) -> Result<()> {
    let url = client.url("/characters");
    let resp = client.client.get(url).send().await?.error_for_status()?;
    let json: Value = resp.json().await?;
    cache.characters_put(json.clone())?;
    if let Some(arr) = json.as_array() {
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
    let url = client.url(&format!("/characters/{}", slug));
    let resp = client.client.get(url).send().await?.error_for_status()?;
    let json: Value = resp.json().await?;
    println!("{}", serde_json::to_string_pretty(&json)?);
    Ok(())
}
