use anyhow::bail;
use anyhow::Result;
use serde_json::Value;

pub mod models;

pub fn extract_target(target: String, payload: Value) -> Result<String> {
    let target_array: Vec<&str> = target.split('.').collect();
    let mut res: Value = payload;
    for t in target_array {
        if res.is_array() {
            let mut is_found = false;
            for val in res.as_array().unwrap() {
                if let Some(new_res) = val.get(t) {
                    is_found = true;
                    res = new_res.clone();
                    break;
                }
            }
            if !is_found {
                bail!("Can't find target field: {}", t);
            }
        } else {
            res = res[t].to_owned();
        }
    }
    Ok(res.to_string())
}
