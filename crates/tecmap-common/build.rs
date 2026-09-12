use std::io::Result;

fn main() -> Result<()> {
    prost_build::Config::new()
        .type_attribute(
            ".",
            "#[derive(serde::Serialize, serde::Deserialize, utoipa::ToSchema)]",
        )
        .compile_protos(&["src/gtfs-realtime.proto"], &["src/"])
}
