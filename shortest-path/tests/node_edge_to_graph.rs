use std::fs::read;
use std::path::PathBuf;
use taho_shortest_path_api::{
    ShortestPathPayload, 
    GraphNodeData, 
    GraphEdgeData, 
    ShortestPathQueryData,
    GraphRouteData,
    GoodLpSolver,
    ShortestPathService
};

fn load_test_data() -> (Vec<GraphNodeData>, Vec<GraphEdgeData>, ShortestPathQueryData) {
    let nodes_bytes = read("tests/data/nodes.json").expect("nodes file loaded");
    let edges_bytes = read("tests/data/edges.json").expect("edges file loaded");
    let query_bytes = read("tests/data/query.json").expect("query file loaded");

    let nodes: Vec<GraphNodeData> = serde_json::from_slice(&nodes_bytes).expect("nodes parsed");
    let edges: Vec<GraphEdgeData> = serde_json::from_slice(&edges_bytes).expect("edges parsed");
    let query: ShortestPathQueryData = serde_json::from_slice(&query_bytes).expect("query parsed");

    (nodes, edges, query)
}

// Some potentially redundant tests for `from_edge_data` 
// 1) check roughly correct haversine distance from nodes and edges
// 2) check number of routes equals number of edges


#[test]
fn test_from_edge_data_missing_nodes_error() {
    // Create edges that reference nodes not in the nodes list
    let nodes = vec![
        GraphNodeData {
            location: "A".to_string(),
            position: [0.0, 0.0],
        }
    ];
    
    let edges = vec![
        GraphEdgeData {
            source: "A".to_string(),
            destination: "B".to_string(), // B doesn't exist in nodes
        }
    ];
    
    let query = ShortestPathQueryData {
        origin: "A".to_string(),
        destination: "B".to_string(),
    };
    
    // This should panic when trying to find node B
    let result = std::panic::catch_unwind(|| {
        ShortestPathPayload::from_edge_data(nodes, edges, query)
    });
    
    assert!(result.is_err(), "Should panic when node doesn't exist");
}

// This test is to make sure that my distance calculations in the test data are consistent
// With the node-edge distance calcs
#[test]
fn test_calculated_distances_match_graph_json() {
    let (nodes, edges, query) = load_test_data();
    
    // Load graph.json for comparison
    let graph_bytes = read("tests/data/graph.json").expect("graph file loaded");
    let graph_routes: Vec<GraphRouteData> = serde_json::from_slice(&graph_bytes)
        .expect("graph routes parsed");
    
    // Create payload using from_edge_data (calculates haversine distances)
    let calculated_payload = ShortestPathPayload::from_edge_data(nodes, edges, query)
        .expect("payload created successfully");
    
    println!("{:?}", calculated_payload);

    // Compare distances for each route
    for graph_route in &graph_routes {
        let calculated_route = calculated_payload.routes.iter()
            .find(|r| r.source == graph_route.source && r.destination == graph_route.destination)
            .expect(&format!("Route {} -> {} should exist in calculated routes", 
                graph_route.source, graph_route.destination));
        
        // Allow for small differences due to rounding and precision
        let diff = (calculated_route.distance - graph_route.distance).abs();
        let tolerance = std::cmp::max(graph_route.distance / 20, 1); // 5% tolerance or 1km minimum
        
        assert!(diff <= tolerance, 
            "Distance mismatch for route {} -> {}: graph.json={}, calculated={}, diff={}",
            graph_route.source, graph_route.destination, 
            graph_route.distance, calculated_route.distance, diff);
    }
}