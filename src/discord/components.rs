use poise::serenity_prelude as serenity;

use crate::data::Data;
use crate::db::queries as q;
use crate::discord::{audit, sync_schedule};
use crate::domain::schedule as domain_schedule;
use crate::error::BotError;

type Error = BotError;

pub async fn handle(
    framework: poise::FrameworkContext<'_, Data, Error>,
    component: &serenity::ComponentInteraction,
) -> Result<(), Error> {
    let mut parts = component.data.custom_id.split(':');
    let action = parts.next().unwrap_or_default();
    let schedule_id = parts.next().and_then(|value| value.parse::<i64>().ok());
    let item_id = parts.next().and_then(|value| value.parse::<i64>().ok());

    let (Some(_schedule_id), Some(item_id)) = (schedule_id, item_id) else {
        return Ok(());
    };
    if parts.next().is_some() {
        return Ok(());
    }

    let http = &framework.serenity_context.http;
    let data = framework.user_data;
    let actor = Some(component.user.id.get() as i64);

    let authorized = {
        let conn = data.pool.get()?;
        match q::get_schedule(&conn, _schedule_id)? {
            Some(schedule) => {
                let guild_ok =
                    component.guild_id.map(|id| id.get() as i64) == Some(schedule.guild_id);
                let item_ok = q::get_item(&conn, item_id)?
                    .map(|item| item.schedule_id == schedule.id)
                    .unwrap_or(false);
                guild_ok && item_ok
            }
            None => false,
        }
    };
    if !authorized {
        respond(component, http, "This button no longer matches a schedule.").await?;
        return Ok(());
    }

    defer(component, http).await?;

    let result = {
        let mut conn = data.pool.get()?;
        match action {
            "advance" => domain_schedule::advance(&mut conn, _schedule_id, item_id, actor),
            "skip" => domain_schedule::skip(&mut conn, item_id, true, actor),
            _ => {
                reply(component, http, "Unknown button action.").await?;
                return Ok(());
            }
        }
    };

    match result {
        Ok(outcome) => {
            let mut message = success_message(&outcome);
            if let Err(error) = sync_schedule(http, &data.pool, outcome.schedule.id).await {
                tracing::error!(%error, "failed to sync schedule message after button");
                message.push_str(&format!(
                    "\nI could not update the schedule message: {error}"
                ));
            }
            audit::log_outcome(http, &data.pool, &data.config, &outcome, actor).await;
            reply(component, http, &message).await?;
        }
        Err(error) => {
            reply(component, http, &error.user_message()).await?;
        }
    }

    Ok(())
}

async fn respond(
    component: &serenity::ComponentInteraction,
    http: &serenity::Http,
    content: &str,
) -> Result<(), Error> {
    component
        .create_response(
            http,
            serenity::CreateInteractionResponse::Message(
                serenity::CreateInteractionResponseMessage::new()
                    .content(content)
                    .ephemeral(true),
            ),
        )
        .await?;
    Ok(())
}

async fn defer(
    component: &serenity::ComponentInteraction,
    http: &serenity::Http,
) -> Result<(), Error> {
    component
        .create_response(
            http,
            serenity::CreateInteractionResponse::Defer(
                serenity::CreateInteractionResponseMessage::new().ephemeral(true),
            ),
        )
        .await?;
    Ok(())
}

async fn reply(
    component: &serenity::ComponentInteraction,
    http: &serenity::Http,
    content: &str,
) -> Result<(), Error> {
    component
        .create_followup(
            http,
            serenity::CreateInteractionResponseFollowup::new()
                .content(content)
                .ephemeral(true),
        )
        .await?;
    Ok(())
}

fn success_message(outcome: &domain_schedule::Outcome) -> String {
    match &outcome.next {
        Some(next) => match next.scheduled_date {
            Some(date) => format!("{}. Up next: {} on {}.", outcome.detail, next.who, date),
            None => format!("{}. Up next: {}.", outcome.detail, next.who),
        },
        None => format!("{}. The queue is now empty.", outcome.detail),
    }
}
