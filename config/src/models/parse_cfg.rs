use std::fs;
use std::sync::Arc;

use anyhow::{bail, Result};
use chrono::TimeZone;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use tracing::{debug, error, info};

use commons::models::{GraphType, r_edge::REdge, r_node::RNodes};
use storage::store::internal_store::Storage;

use crate::api::get_bunch_of_data;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaseAuth {
    pub username: String,
    pub password: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParseCfg {
    pub url: String,
    pub edges: Vec<REdge>,
    pub nodes: Vec<RNodes>,
    pub auth: BaseAuth,
}

impl ParseCfg {
    pub fn load(cfg_path: String) -> Vec<Self> {
        info!("Loading configuration from: {}", cfg_path);
        let cfg = fs::read_to_string(cfg_path).unwrap();
        serde_json::from_str(&cfg).unwrap()
    }

    pub async fn process_configuration(
        &self,
        entity_limit: u64,
        store: Arc<RwLock<Storage>>,
        offset: Option<u64>,
        graph_type: GraphType,
        order_of_entity: usize,
        current_time: Option<String>,
    ) -> Result<u64> {
        let current_time = current_time.unwrap_or(
            chrono::Utc
                .with_ymd_and_hms(2000, 1, 1, 1, 11, 1)
                .unwrap()
                .to_string(),
        );
        let mut curr_offset = offset.unwrap_or(0);
        let mut amount = entity_limit;
        let regexp = match graph_type {
            GraphType::Edge => self.edges[order_of_entity].regexp.clone(),
            GraphType::Node => self.nodes[order_of_entity].regexp.clone(),
        };

        let (node, edge) = match graph_type {
            GraphType::Edge => (None, Some(self.edges[order_of_entity.clone()].clone())),
            GraphType::Node => (Some(self.nodes[order_of_entity.clone()].clone()), None),
        };

        info!("Processing payloads with regexp: {}", regexp);
        while amount >= entity_limit {
            let payloads = match get_bunch_of_data(
                self.url.clone(),
                self.auth.username.clone(),
                self.auth.password.clone(),
                entity_limit,
                curr_offset,
                current_time.clone(),
                regexp.clone(),
            )
            .await
            {
                Ok(values) => values,
                Err(err) => {
                    error!("Failed to get payloads: {}", err);
                    bail!("Failed to get payloads")
                }
            };
            curr_offset = curr_offset + payloads.len() as u64;
            amount = payloads.len() as u64;
            debug!(
                "Processing {} payloads with whole amount of {}",
                amount, curr_offset
            );
            let secret = format!(
                "{}{}",
                self.auth.username.clone(),
                self.auth.password.clone()
            );
            for payload in payloads {
                store
                    .clone()
                    .write()
                    .await
                    .handle_payload(
                        graph_type.clone(),
                        payload,
                        node.clone(),
                        edge.clone(),
                        secret.clone(),
                    )
                    .await?;
            }
        }
        debug!("Processed  {} payloads for type {}", curr_offset, regexp);
        Ok(curr_offset)
    }
}
