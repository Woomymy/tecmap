#![allow(clippy::option_if_let_else)]

use serde::Serialize;
use utoipa::ToSchema;

/// Geometry of a geojson point
#[derive(Serialize, ToSchema)]
pub struct PointGeometry {
    #[schema(example = "Point")]
    pub r#type: &'static str,
    /// [Longitute, Latitude]
    #[schema(example = json!([5.3, 50.1]))]
    pub coordinates: (f64, f64),
}

impl From<(f64, f64)> for PointGeometry {
    fn from(coordinates: (f64, f64)) -> Self {
        Self {
            r#type: "Point",
            coordinates,
        }
    }
}

/// Geometry of a geojson linestring
#[derive(Serialize, ToSchema)]
pub struct LineStringGeometry {
    #[schema(example = "LineString")]
    pub r#type: &'static str,
    /// [Longitude, Latitude]
    #[schema(example = json!([[5.3, 50.1], [5.300_001, 50.10001]]))]
    pub coordinates: Vec<(f64, f64)>,
}

impl From<Vec<(f64, f64)>> for LineStringGeometry {
    fn from(coordinates: Vec<(f64, f64)>) -> Self {
        Self {
            r#type: "LineString",
            coordinates,
        }
    }
}

/// Single Geojson feature
#[derive(Serialize, ToSchema)]
pub struct GeoJsonFeature<P, G> {
    #[schema(example = "Feature")]
    pub r#type: &'static str,
    pub geometry: G,
    pub properties: P,
}

impl<P, G> GeoJsonFeature<P, G> {
    pub const fn from_geom_props(geom: G, properties: P) -> Self {
        Self {
            r#type: "Feature",
            geometry: geom,
            properties,
        }
    }
}

pub type PointGeoJsonFeature<P> = GeoJsonFeature<P, PointGeometry>;
pub type LineStringGeoJsonFeature<P> = GeoJsonFeature<P, LineStringGeometry>;

/// A `GeoJSON` Feature collection
#[derive(Serialize, ToSchema)]
pub struct GeoJsonFeatureCollection<P, G> {
    #[schema(example = "FeatureCollection")]
    pub r#type: &'static str,
    pub features: Vec<GeoJsonFeature<P, G>>,
}

impl<P, G> From<Vec<GeoJsonFeature<P, G>>> for GeoJsonFeatureCollection<P, G> {
    fn from(features: Vec<GeoJsonFeature<P, G>>) -> Self {
        Self {
            r#type: "FeatureCollection",
            features,
        }
    }
}

pub type PointGeoJsonFeatureCollection<P> = GeoJsonFeatureCollection<P, PointGeometry>;
pub type LineStringGeoJsonFeatureCollection<P> = GeoJsonFeatureCollection<P, LineStringGeometry>;
