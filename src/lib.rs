use color_eyre::eyre::Context;
use serde::Deserialize;
use serde_json::value::RawValue;
use std::path::Path;
use tokio::fs::File;
use tokio::io::AsyncWriteExt;

pub async fn download_posts(endpoint: &str, output_dir: &Path) -> color_eyre::Result<()> {
    let resp = reqwest::get(endpoint)
        .await
        .wrap_err("Failed to send HTTP request")?
        .text()
        .await
        .wrap_err("Failed to read HTTP response")?;

    // Deserialize posts without extracting all fields.
    let posts: Vec<Box<RawValue>> =
        serde_json::from_str(&resp).wrap_err("Incorrect JSON format")?;

    tokio::fs::create_dir_all(output_dir)
        .await
        .wrap_err("Failed to create output directory")?;

    for post_raw in posts {
        #[derive(Deserialize)]
        struct Post {
            id: u32,
        }

        let post = Post::deserialize(&*post_raw).wrap_err("Incorrect JSON post format")?;

        let file_name = format!("{}.json", post.id);
        let file_path = Path::new(output_dir).join(file_name);
        let mut file = File::create(&file_path)
            .await
            .wrap_err_with(|| format!("Failed to create file {:?}", file_path))?;

        let post_json = serde_json::to_string(&post_raw)?;
        file.write_all(post_json.as_bytes())
            .await
            .wrap_err_with(|| format!("Failed to write JSON to file {:?}", file_path))?;
    }
    Ok(())
}
