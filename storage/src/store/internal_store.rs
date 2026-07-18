use std::collections::HashMap;

use anyhow::Result;
use raphtory::prelude::*;
use serde_json::Value;
use tracing::{debug, error};

use commons::extract_target;
use commons::models::{GraphType, r_edge::REdge, r_node::RNodes};
use commons::models::r_edge::DistEdge;

use crate::dto::q_payload::RPayload;

#[derive(Debug)]
pub struct Storage {
    pub store: HashMap<String, Graph>,
}

impl Storage {
    pub fn new() -> Storage {
        let store = HashMap::new();
        Storage { store }
    }
    pub async fn store(&mut self, key: String, secret: String) -> Graph {
        let key = hex::encode(format!("{}{}", key, secret));
        debug!("Key: {}", key);
        match self.store.get(&key) {
            Some(graph) => graph.clone(),
            None => {
                let graph = Graph::new();
                self.store.insert(key.clone(), graph.clone());
                graph.clone()
            }
        }
    }

    pub async fn store_with_key(&mut self, key: String) -> Graph {
        debug!("Key: {}", key);
        match self.store.get(&key) {
            Some(graph) => graph.clone(),
            None => {
                let graph = Graph::new();
                self.store.insert(key.clone(), graph.clone());
                graph.clone()
            }
        }
    }

    pub fn payload_to_iterable(payload: String) -> HashMap<String, String> {
        let map: HashMap<String, Value> = serde_json::from_str(&payload).unwrap();
        map.iter()
            .map(|(k, v)| (k.clone(), v.clone().to_string()))
            .collect()
    }

    pub async fn handle_node(&mut self, data: RPayload, cfg: RNodes, secret: String) -> Result<()> {
        let weight = cfg.weight.clone() as i64;
        let store = self.store(data.key.clone(), secret.clone()).await;

        // Processing nodes
        for node in cfg.nodes {
            let payload = match node.target {
                None => data.payload.clone(),
                Some(t) => {
                    let payload = serde_json::from_str(&data.payload.clone()).unwrap();
                    extract_target(t, payload).unwrap()
                }
            };
            let payload = Self::payload_to_iterable(payload);
            let id = match node.id {
                None => {
                    data.id.clone()
                }
                Some(id) => payload.get(&id).map(|v| v.replace("\"", "").clone()).unwrap_or_default()
            };
            let r#type: String = match node.r#type {
                None => data.r#type.clone(),
                Some(t) => t,
            };
            debug!("[Adding node] with type: {}, id: {}", r#type, id);
            store
                .add_node(
                    weight,
                    id,
                    payload,
                    Some(&r#type),
                )
                .unwrap();
        }

        // Processing edges
        let key = data.key.clone();
        let key = hex::encode(format!("{}{}", key, secret));
        debug!("Key: {}, edge {}", key, cfg.regexp);
        let primary_payload = data.payload.clone();
        let primary_payload = Self::payload_to_iterable(primary_payload);
        let edges = cfg.edges.unwrap_or_default();
        for edge in edges {
            let payload = match edge.target {
                None => data.payload.clone(),
                Some(t) => {
                    let payload = serde_json::from_str(&data.payload.clone()).unwrap();
                    extract_target(t, payload).unwrap()
                }
            };
            let payload = Self::payload_to_iterable(payload);
            let is_primary = edge.src.primary.unwrap_or(false);
            let src_payload = if is_primary{
                primary_payload.clone()
            } else {
                payload.clone()
            };
            let src = self
                .find_by(key.clone(), &src_payload, edge.src.clone())
                .await
                .unwrap_or_default();
            let is_primary = edge.dst.primary.unwrap_or(false);
            let dst_payload = if is_primary{
                primary_payload.clone()
            } else {
                payload.clone()
            };
            let dst = self
                .find_by(key.clone(), &dst_payload, edge.dst.clone())
                .await
                .unwrap_or_default();
            let weight = edge.weight;
            let payload = if edge.should_add_properties.unwrap_or(false) {
                payload.clone()
            } else {
                HashMap::new()
            };
            self.store_with_key(key.clone()).await.add_edge(
                weight as i64,
                src,
                dst,
                payload.clone(),
                Some(&edge.name),
            )?;
        }
        Ok(())
    }

    async fn find_by(
        &mut self,
        key: String,
        payload: &HashMap<String, String>,
        src: DistEdge,
    ) -> Option<String> {
        match src.target.as_str() {
            "self" => payload
                .get(&src.field)
                .map(|v| v.to_string().replace("\"", "").replace("null", ""))
                .map(|v| if v.is_empty() { None } else { Some(v) })
                .flatten(),
            _ => {

                let node_id = payload
                    .get(&src.target)
                    .map(|v| v.to_string().replace("\"", "").replace("null", ""))
                    .map(|v| if v.is_empty() { None } else { Some(v) })
                    .flatten()
                    .unwrap_or_default();
                self.store_with_key(key.clone())
                    .await
                    .node(node_id.clone())
                    .map(|node| {
                        node.properties()
                            .get(&src.field)
                            .map(|v| {
                                v.to_string().replace("\"", "").replace("null", "")
                            })
                    })
                    .flatten()
            }
        }
    }

    pub async fn handle_edge(
        &mut self,
        data: RPayload,
        edge_cfg: REdge,
        secret: String,
    ) -> Result<()> {
        let key = data.key.clone();
        let key = hex::encode(format!("{}{}", key, secret));
        debug!("Key: {}, edge {}", key, edge_cfg.regexp);
        let primary_payload = data.payload.clone();
        let primary_payload = Self::payload_to_iterable(primary_payload);
        for edge in edge_cfg.edges {
            if edge.name == "charge-payment_methods" {
                debug!("Edge: {:?}", edge);
            }
            let payload = match edge.target {
                None => data.payload.clone(),
                Some(t) => {
                    let payload = serde_json::from_str(&data.payload.clone()).unwrap();
                    extract_target(t, payload).unwrap()
                }
            };
            let payload = Self::payload_to_iterable(payload);
            let is_primary = edge.src.primary.unwrap_or(false);
            let src_payload = if is_primary{
                primary_payload.clone()
            } else {
                payload.clone()
            };
            let src = self
                .find_by(key.clone(), &src_payload, edge.src.clone())
                .await
                .unwrap_or_default();
            let is_primary = edge.dst.primary.unwrap_or(false);
            let dst_payload = if is_primary{
                primary_payload.clone()
            } else {
                payload.clone()
            };
            let dst = self
                .find_by(key.clone(), &dst_payload, edge.dst.clone())
                .await
                .unwrap_or_default();
            let weight = edge.weight;
            let payload = if edge.should_add_properties.unwrap_or(false) {
                payload.clone()
            } else {
                HashMap::new()
            };
            self.store_with_key(key.clone()).await.add_edge(
                weight as i64,
                src,
                dst,
                payload.clone(),
                Some(&edge.name),
            )?;
        }
        Ok(())
    }

    pub async fn handle_payload(
        &mut self,
        node_type: GraphType,
        data: RPayload,
        node_cfg: Option<RNodes>,
        edge_cfg: Option<REdge>,
        secret: String,
    ) -> Result<()> {
        match node_type {
            GraphType::Node => {
                if let Err(e) = self.handle_node(data, node_cfg.unwrap(), secret).await{
                    error!("Failed to handle node: {}", e);
                };
                Ok(())
            }
            GraphType::Edge => self.handle_edge(data, edge_cfg.unwrap(), secret).await,
        }
    }
}
