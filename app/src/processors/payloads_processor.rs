use std::path::PathBuf;
use std::sync::Arc;

use tokio::sync::RwLock;
use tracing::{error, info};

use commons::models::GraphType;
use config::models::parse_cfg::ParseCfg;
use storage::store::internal_store::Storage;
use crate::env;

pub async fn process_payloads_task(
    store: Arc<RwLock<Storage>>,
    cfgs: Vec<ParseCfg>,
    current_time: Option<String>,
) {
    for cfg in cfgs {
        let store_clone = store.clone();
        let mut time_to_update = current_time.clone();
        if current_time.is_some(){
            let cfgs_old = ParseCfg::load(env::config_path() + ".bak");
            if !(cfgs_old.iter().any(|c| c.url == cfg.url)) {
                time_to_update = None;
            }
        }
        let offset = None;
        let current_time_cloned_edges = time_to_update.clone();
        let current_time_cloned_nodes = time_to_update;
        tokio::spawn(async move {
            for (i, _) in cfg.nodes.clone().iter().enumerate() {
                match cfg
                    .process_configuration(
                        crate::ENTITY_LIMIT.clone(),
                        store_clone.clone(),
                        offset,
                        GraphType::Node,
                        i,
                        current_time_cloned_nodes.clone(),
                    )
                    .await
                {
                    Ok(num) => {
                        info!(
                            "Processed {} payloads for nodes, url=<{}>, type: <{}>",
                            num,
                            cfg.url.clone(),
                            cfg.nodes[i].regexp.clone()
                        );
                    }
                    Err(err) => {
                        panic!("Failed to process payloads: {}", err)
                    }
                }
            }
            for (j, _) in cfg.edges.clone().iter().enumerate() {
                match cfg
                    .process_configuration(
                        crate::ENTITY_LIMIT.clone(),
                        store_clone.clone(),
                        offset,
                        GraphType::Edge,
                        j,
                        current_time_cloned_edges.clone(),
                    )
                    .await
                {
                    Ok(num) => {
                        info!(
                            "Processed {} payloads for edges, url=<{}>, type =<{}>",
                            num,
                            cfg.url.clone(),
                            cfg.edges[j].regexp.clone()
                        );
                    }
                    Err(err) => {
                        panic!("Failed to process payloads: {}", err)
                    }
                }
            }
        })
        .await
        .unwrap();
    }

    let default_data_dir: PathBuf = [env!("CARGO_MANIFEST_DIR"), "data"].iter().collect();

    for graph in store.clone().read().await.store.iter() {
        let graph_file = default_data_dir.clone().join(graph.0.clone());
        info!("Saving graphs to file {}", graph_file.display());
        if let Err(e) = graph.1.save_to_file(graph_file) {
            error!("Error saving graph: {}", e);
        };
    }
}
