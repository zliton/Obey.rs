use toml::{Table, Value as TomlValue};

use crate::config::get_config;

pub async fn get_default_subject() -> String {
    let cfg: &Table = get_config().await;
    cfg.get("default_subject")
        .and_then(|v| v.as_str())
        .unwrap_or("commands.general")
        .to_string()
}

fn extract_subjects(val: &TomlValue) -> Vec<String> {
    match val {
        TomlValue::String(s) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                Vec::new()
            } else {
                vec![trimmed.to_string()]
            }
        }
        TomlValue::Array(arr) => arr
            .iter()
            .filter_map(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect(),
        _ => Vec::new(),
    }
}

pub async fn subjects_for_event(event_name: &str) -> Vec<String> {
    let cfg: &Table = get_config().await;
    let Some(events_tbl) = cfg.get("events").and_then(|v| v.as_table()) else {
        return Vec::new();
    };

    let Some(event_cfg) = events_tbl
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(event_name))
        .and_then(|(_, v)| v.as_table())
    else {
        return Vec::new();
    };

    let Some(subj_val) = event_cfg.get("subject") else {
        return Vec::new();
    };

    extract_subjects(subj_val)
}

pub async fn subject_for_command(cmd_name: &str) -> String {
    let cfg: &Table = get_config().await;
    let default_subj = get_default_subject().await;
    let target_cmd = cmd_name.to_lowercase();

    let Some(domains) = cfg.get("domains").and_then(|v| v.as_table()) else {
        return default_subj;
    };

    for (_domain_name, domain_val) in domains {
        let Some(domain_tbl) = domain_val.as_table() else {
            continue;
        };
        let Some(subject) = domain_tbl.get("subject").and_then(|v| v.as_str()) else {
            continue;
        };
        let Some(cmds) = domain_tbl.get("commands").and_then(|v| v.as_array()) else {
            continue;
        };

        for item in cmds {
            if let Some(c) = item.as_str() {
                if c.to_lowercase() == target_cmd {
                    return subject.to_string();
                }
            }
        }
    }

    default_subj
}

pub async fn subject_for_component(custom_id: &str) -> String {
    let cfg: &Table = get_config().await;
    let default_subj = get_default_subject().await;

    let Some((domain_prefix, _)) = custom_id.split_once(':') else {
        return default_subj;
    };
    let target_domain = domain_prefix.to_lowercase();

    let Some(domains) = cfg.get("domains").and_then(|v| v.as_table()) else {
        return default_subj;
    };

    for (domain_name, domain_val) in domains {
        if domain_name.to_lowercase() == target_domain {
            if let Some(subject) = domain_val
                .as_table()
                .and_then(|t| t.get("subject")?.as_str())
            {
                return subject.to_string();
            }
        }
    }

    default_subj
}
