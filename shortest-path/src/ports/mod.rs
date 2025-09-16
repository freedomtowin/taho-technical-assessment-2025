pub mod inbound;
pub mod server_config;

use crate::domain::{ShortestPathRepo, ShortestPathService};
pub use inbound::AxumServer;
pub use server_config::HttpServerConfig;


/// HTTP Server wrapper that contains AxumServer
#[derive(Debug)]
pub struct HttpServer<R>
where
    R: ShortestPathRepo,
{
    axum_server: AxumServer<R>,
}

impl<R> HttpServer<R>
where
    R: ShortestPathRepo,
{
    /// Create a new HttpServer with the given service and configuration
    pub fn new(service: ShortestPathService<R>, config: HttpServerConfig) -> Self {
        Self {
            axum_server: AxumServer::new(service, config),
        }
    }

    /// Create a new HttpServer with default configuration
    pub fn with_default_config(service: ShortestPathService<R>) -> Self {
        Self {
            axum_server: AxumServer::with_default_config(service),
        }
    }

    /// Start the HTTP server
    // I decided to use anyhow::Result because, if it fails, we can just propagate the error messages. No need to pass complex Error variants.
    pub async fn start(&self) -> anyhow::Result<()> {
        self.axum_server.start().await
    }
}