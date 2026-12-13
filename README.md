# Obey.rs

A Rust fork of **Obey Bot** re-architected for microservices, decoupled event routing, and cleaner project structure.

## Key Goals

- **Decoupled Gateway:** Forward raw Discord gateway events to **NATS** without blocking shard loops.
- **Stateless Event Routing:** Classify prefix commands, slash commands, and voice events into dedicated NATS subjects.
- **Isolated Workers:** Run music and utility services independently so faults or restarts in one module never take down the Discord connection.

## Stack

- **Rust** (`serenity`, `tokio`, `async-nats`, `serde_json`)
- **NATS** (event bus)
- **Docker Compose** (local infrastructure)
