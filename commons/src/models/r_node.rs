use serde::{Deserialize, Serialize};
use crate::models::r_edge::Edge;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RNode{
    /// Comma separated nested nodes
    pub target: Option<String>,
    pub r#type: Option<String>,
    pub id: Option<String>
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RNodes {
    pub weight: i32,
    /// Regular expression to match entity and consume it
    pub regexp: String,
    pub nodes: Vec<RNode>,
    pub edges: Option<Vec<Edge>>,
}
