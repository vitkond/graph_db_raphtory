use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Error;
use anyhow::Result;
use dotenvy::dotenv;
use raphtory::db::api::view::MaterializedGraph;
use raphtory::prelude::GraphViewOps;
use raphtory_graphql::RaphtoryServer;
use tokio::sync::RwLock;
use tokio::time::sleep;
use tracing::{info, warn};
use tracing_subscriber::fmt::format::PrettyFields;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

use chrono::Utc;
use config::models::parse_cfg::ParseCfg;
use storage::store::internal_store::Storage;

use crate::persistence::write_env_var;
use crate::processors::payloads_processor::process_payloads_task;

mod env;
mod persistence;
mod processors;

static ENTITY_LIMIT: u64 = 200;

#[tokio::main(flavor = "multi_thread", worker_threads = 10)]
#[tracing::instrument]
async fn main() -> Result<(), Error> {
    dotenv().expect(".env file not found");
    if !env::any_set() {
        info!("{}", env::gen_help());
        std::process::exit(1);
    };
    env::assert_env_vars();


    tracing_subscriber::registry()
        .with(tracing_error::ErrorLayer::new(PrettyFields::new()))
        .with(tracing_subscriber::fmt::layer().pretty())
        .with(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let default_data_dir: PathBuf = [env!("CARGO_MANIFEST_DIR"), "data"].iter().collect();

    let current_dir = std::env::current_dir().expect("Failed to get current directory");
    let env_file_path = current_dir.join(".env");

    let date = Utc::now().to_string();
    info!("Starting to process payloads from {}", date);

    let cfgs = ParseCfg::load(env::config_path());

    let store = if !default_data_dir.exists() {
        //First run
        fs::create_dir_all(default_data_dir.clone())?;
        info!("Directory created: {}", default_data_dir.clone().display());
        let store = Arc::new(RwLock::new(Storage::new()));
        process_payloads_task(store.clone(), cfgs.clone(), None).await;
        fs::copy(env::config_path(), env::config_path() + ".bak")?;
        write_env_var("latest_sync_date", &*Utc::now().to_string(), env_file_path.clone().as_path())?;
        store.clone()
    } else {
        let store =
            persistence::load_from_path(default_data_dir.to_str().unwrap()).unwrap_or_else(|e| {
                warn!("Error loading from path: {}", e);
                Storage::new()
            });
        let store = Arc::new(RwLock::new(store));
        dotenv().expect(".env file not found");
        info!("Loading from path: {}", default_data_dir.display());
        let option_date_str = std::env::var("latest_sync_date").ok();
        process_payloads_task(store.clone(), cfgs.clone(), option_date_str).await;
        fs::copy(env::config_path(), env::config_path() + ".bak")?;
        store
    };

    let store_clone = store.clone();
    tokio::spawn(async move {
        loop {
            let date = Utc::now().to_string();
            sleep(Duration::from_secs(60)).await;
            info!("Starting to process payloads from {}", date);
            process_payloads_task(store_clone.clone(), cfgs.clone(), Some(date.clone())).await;
            if let Err(e) = write_env_var("latest_sync_date", &*date, env_file_path.clone().as_path()){
                warn!("Error writing sync date to file: {}", e);
            };
        }
    });

    let date = Utc::now().to_string();
    info!("Finished processing payloads at {}", date);

    let graphs: HashMap<String, MaterializedGraph> = store
        .clone()
        .read()
        .await
        .store
        .iter()
        .map(|(k, v)| (k.clone(), v.materialize().unwrap()))
        .collect();

    let server = RaphtoryServer::from_map(graphs);
    let handler = server.start_with_port(env::port(), &*env::log_level(), true, false).await;
    sleep(Duration::from_secs(1)).await;
    info!(
        "calling start at time {} on port {}",
        Utc::now(),
        env::port()
    );
    handler.wait().await.unwrap();

    Ok(())
}
