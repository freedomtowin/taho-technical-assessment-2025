use taho_shortest_path_api::{
    ShortestPathPayload, 
    GoodLpSolver, 
    ShortestPathService,
    GoodLpResult
};
use std::fs::read;
use std::path::PathBuf;
use anyhow::{Context, Result};

fn load_data_file(file_path: &PathBuf) -> Result<Vec<u8>> {
    let bytes = read(file_path)
        .with_context(|| format!("read file {}", file_path.display()))?;
    Ok(bytes)
}

#[tokio::test]
async fn test_shortest_path_computation() -> Result<()> {
    // Test data - same as main.rs
    let graph_path = PathBuf::from("tests/data/graph.json");
    let graph_bytes = load_data_file(&graph_path).expect("file loaded");

    let query_path = PathBuf::from("tests/data/query.json");
    let query_bytes = load_data_file(&query_path).expect("file loaded");

    let graph_value: serde_json::Value = serde_json::from_slice(&graph_bytes)?;
    let query_value: serde_json::Value = serde_json::from_slice(&query_bytes)?;
    
    // Parse payload
    let payload = ShortestPathPayload::from_values(graph_value, query_value)?;

    // Create the solver (repository layer)
    let solver = GoodLpSolver::new();
    
    // Create the service with the solver
    let service = ShortestPathService::new(solver);
    
    // Use the service to get the shortest path
    let result = service.get_shortest_path(payload).await?;

    // Expected result
    let expected_total_distance = 13431.0;
    let expected_path = vec!["Honolulu", "San Francisco", "Boston", "Heathrow London"];
    
    // Validate result
    assert_eq!(result.total_distance, expected_total_distance);
    assert_eq!(result.ordered_path, expected_path);
    
    // Validate edges
    assert_eq!(result.edges.len(), 3);
    
    // First edge: Honolulu -> San Francisco (3852)
    assert_eq!(result.edges[0].from, "Honolulu");
    assert_eq!(result.edges[0].to, "San Francisco");
    assert_eq!(result.edges[0].distance, 3852);
    
    // Second edge: San Francisco -> Boston (4335)
    assert_eq!(result.edges[1].from, "San Francisco");
    assert_eq!(result.edges[1].to, "Boston");
    assert_eq!(result.edges[1].distance, 4335);
    
    // Third edge: Boston -> Heathrow London (5244)
    assert_eq!(result.edges[2].from, "Boston");
    assert_eq!(result.edges[2].to, "Heathrow London");
    assert_eq!(result.edges[2].distance, 5244);

    println!("Test passed! Result: {:?}", result);
    
    Ok(())
}

#[tokio::test]
async fn test_shortest_path_full_result_match() -> Result<()> {
    // Test data
    let graph_path = PathBuf::from("tests/data/graph.json");
    let graph_bytes = load_data_file(&graph_path).expect("file loaded");

    let query_path = PathBuf::from("tests/data/query.json");
    let query_bytes = load_data_file(&query_path).expect("file loaded");

    let graph_value: serde_json::Value = serde_json::from_slice(&graph_bytes)?;
    let query_value: serde_json::Value = serde_json::from_slice(&query_bytes)?;
    
    // Parse payload and solve
    let payload = ShortestPathPayload::from_values(graph_value, query_value)?;
    let solver = GoodLpSolver::new();
    let service = ShortestPathService::new(solver);
    let result = service.get_shortest_path(payload).await?;

    // Create expected result for comparison
    use taho_shortest_path_api::adapters::solver::PathEdge;
    let expected = GoodLpResult {
        total_distance: 13431.0,
        ordered_path: vec![
            "Honolulu".to_string(), 
            "San Francisco".to_string(), 
            "Boston".to_string(), 
            "Heathrow London".to_string()
        ],
        edges: vec![
            PathEdge { 
                from: "Honolulu".to_string(), 
                to: "San Francisco".to_string(), 
                distance: 3852 
            },
            PathEdge { 
                from: "San Francisco".to_string(), 
                to: "Boston".to_string(), 
                distance: 4335 
            },
            PathEdge { 
                from: "Boston".to_string(), 
                to: "Heathrow London".to_string(), 
                distance: 5244 
            }
        ]
    };

    // Compare the full result
    assert_eq!(result.total_distance, expected.total_distance);
    assert_eq!(result.ordered_path, expected.ordered_path);
    assert_eq!(result.edges.len(), expected.edges.len());
    
    for (actual_edge, expected_edge) in result.edges.iter().zip(expected.edges.iter()) {
        assert_eq!(actual_edge.from, expected_edge.from);
        assert_eq!(actual_edge.to, expected_edge.to);
        assert_eq!(actual_edge.distance, expected_edge.distance);
    }

    println!("Full result match test passed!");
    
    Ok(())
}