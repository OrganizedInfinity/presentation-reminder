use poise::serenity_prelude as serenity;

use crate::config::Config;
use crate::db::Pool;
use crate::db::queries as q;
use crate::discord::render::truncate_chars;
use crate::domain::schedule::Outcome;

const LOG_COLOR: u32 = 0x5865F2;

pub async fn log_outcome(
    http: &serenity::Http,
    pool: &Pool,
    config: &Config,
    outcome: &Outcome,
    actor_id: Option<i64>,
) {
    let Some(channel_id) = resolve_log_channel(pool, config, outcome) else {
        return;
    };

    let mut embed = serenity::CreateEmbed::new()
        .title(truncate_chars(
            format!("Queue {}", action_label(outcome.action)),
            256,
        ))
        .description(truncate_chars(outcome.detail.clone(), 4096))
        .color(LOG_COLOR)
        .timestamp(serenity::Timestamp::now())
        .field(
            "Schedule",
            truncate_chars(
                format!("#{} {}", outcome.schedule.id, outcome.schedule.title),
                1024,
            ),
            true,
        );

    if let Some(item) = &outcome.item {
        embed = embed.field("Presenter", truncate_chars(item.who.clone(), 1024), true);
        if let Some(date) = item.scheduled_date {
            embed = embed.field("Session", date.to_string(), true);
        }
    }
    if let Some(next) = &outcome.next {
        let value = match next.scheduled_date {
            Some(date) => format!("{} on {date}", next.who),
            None => next.who.clone(),
        };
        embed = embed.field("Up next", truncate_chars(value, 1024), true);
    }
    if let Some(actor) = actor_id {
        embed = embed.field("By", format!("<@{actor}>"), true);
    }

    let channel = serenity::ChannelId::new(channel_id as u64);
    let message = serenity::CreateMessage::new()
        .embed(embed)
        .allowed_mentions(serenity::CreateAllowedMentions::new());

    if let Err(error) = channel.send_message(http, message).await {
        tracing::warn!(%error, "failed to post audit log message");
    }
}

fn resolve_log_channel(pool: &Pool, config: &Config, outcome: &Outcome) -> Option<i64> {
    if let Some(channel_id) = outcome.schedule.log_channel_id {
        return Some(channel_id);
    }

    if let Ok(conn) = pool.get() {
        match q::get_guild_log_channel(&conn, outcome.schedule.guild_id) {
            Ok(Some(Some(channel_id))) => return Some(channel_id),
            Ok(Some(None)) => return None,
            Ok(None) => {}
            Err(error) => tracing::warn!(%error, "failed to read guild log channel"),
        }
    }

    config
        .default_log_channel_id
        .map(|channel_id| channel_id as i64)
}

fn action_label(action: &str) -> String {
    action.replace('_', " ")
}
