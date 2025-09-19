# Post Downloader

This is a simple Rust CLI tool to download posts from a JSON endpoint and save each post as a separate file in a specified output directory.

## Usage

By default, it downloads posts from [JSONPlaceholder](https://jsonplaceholder.typicode.com/), a free online REST API for testing and prototyping.

Each post is saved as a JSON file named after its `id` field in the output directory.

### Example

```sh
cargo run --release
```

This will download posts from `https://jsonplaceholder.typicode.com/posts` and save them in the `posts` directory.
