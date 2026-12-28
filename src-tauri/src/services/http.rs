use serde_json::Value;
use std::time::Duration;

pub const APP_UA: &str = "Moss/0.1.0 (+https://github.com/er1-cc/moss)";

pub fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .user_agent(APP_UA)
        .timeout_connect(Duration::from_secs(5))
        .timeout(Duration::from_secs(14))
        .build()
}

pub fn error_text(e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(code, _) => format!("HTTP {}", code),
        ureq::Error::Transport(t) => t.to_string(),
    }
}

pub fn get_json(agent: &ureq::Agent, url: &str, headers: &[(&str, &str)]) -> Result<Value, String> {
    let mut req = agent.get(url);
    for (k, v) in headers {
        req = req.set(k, v);
    }
    let resp = req.call().map_err(error_text)?;
    resp.into_json::<Value>().map_err(|e| format!("Bad JSON: {}", e))
}
