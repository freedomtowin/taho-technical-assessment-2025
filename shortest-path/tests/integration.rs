use taho_shortest_path_api::{
    ShortestPathPayload, 
    GraphNodeData, 
    GraphEdgeData, 
    ShortestPathQueryData,
    GraphRouteData,
    GoodLpSolver,
    ShortestPathService
};
use std::fs::read;
use serde_json::json;
use anyhow::Result;

#[tokio::test]
async fn test_shortest_path_with_json_values() -> Result<()> {
    // Test data as JSON Values (no file I/O needed)
    let graph_value = json!([
        {"source": "Honolulu", "destination": "Chicago", "distance": 105},
        {"source": "Honolulu", "destination": "San Francisco", "distance": 75},
        {"source": "Honolulu", "destination": "Los Angeles", "distance": 68},
        {"source": "Chicago", "destination": "Boston", "distance": 45},
        {"source": "Chicago", "destination": "New York", "distance": 56},
        {"source": "San Francisco", "destination": "Boston", "distance": 71},
        {"source": "San Francisco", "destination": "New York", "distance": 48},
        {"source": "San Francisco", "destination": "Atlanta", "distance": 63},
        {"source": "Los Angeles", "destination": "New York", "distance": 44},
        {"source": "Los Angeles", "destination": "Atlanta", "distance": 57},
        {"source": "Boston", "destination": "Heathrow London", "distance": 88},
        {"source": "New York", "destination": "Heathrow London", "distance": 65},
        {"source": "Atlanta", "destination": "Heathrow London", "distance": 76}
    ]);

    let query_value = json!({
        "origin": "Honolulu",
        "destination": "Heathrow London"
    });

    // Create payload from JSON values
    let payload = ShortestPathPayload::from_values(graph_value, query_value)?;

    // Create the solver and service
    let solver = GoodLpSolver::new();
    let service = ShortestPathService::new(solver);
    
    // Get shortest path
    let result = service.get_shortest_path(payload).await?;

    // Validate expected result
    assert_eq!(result.total_distance, 177.0);
    assert_eq!(result.ordered_path, vec!["Honolulu", "Los Angeles", "New York", "Heathrow London"]);
    assert_eq!(result.edges.len(), 3);

    println!("Test passed! Result: {:?}", result);
    Ok(())
}


#[tokio::test]
async fn test_payload_validation() -> Result<()> {
    // Test empty routes validation
    let empty_graph = json!([]);
    let query_value = json!({"origin": "A", "destination": "B"});
    
    let result = ShortestPathPayload::from_values(empty_graph, query_value);
    assert!(result.is_err(), "Should fail with empty routes");

    println!("Validation test passed!");
    Ok(())
}