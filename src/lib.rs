use color_eyre::eyre::Context;
use serde::{Deserialize, Serialize};
use std::path::Path;
use tokio::fs::File;
use tokio::io::AsyncWriteExt;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[serde(deny_unknown_fields)]
struct Post {
    id: u64,
    title: String,
    body: String,
    user_id: u64,
}

pub async fn download_posts(endpoint: &str, output_dir: &Path) -> color_eyre::Result<()> {
    let resp = reqwest::get(endpoint)
        .await
        .wrap_err("Failed to send HTTP request")?
        .text()
        .await
        .wrap_err("Failed to read HTTP response")?;

    // Deserialize posts without extracting all fields.
    let posts: Vec<Post> = serde_json::from_str(&resp).wrap_err("Incorrect JSON format")?;

    tokio::fs::create_dir_all(output_dir)
        .await
        .wrap_err("Failed to create output directory")?;

    for post in posts {
        let file_name = format!("{}.json", post.id);
        let file_path = Path::new(output_dir).join(file_name);
        let mut file = File::create(&file_path)
            .await
            .wrap_err_with(|| format!("Failed to create file {:?}", file_path))?;

        let post_json = serde_json::to_string_pretty(&post)?;
        file.write_all(post_json.as_bytes())
            .await
            .wrap_err_with(|| format!("Failed to write JSON to file {:?}", file_path))?;
    }
    Ok(())
}
