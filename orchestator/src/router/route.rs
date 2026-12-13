use tracing::{info, warn};

use crate::router::{
    RawEnvelope, RoutedCommand,
    utils::{subject_for_command, subject_for_component, subjects_for_event},
};

pub async fn route_event<'a>(env: &'a RawEnvelope, prefix: &str) -> Option<RoutedCommand<'a>> {
    info!(event_t = %env.event.t, "routing event");

    match env.event.t.as_str() {
        "INTERACTION_CREATE" => {
            let explicit_type = env.event.d["type"]
                .as_u64()
                .or_else(|| env.event.d["type"].as_str()?.trim().parse::<u64>().ok());

            let interaction_type = explicit_type.or_else(|| {
                if env.event.d["data"]["name"].is_string() {
                    Some(2)
                } else if env.event.d["data"]["custom_id"].is_string() {
                    Some(3)
                } else {
                    None
                }
            });

            let Some(interaction_type) = interaction_type else {
                warn!(raw_type = ?env.event.d["type"], "missing or invalid interaction type");
                return None;
            };

            match interaction_type {
                2 => {
                    let Some(cmd_name) = env.event.d["data"]["name"].as_str().map(str::trim) else {
                        info!("missing or invalid slash command name");
                        return None;
                    };
                    if cmd_name.is_empty() {
                        return None;
                    }

                    info!(%cmd_name, "resolving subject for slash command");
                    let subject = subject_for_command(cmd_name).await;
                    info!(%cmd_name, %subject, "resolved subject");

                    Some(RoutedCommand {
                        subjects: vec![subject],
                        action_name: cmd_name,
                        source: "slash",
                    })
                }

                3 => {
                    let custom_id = env.event.d["data"]["custom_id"].as_str()?.trim();
                    if custom_id.is_empty() {
                        return None;
                    }

                    Some(RoutedCommand {
                        subjects: vec![subject_for_component(custom_id).await],
                        action_name: custom_id,
                        source: "button",
                    })
                }

                _ => None,
            }
        }

        "MESSAGE_CREATE" => {
            let is_bot = env.event.d["author"]["bot"].as_bool().unwrap_or(false);
            if is_bot {
                return None;
            }

            let content = env.event.d["content"].as_str().unwrap_or("");

            if let Some(after_prefix) = content.strip_prefix(prefix) {
                let cmd_name = after_prefix.split_whitespace().next()?.trim();
                if cmd_name.is_empty() {
                    return None;
                }

                return Some(RoutedCommand {
                    subjects: vec![subject_for_command(cmd_name).await],
                    action_name: cmd_name,
                    source: "prefix",
                });
            }

            let event_subjects = subjects_for_event("MESSAGE_CREATE").await;
            if !event_subjects.is_empty() {
                return Some(RoutedCommand {
                    subjects: event_subjects,
                    action_name: "MESSAGE_CREATE",
                    source: "event",
                });
            }

            None
        }

        other_event => {
            let event_subjects = subjects_for_event(other_event).await;
            if event_subjects.is_empty() {
                return None;
            }

            Some(RoutedCommand {
                subjects: event_subjects,
                action_name: env.event.t.as_str(),
                source: "event",
            })
        }
    }
}
