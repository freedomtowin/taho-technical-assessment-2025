use std::fs::read;
use std::path::PathBuf;
use anyhow::{Context, Result};

use taho_shortest_path_api::{ShortestPathPayload, GoodLpSolver, ShortestPathService, HttpServer, HttpServerConfig, GraphNodeData, GraphEdgeData, ShortestPathQueryData};


pub fn load_data_file(file_path: &PathBuf) -> Result<Vec<u8>> {
    let bytes = read(file_path)
        .with_context(|| format!("read file {}", file_path.display()))?;
    Ok(bytes)
}


#[tokio::main]
async fn main() -> Result<()> {
    // Test data using nodes and edges
    let nodes_path = PathBuf::from("tests/data/nodes.json");
    let nodes_bytes = load_data_file(&nodes_path).expect("file loaded");

    let edges_path = PathBuf::from("tests/data/edges.json");
    let edges_bytes = load_data_file(&edges_path).expect("file loaded");

    let query_path = PathBuf::from("tests/data/query.json");
    let query_bytes = load_data_file(&query_path).expect("file loaded");

    // Parse data
    let nodes: Vec<GraphNodeData> = serde_json::from_slice(&nodes_bytes)?;
    let edges: Vec<GraphEdgeData> = serde_json::from_slice(&edges_bytes)?;
    let query: ShortestPathQueryData = serde_json::from_slice(&query_bytes)?;
    
    // Create payload using from_edge_data with haversine distance calculation
    let payload = ShortestPathPayload::from_edge_data(nodes, edges, query)?;

    // Create the solver (repository layer)
    let solver = GoodLpSolver::new();
    
    // Create the service with the solver
    let service = ShortestPathService::new(solver);
    
    // Run the demo first
    let result = service.get_shortest_path(payload).await?;
    println!("Demo Result: {:?}", result);
    
    // Start HTTP server
    println!("\n Starting HTTP Server...");
    
    let config = HttpServerConfig {
        host: "0.0.0.0".to_string(),
        port: 8080,
    };
    
    let server = HttpServer::new(service, config);
    
    println!(" Server running at http://0.0.0.0:8080");
    println!(" API Endpoint: POST /shortest-path");
    
    server.start().await
}