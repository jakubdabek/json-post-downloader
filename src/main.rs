use clap::Parser;
use std::path::PathBuf;

/// Simple program to download posts from a JSON endpoint
#[derive(Parser, Debug)]
#[command(about)]
struct Args {
    /// Output directory to save posts
    #[arg(short, long, default_value = "posts", value_name = "DIR")]
    output: PathBuf,
}

const ENDPOINT_URL: &str = "https://jsonplaceholder.typicode.com/posts";

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let args = Args::parse();
    post_downloader::download_posts(ENDPOINT_URL, &args.output).await?;
    Ok(())
}
