// Download percentages should not be precise
#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::cast_precision_loss)]
use futures_util::StreamExt;
use sloggrs::info;
use std::path;
use tokio::{
    fs,
    io::{AsyncSeekExt, AsyncWriteExt},
};

use crate::utils::error::ProvisionError;

pub const GTFS_ZIP_URL: &str =
    "https://github.com/Woomymy/tec-gtfs-enhancer/releases/download/latest/tec-gtfs-enhanced.zip";

pub async fn download_gtfs_zip_from_gh() -> Result<fs::File, ProvisionError> {
    let output_path = path::Path::new("TEC-GTFS.zip");

    info!("Downloading GTFS from {}", GTFS_ZIP_URL);

    if output_path.exists() {
        info!("Found old GTFS... Deleting");
        fs::remove_file(output_path).await?;
        info!("Deleted file");
    }

    let mut destination = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(output_path)
        .await?;

    let response = reqwest::get(GTFS_ZIP_URL).await?;
    let file_size = response.content_length().unwrap_or(0) as usize;

    let mut stream = response.bytes_stream();
    let mut downloaded: usize = 0;

    while let Some(chunk_result) = stream.next().await {
        let chunk = chunk_result?;
        destination.write_all(&chunk).await?;

        downloaded += chunk.len();
        print!(
            "\rProgress: {:.2}%",
            (downloaded as f64 / file_size as f64) * 100.0
        );
    }
    destination.seek(std::io::SeekFrom::Start(0)).await?;
    println!("\r");

    info!("Downloaded TEC-GTFS.zip");
    Ok(destination)
}
