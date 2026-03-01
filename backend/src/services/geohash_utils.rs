use geohash::{encode, neighbors, Coord};

/// Encode lat/lng to geohash and return the cell plus all 8 neighbors
pub fn get_cell_and_neighbors(lat: f64, lng: f64, precision: usize) -> Vec<String> {
    let cell = encode(Coord { x: lng, y: lat }, precision).unwrap_or_default();
    let mut result = vec![cell.clone()];

    if let Ok(nbrs) = neighbors(&cell) {
        result.extend([
            nbrs.n, nbrs.ne, nbrs.e, nbrs.se, nbrs.s, nbrs.sw, nbrs.w, nbrs.nw,
        ]);
    }

    result
}

/// Haversine distance in meters between two GPS coordinates
pub fn haversine_meters(lat1: f64, lng1: f64, lat2: f64, lng2: f64) -> f64 {
    const R: f64 = 6_371_000.0; // Earth radius in meters

    let d_lat = (lat2 - lat1).to_radians();
    let d_lng = (lng2 - lng1).to_radians();

    let a = (d_lat / 2.0).sin().powi(2)
        + lat1.to_radians().cos() * lat2.to_radians().cos() * (d_lng / 2.0).sin().powi(2);

    let c = 2.0 * a.sqrt().asin();

    R * c
}
