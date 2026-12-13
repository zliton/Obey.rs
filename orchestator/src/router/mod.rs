use serde::{Deserialize, Serialize};
use serde_json::Value;

pub mod route;
pub mod utils;

#[derive(Debug, Deserialize, Serialize)]
pub struct RawEnvelope {
    pub id: String,
    pub shard_id: u16,
    pub received_at_ms: u64,
    pub event: DiscordEvent,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct DiscordEvent {
    pub t: String,
    pub d: Value,
}

#[derive(Debug)]
pub struct RoutedCommand<'a> {
    pub subjects: Vec<String>,
    pub action_name: &'a str,
    pub source: &'static str,
}
