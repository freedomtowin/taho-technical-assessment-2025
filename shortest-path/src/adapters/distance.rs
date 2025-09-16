/// Distance calculation utilities for geographic coordinates
use std::f64::consts::PI;

/// Earth's radius in kilometers
const EARTH_RADIUS_KM: f64 = 6371.0;

/// Earth's radius in miles
const EARTH_RADIUS_MI: f64 = 3958.8;

/// Calculate the haversine distance between two points on Earth
/// 
/// # Arguments
/// * `lat1` - Latitude of first point in degrees
/// * `lon1` - Longitude of first point in degrees
/// * `lat2` - Latitude of second point in degrees
/// * `lon2` - Longitude of second point in degrees
/// * `unit` - Distance unit (kilometers or miles)
/// 
/// # Returns
/// Distance between the two points in the specified unit
pub fn haversine_distance(lat1: f64, lon1: f64, lat2: f64, lon2: f64, unit: DistanceUnit) -> f64 {
    // Convert degrees to radians
    let lat1_rad = lat1.to_radians();
    let lon1_rad = lon1.to_radians();
    let lat2_rad = lat2.to_radians();
    let lon2_rad = lon2.to_radians();
    
    // Calculate differences
    let delta_lat = lat2_rad - lat1_rad;
    let delta_lon = lon2_rad - lon1_rad;
    
    // Haversine formula
    let a = (delta_lat / 2.0).sin().powi(2) + 
            lat1_rad.cos() * lat2_rad.cos() * (delta_lon / 2.0).sin().powi(2);
    
    let c = 2.0 * a.sqrt().asin();
    
    // Calculate distance
    let radius = match unit {
        DistanceUnit::Kilometers => EARTH_RADIUS_KM,
        DistanceUnit::Miles => EARTH_RADIUS_MI,
    };
    
    radius * c
}

/// Calculate haversine distance in kilometers (convenience function)
pub fn haversine_distance_km(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    haversine_distance(lat1, lon1, lat2, lon2, DistanceUnit::Kilometers)
}

/// Calculate haversine distance in miles (convenience function)
pub fn haversine_distance_mi(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    haversine_distance(lat1, lon1, lat2, lon2, DistanceUnit::Miles)
}

/// Distance units supported by the haversine function
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DistanceUnit {
    Kilometers,
    Miles,
}