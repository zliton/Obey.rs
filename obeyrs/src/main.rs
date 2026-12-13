use dotenv::dotenv;
use serenity::{Client, all::GatewayIntents};
use tracing::{Level, event};

use crate::{handler::Handler, nats::nats_connect, state::TOKEN};

mod handler;
mod nats;
mod state;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt().init();
    dotenv().ok();

    let _ = nats_connect()
        .await
        .expect("Error connecting to Nats Stream");

    event!(Level::INFO, "Hello, rust!");

    let intents = GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::DIRECT_MESSAGES
        | GatewayIntents::MESSAGE_CONTENT;
    let mut client = Client::builder(TOKEN.as_str(), intents)
        .raw_event_handler(Handler)
        .await
        .expect("Err creating client");

    if let Err(why) = client.start_shards(2).await {
        event!(Level::ERROR, "Client error: {why:?}");
    }
}
