use std::{env, sync::LazyLock};

pub static NATS_URL: LazyLock<String> =
    LazyLock::new(|| env::var("NATS_URL").expect("Error loading NATS_URL env"));
