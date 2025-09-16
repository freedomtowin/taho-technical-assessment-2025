use taho_shortest_path_api::adapters::distance::{
    haversine_distance, haversine_distance_km, haversine_distance_mi, DistanceUnit
};

#[test]
fn test_haversine_same_point() {
    let distance = haversine_distance_km(40.7128, -74.0060, 40.7128, -74.0060);
    assert!((distance - 0.0).abs() < 0.001, "Distance between same point should be 0");
}

#[test]
fn test_haversine_new_york_to_london() {
    // New York to London (approximately 5585 km)
    let distance = haversine_distance_km(40.7128, -74.0060, 51.5074, -0.1278);
    assert!((distance - 5585.0).abs() < 50.0, "NYC to London distance should be ~5585 km, got {}", distance);
}

#[test]
fn test_haversine_units() {
    let lat1 = 40.7128;
    let lon1 = -74.0060;
    let lat2 = 51.5074;
    let lon2 = -0.1278;
    
    let km_distance = haversine_distance_km(lat1, lon1, lat2, lon2);
    let mi_distance = haversine_distance_mi(lat1, lon1, lat2, lon2);
    
    // 1 km ≈ 0.621371 miles
    let expected_miles = km_distance * 0.621371;
    assert!((mi_distance - expected_miles).abs() < 1.0, "Unit conversion should be consistent");
}

#[test]
fn test_haversine_general_function() {
    let lat1 = 40.7128;
    let lon1 = -74.0060;
    let lat2 = 51.5074;
    let lon2 = -0.1278;
    
    let km_distance = haversine_distance(lat1, lon1, lat2, lon2, DistanceUnit::Kilometers);
    let mi_distance = haversine_distance(lat1, lon1, lat2, lon2, DistanceUnit::Miles);
    
    let convenience_km = haversine_distance_km(lat1, lon1, lat2, lon2);
    let convenience_mi = haversine_distance_mi(lat1, lon1, lat2, lon2);
    
    assert!((km_distance - convenience_km).abs() < 0.001, "General function should match convenience function for km");
    assert!((mi_distance - convenience_mi).abs() < 0.001, "General function should match convenience function for miles");
}

#[test]
fn test_haversine_short_distance() {
    // Test a short distance within a city (Central Park to Times Square, NYC)
    let central_park_lat = 40.7829;
    let central_park_lon = -73.9654;
    let times_square_lat = 40.7580;
    let times_square_lon = -73.9855;
    
    let distance = haversine_distance_km(central_park_lat, central_park_lon, times_square_lat, times_square_lon);
    
    // Should be approximately 2.8 km
    assert!(distance > 2.0 && distance < 4.0, "Central Park to Times Square should be ~2.8 km, got {}", distance);
}