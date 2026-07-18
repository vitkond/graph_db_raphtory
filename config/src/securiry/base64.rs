use base64::{Engine as _, engine::general_purpose};

pub fn basic_auth_encode(usr: &str, pass: &str) -> String {
    let token = general_purpose::STANDARD.encode(format!("{}:{}", usr, pass).as_bytes());
    let res = format!("Basic {}", token);
    res
}
