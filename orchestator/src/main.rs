use dotenv::dotenv;
use serde_json::json;
use tokio_stream::StreamExt;
use tracing::{info, warn};

use crate::{
    config::init_config,
    nats::{get_nats, nats_connect},
    router::{RawEnvelope, route::route_event},
};

mod config;
mod nats;
mod router;
mod state;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt().init();
    dotenv().ok();
    let _ = init_config()
        .await
        .expect("error loading configuration file: config.toml");
    let _ = nats_connect()
        .await
        .expect("error connecting to Nats Stream");

    info!("Hello, rust!");

    let nats = get_nats().await;
    let mut subscription = nats
        .queue_subscribe("discord.events.raw", "router".into())
        .await
        .expect("error subscribing to discord.events.raw");

    let prefix = "!";

    while let Some(msg) = subscription.next().await {
        match serde_json::from_slice::<RawEnvelope>(&msg.payload) {
            Ok(env) => {
                info!("received a message {}", json!(env));
                if let Some(routed) = route_event(&env, prefix).await {
                    info!("sending routed message");
                    for subject in &routed.subjects {
                        if let Err(e) = nats.publish(subject.clone(), msg.payload.clone()).await {
                            warn!(error = %e, %subject, "failed to publish routed message");
                        }
                    }
                }
            }
            Err(e) => {
                warn!(error = %e, "invalid raw envelope payload");
            }
        }
    }
}
