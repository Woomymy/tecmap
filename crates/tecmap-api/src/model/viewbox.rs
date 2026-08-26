use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct Viewbox {
    pub min_lon: f64,
    pub min_lat: f64,
    pub max_lon: f64,
    pub max_lat: f64
}

impl Default for Viewbox {
    /// Returns a belgium-sized viewbox
    fn default() -> Self {
        return Viewbox {
            min_lon: 2.51,
            min_lat: 49.52,
            max_lon: 6.15,
            max_lat: 51.47
        }    
    }
}
