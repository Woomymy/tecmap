use serde::Deserialize;
use utoipa::IntoParams;

#[derive(Deserialize, Debug, IntoParams)]
pub struct Viewbox {
    pub min_lon: f64,
    pub min_lat: f64,
    pub max_lon: f64,
    pub max_lat: f64,
}

impl Default for Viewbox {
    /// Returns a belgium-sized viewbox
    fn default() -> Self {
        Self {
            min_lon: 2.1,
            min_lat: 49.2,
            max_lon: 6.7,
            max_lat: 51.8,
        }
    }
}

impl Viewbox {
    /// Returns whether this viewbox is fully contained within `other`.
    ///
    /// Reversed bounds are normalized
    #[must_use]
    pub fn fits_in(&self, other: &Self) -> bool {
        // Normalize the bounds (prevent NaN, min > max, ...)
        let Some(other_normal) = other.normalized() else {
            return false;
        };
        let Some(self_normal) = self.normalized() else {
            return false;
        };

        self_normal.min_lat >= other_normal.min_lat
            && self_normal.max_lat <= other_normal.max_lat
            && self_normal.min_lon >= other_normal.min_lon
            && self_normal.max_lon <= other_normal.max_lon
    }

    /// Normalize the viewbox
    ///
    /// Returns None if any value is not fini
    /// Returns Some(Viewbox) with `min_x` < `max_x` otherwise
    #[must_use]
    const fn normalized(&self) -> Option<Self> {
        if !self.min_lat.is_finite()
            || !self.max_lat.is_finite()
            || !self.min_lon.is_finite()
            || !self.max_lon.is_finite()
        {
            return None;
        }

        Some(Self {
            min_lat: self.min_lat.min(self.max_lat),
            max_lat: self.max_lat.max(self.min_lat),
            min_lon: self.min_lon.min(self.max_lon),
            max_lon: self.max_lon.max(self.min_lon),
        })
    }

    /// Returns a belgium-sized viewbox
    #[must_use]
    pub fn belgium() -> Self {
        Self::default()
    }
}
