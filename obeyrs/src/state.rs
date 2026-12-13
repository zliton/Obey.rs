use std::{env, sync::LazyLock};

pub static TOKEN: LazyLock<String> =
    LazyLock::new(|| env::var("DISCORD_TOKEN").expect("Error loading DISCORD_TOKEN env"));
pub static NATS_URL: LazyLock<String> =
    LazyLock::new(|| env::var("NATS_URL").expect("Error loading NATS_URL env"));
