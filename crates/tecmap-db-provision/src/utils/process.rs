use std::{io::Cursor, path};

use async_zip::{base::read1::seek::ZipArchiveReader, spec::ZipString};
use futures_lite::AsyncReadExt;
use sloggrs::{debug, info};
use tokio::{fs, io::BufReader};
use tokio_util::compat::{FuturesAsyncReadCompatExt, TokioAsyncReadCompatExt};

use crate::utils::{error::ProvisionError, gtfs_model::FeedInfoCsv};

pub async fn unzip_file(zip_file: fs::File) -> Result<(path::PathBuf, String), ProvisionError> {
    let reader = BufReader::new(zip_file).compat();
    let mut archive = ZipArchiveReader::open(reader).await?;

    let feed_info_idx = archive
        .find(b"feed_info.txt")
        .map_err(|_| ProvisionError::GtfsFeed("No feed_info found"))?
        .next();

    if feed_info_idx.is_none() {
        return Err(ProvisionError::GtfsFeed("No feed_info found"));
    }

    let mut feed_info_csv = archive.file(feed_info_idx.unwrap()).await?;
    let mut buf = Vec::new();
    feed_info_csv.read_to_end(&mut buf).await?;

    let mut csv_reader = csv::ReaderBuilder::new()
        .flexible(true)
        .trim(csv::Trim::All)
        .from_reader(Cursor::new(buf));

    let feed_info;
    if let Some(feed_info_result) = csv_reader.deserialize::<FeedInfoCsv>().next() {
        feed_info = feed_info_result?;
    } else {
        return Err(ProvisionError::GtfsFeed("Invalid feed_info"));
    }

    info!("Found feed {}", feed_info.feed_start_date);

    info!("Extracing files...");

    let output_dir = path::PathBuf::from("gtfs-files");

    if output_dir.exists() {
        debug!("Removing old gtfs-files dir");
        fs::remove_dir_all(&output_dir).await?;
    }

    info!("Creating output dir {}", output_dir.to_string_lossy());

    fs::create_dir_all(&output_dir).await?;

    for (idx, cdr) in archive.cdrs().to_vec().into_iter().enumerate() {
        let file_name = match cdr.insecure_file_name.clone() {
            ZipString::UTF8(s) => s,
            _ => {
                return Err(ProvisionError::GtfsFeed("Invalid file names"));
            }
        };
        let file_path = output_dir.join(&file_name);

        info!("Writing {}", &file_name);
        let mut file = fs::OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(file_path)
            .await?;

        let mut zipfile_reader = archive.file(idx).await?.compat();
        tokio::io::copy(&mut zipfile_reader, &mut file).await?;

        info!("Wrote {}", &file_name)
    }

    info!("Finished writing zip");

    Ok((output_dir, feed_info.feed_start_date))
}
