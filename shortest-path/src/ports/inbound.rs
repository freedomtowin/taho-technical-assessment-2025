use axum::{
    extract::{Json, State},
    http::StatusCode,
    response::Json as ResponseJson,
    routing::post,
    Router,
};
use serde::{Deserialize, Serialize};
use std::{net::SocketAddr, sync::Arc};
use tokio::net::TcpListener;

use crate::domain::{
    ShortestPathPayload,
    GraphRouteData,
    ShortestPathQueryData,
    ShortestPathRepo,
    ShortestPathService,
    GraphNodeData,
    GraphEdgeData};
use crate::adapters::solver::{GoodLpResult, GoodLpError};
use super::server_config::HttpServerConfig;


#[derive(Deserialize)]
struct ShortestPathRequest {
    nodes: Vec<GraphNodeData>,
    edges: Vec<GraphEdgeData>,
    query: ShortestPathQueryData,
}

#[derive(Serialize)]
struct ShortestPathResponse {
    total_distance: Option<f64>,
    ordered_path: Option<Vec<String>>,
    error: Option<String>,
}

impl From<&GoodLpResult> for ShortestPathResponse {
    fn from(result: &GoodLpResult) -> Self {
        Self {
            total_distance: Some(result.total_distance),
            ordered_path: Some(result.ordered_path.clone()),
            error: None,
        }
    }
}

/// Axum-based HTTP server implementation (adapter)
#[derive(Debug)]
pub struct AxumServer<R>
where
    R: ShortestPathRepo,
{
    config: HttpServerConfig,
    service: Arc<ShortestPathService<R>>,
}

impl<R> AxumServer<R>
where
    R: ShortestPathRepo,
{
    /// Create a new AxumServer with the given service and configuration
    pub fn new(service: ShortestPathService<R>, config: HttpServerConfig) -> Self {
        Self {
            config,
            service: Arc::new(service),
        }
    }

    /// Create a new AxumServer with default configuration
    pub fn with_default_config(service: ShortestPathService<R>) -> Self {
        // HttpServerConfig contains a default configuration
        // This might be Axum specific
        Self::new(service, HttpServerConfig::default())
    }

    /// Create the router with all routes
    fn create_router(&self) -> Router {
        // Standard boilerplate
        Router::new()
            .route("/shortest-path", post(shortest_path_handler::<R>))
            .with_state(Arc::clone(&self.service))
    }

    /// Start the Axum server
    pub async fn start(&self) -> anyhow::Result<()> {
        let addr: SocketAddr = format!("{}:{}", self.config.host, self.config.port).parse()?;
        let listener = TcpListener::bind(addr).await?;
        
        println!("Server starting on http://{}", addr);
        
        let app = self.create_router();
        axum::serve(listener, app).await?;
        
        Ok(())
    }
}


/// Handler for shortest path requests
async fn shortest_path_handler<R>(
    State(service): State<Arc<ShortestPathService<R>>>,
    Json(request): Json<ShortestPathRequest>,
) -> Result<ResponseJson<ShortestPathResponse>, StatusCode>
where
    R: ShortestPathRepo,
{

    let nodes = request.nodes;
    let edges = request.edges;
    let query = request.query;

    // Create payload with validation
    let payload = match ShortestPathPayload::from_edge_data(nodes, edges, query) {
        Ok(payload) => payload,
        Err(e) => {
            return Ok(ResponseJson(ShortestPathResponse {
                total_distance: None,
                ordered_path: None,
                error: Some(format!("Invalid payload: {}", e)),
            }));
        }
    };

    // Get shortest path using the service
    match service.get_shortest_path(payload).await {
        Ok(result) => Ok(ResponseJson(ShortestPathResponse::from(&result))),
        Err(e) => Ok(ResponseJson(ShortestPathResponse {
            total_distance: None,
            ordered_path: None,
            error: Some(format!("Computation error: {}", e)),
        })),
    }
}