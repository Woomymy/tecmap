use chrono::NaiveDate;
use serde::Deserialize;
use serde::Deserializer;

pub fn deserialize_ymd<'de, D>(deser: D) -> Result<NaiveDate, D::Error>
where
    D: Deserializer<'de>
{
    let s = String::deserialize(deser)?;
    NaiveDate::parse_from_str(&s, "%Y%m%d")
        .map_err(serde::de::Error::custom)
}

pub fn deserialize_gtfs_time<'de, D>(deser: D) -> Result<i32, D::Error>
where
    D: Deserializer<'de>
{
    let s = String::deserialize(deser)?;
    let parts: Vec<&str> = s.split(':').collect();

    if parts.len() != 3 {
        return Err(
            serde::de::Error::custom("Format de date invalide")
        );
    }

    let hours: i32 = parts[0].parse().map_err(serde::de::Error::custom)?;
    let minutes: i32 = parts[1].parse().map_err(serde::de::Error::custom)?;
    let seconds: i32 = parts[2].parse().map_err(serde::de::Error::custom)?;

    Ok(hours * 3600 + minutes * 60 + seconds)
}

pub fn deserialize_bool_from_gtfs<'de, D>(deser: D) -> Result<bool, D::Error>
where
    D: Deserializer<'de>
{
    let s = String::deserialize(deser)?;
    
    match s.trim() {
        "1" | "true" => Ok(true),
        "0" | "false" => Ok(false),
        _ => Err(
            serde::de::Error::custom(format!("Invalid boolean: {}", s))
        )
    }
}
