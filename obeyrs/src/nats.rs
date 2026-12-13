use async_nats::Client;
use tokio::sync::OnceCell;
use tracing::{Level, event};

use crate::state::NATS_URL;

pub static NATS_CLIENT: OnceCell<async_nats::Client> = OnceCell::const_new();

pub async fn nats_connect() -> Result<&'static async_nats::Client, async_nats::ConnectError> {
    event!(Level::INFO, "trying to connect to nats stream");
    NATS_CLIENT
        .get_or_try_init(|| async { async_nats::connect(NATS_URL.as_str()).await })
        .await
}

pub async fn get_nats() -> &'static Client {
    NATS_CLIENT.get().unwrap()
}
