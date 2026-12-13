
use tokio::sync::OnceCell;
use toml::{Table, Value, map::Map};
use tracing::info;

pub static CONFIG: OnceCell<Table> = OnceCell::const_new();

pub async fn init_config() -> Result<&'static Map<String, Value>, Box<dyn std::error::Error>> {
    info!("iniatilizng configuration load");
    CONFIG
        .get_or_try_init(|| async {
            let file = tokio::fs::read_to_string("config.toml").await?;
            let parsed: Value = toml::from_str(&file)?;
            let table = parsed
                .as_table()
                .cloned()
                .ok_or("config.toml root must be a table")?;
            Ok::<_, Box<dyn std::error::Error>>(table)
        })
        .await
}

pub async fn get_config() -> &'static Table {
    CONFIG.get().unwrap()
}
