// Domain layer - core business logic and entities
pub mod domain;

// Infrastructure layer - external adapters
pub mod adapters;

// Inbound adapters - HTTP, CLI, etc.
pub mod ports;

// Re-export public API for easy access
pub use domain::{
    ShortestPathRepo, 
    ShortestPathPayload, 
    ShortestPathQueryData, 
    GraphRouteData, 
    ShortestPathPayloadError,
    ShortestPathService,
    // Should I be consistent with names here? i.e. ShortestPath?
    // Or perhaps this is un-needlessly consistent
    graph::{GraphNodeData, GraphEdgeData}
};

pub use adapters::solver::{
    GoodLpModel, 
    GoodLpSolver,
    GoodLpError, 
    GoodLpCreateError, 
    GoodLpSolveError, 
    GoodLpResult
};

pub use ports::{HttpServer, HttpServerConfig};