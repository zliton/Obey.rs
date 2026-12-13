use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use serenity::{
    all::{Context, Event, RawEventHandler},
    async_trait,
};
use tracing::{Level, event};

use crate::nats::get_nats;

#[derive(Serialize)]
pub struct EventMessage {
    id: String,
    shard_id: u32,
    received_at_ms: u128,
    event: Event,
}

pub struct Handler;

#[async_trait]
impl RawEventHandler for Handler {
    async fn raw_event(&self, _ctx: Context, ev: Event) {
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);

        match ev {
            Event::Resumed(_) => return,

            Event::Ready(ready) => {
                if let Some(shard) = ready.ready.shard {
                    event!(
                        Level::INFO,
                        "{} is connected on shard {}/{}!",
                        ready.ready.user.name,
                        (shard.id.get() + 1),
                        shard.total
                    );
                }
            }
            _ => {
                let message = &EventMessage {
                    id: uuid::Uuid::new_v4().to_string(),
                    shard_id: _ctx.shard_id.get(),
                    received_at_ms: now_ms,
                    event: ev,
                };

                let serialize = serde_json::json!(message).to_string().into();

                let _ = get_nats()
                    .await
                    .publish("discord.events.raw", serialize)
                    .await;
            }
        }
    }
}
