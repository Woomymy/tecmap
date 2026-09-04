use std::{fs::File, path::PathBuf};

pub fn make_csv_reader(path: PathBuf) -> Result<csv::Reader<File>, csv::Error> {
    let file = File::open(path)?;

    Ok(csv::ReaderBuilder::new()
        .flexible(true)
        .trim(csv::Trim::All)
        .from_reader(file))
}
