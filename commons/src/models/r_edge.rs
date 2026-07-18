use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DistEdge {
    /// This is a target for particular entity
    pub target: String,
    /// Field, used as a destination for the src or dist location
    pub field: String,
    pub primary: Option<bool>
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Edge {
    pub name: String,
    pub src: DistEdge,
    pub dst: DistEdge,
    pub weight: i32,
    pub should_add_properties: Option<bool>,
    /// Comma separated nested nodes
    pub target: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct REdge {
    /// Several edges to be processed
    pub edges: Vec<Edge>,
    /// Regular expression to match entity and consume it
    pub regexp: String,
}
