
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone, PartialEq)]
pub struct GraphEdgeData {
    pub source: String,
    pub destination: String
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
pub struct GraphNodeData {
    pub location: String,
    pub position: [f64; 2]
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
pub struct GraphRouteData {
    pub source: String,
    pub destination: String,
    pub distance: i32,
}
