use serde::Deserialize;
use thiserror::Error;
use std::future::Future;
use std::collections::{HashMap, HashSet};

use crate::adapters::solver::{GoodLpResult, GoodLpError};
use crate::adapters::distance::haversine_distance_km;
pub mod graph;
pub use graph::{
    GraphNodeData,
    GraphEdgeData,
    GraphRouteData
};

#[derive(Error, Debug)]
pub enum ShortestPathPayloadError {
    #[error("Failed to parse route data from JSON")]
    RoutePathParseError(#[from] serde_json::Error),
    
    #[error("No routes provided")]
    NoRoutesProvided,

    #[error("Failed to parse query data from JSON")]
    QueryParseError(#[source] serde_json::Error),
    
    #[error("Failed to parse nodes data from JSON")]
    NodesParseError(#[source] serde_json::Error),
    
    #[error("Failed to parse edges data from JSON")]
    EdgesParseError(#[source] serde_json::Error),
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
pub struct ShortestPathQueryData {
    pub origin: String,
    pub destination: String,
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
pub struct ShortestPathPayload {
    pub query: ShortestPathQueryData,
    pub routes: Vec<GraphRouteData>,
}

impl ShortestPathPayload {
    /// Create payload from JSON bytes (for file loading)
    pub fn from_bytes(graph_bytes: Vec<u8>, query_bytes: Vec<u8>) -> Result<Self, ShortestPathPayloadError> {
        let routes: Vec<GraphRouteData> = serde_json::from_slice(&graph_bytes)
            .map_err(ShortestPathPayloadError::RoutePathParseError)?;
        
        let query: ShortestPathQueryData = serde_json::from_slice(&query_bytes)
            .map_err(ShortestPathPayloadError::QueryParseError)?;
        
        Self::new(routes, query)
    }

    /// Create payload directly from data structures (for HTTP API)
    pub fn new(routes: Vec<GraphRouteData>, query: ShortestPathQueryData) -> Result<Self, ShortestPathPayloadError> {
        // Add validation logic here
        if routes.is_empty() {
            return Err(ShortestPathPayloadError::NoRoutesProvided);
        }

        // Could add more validation:
        // - Check for duplicate routes
        // - Validate distance values
        // - Ensure origin/destination exist in routes
        
        Ok(ShortestPathPayload { 
            query,
            routes 
        })
    }

    /// Create payload from JSON Values (for tests)
    pub fn from_values(graph_value: serde_json::Value, query_value: serde_json::Value) -> Result<Self, ShortestPathPayloadError> {
        let routes: Vec<GraphRouteData> = serde_json::from_value(graph_value)
            .map_err(ShortestPathPayloadError::RoutePathParseError)?;
        
        let query: ShortestPathQueryData = serde_json::from_value(query_value)
            .map_err(ShortestPathPayloadError::QueryParseError)?;
        
        Self::new(routes, query)
    }

    /// Create payload from graph structures (nodes and edges) with distance calculation
    pub fn from_edge_data(
        nodes: Vec<GraphNodeData>, 
        edges: Vec<GraphEdgeData>, 
        query: ShortestPathQueryData
    ) -> Result<Self, ShortestPathPayloadError> {
        // Parse JSON values into structures
        // let nodes: Vec<GraphNodeData> = serde_json::from_value(nodes_value)
        //     .map_err(ShortestPathPayloadError::NodesParseError)?;
            
        // let edges: Vec<GraphEdgeData> = serde_json::from_value(edges_value)
        //     .map_err(ShortestPathPayloadError::EdgesParseError)?;

        // Create a node position lookup
        let node_positions: HashMap<String, [f64; 2]> = nodes
            .into_iter()
            .map(|node| (node.location, node.position))
            .collect();

        // Convert edges to routes with calculated distances
        let mut routes = Vec::new();
        for edge in edges {
            // Get positions for source and destination (safe to unwrap since data is validated)
            let source_pos = node_positions.get(&edge.source)
                .expect("Source node should exist after validation");
            let dest_pos = node_positions.get(&edge.destination)
                .expect("Destination node should exist after validation");

            // Calculate haversine distance (assuming positions are [lat, lon])
            let distance = haversine_distance_km(
                source_pos[0], // source latitude
                source_pos[1], // source longitude
                dest_pos[0],   // destination latitude
                dest_pos[1]    // destination longitude
            ) as i32;

            routes.push(GraphRouteData {
                source: edge.source,
                destination: edge.destination,
                distance,
            });
        }

        Self::new(routes, query)
    }
}

/// Repository trait for shortest path computation (port)
pub trait ShortestPathRepo: Clone + Send + Sync + 'static {
    /// Compute the shortest path for the given payload.
    fn get_shortest_path(
        &self,
        req: ShortestPathPayload,
    ) -> impl Future<Output = Result<GoodLpResult, GoodLpError>> + Send;
}


/// Service layer for shortest path operations (application use case)
#[derive(Debug, Clone)]
pub struct ShortestPathService<R>
where
    R: ShortestPathRepo,
{
    repo: R,
}

impl<R> ShortestPathService<R>
where
    R: ShortestPathRepo,
{
    /// Create a new ShortestPathService with the given repository
    pub fn new(repo: R) -> Self {
        Self { repo }
    }

    /// Get the shortest path using the repository
    pub async fn get_shortest_path(&self, req: ShortestPathPayload) -> Result<GoodLpResult, GoodLpError> {
        self.repo.get_shortest_path(req).await
    }
}