use std::collections::HashMap;

use anyhow::{bail, Result};
use serde_json::Value;
use tracing::error;

use storage::dto::q_payload::RPayload;

use crate::securiry::base64::basic_auth_encode;

pub async fn get_bunch_of_data(
    base_provider_service_url: String,
    base_auth_user: String,
    base_auth_psw: String,
    limit: u64,
    offset: u64,
    from: String,
    regexp: String,
) -> Result<Vec<RPayload>> {
    let client = reqwest::Client::new();
    let base_auth = basic_auth_encode(&*base_auth_user, &*base_auth_psw);
    let mut params = HashMap::new();
    params.insert("limit", limit.to_string());
    params.insert("offset", offset.to_string());
    params.insert("from", from);
    params.insert("regexp", regexp);
    let res = client
        .get(base_provider_service_url)
        .query(&params)
        .headers({
            let mut headers = reqwest::header::HeaderMap::new();
            headers.insert(
                reqwest::header::CONTENT_TYPE,
                reqwest::header::HeaderValue::from_static("application/json"),
            );
            headers.insert(
                reqwest::header::AUTHORIZATION,
                reqwest::header::HeaderValue::from_str(&*base_auth).unwrap(),
            );
            headers
        })
        .send()
        .await;

    let response_body = match res {
        Ok(r) => {
            let res: Value = match r.json().await {
                Ok(res) => res,
                Err(e) => {
                    error!("Failed to parse response: {}", e);
                    bail!(e);
                }
            };
            res
        }
        Err(err) => {
            error!("{}", err);
            bail!(err)
        }
    };
    let parse_res = serde_json::from_value::<Vec<RPayload>>(response_body);
    match parse_res {
        Ok(payloads) => Ok(payloads),
        Err(e) => {
            error!("Failed to parse response: {}", e);
            bail!(e)
        }
    }
}
