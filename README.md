--> [!NOTE]
> This project was written entirely by AI.


# presentation-reminder

A small Discord bot that tracks a recurring class presentation queue in SQLite.

## Setup

1. Create an application at <https://discord.com/developers/applications>, add a bot, and copy its token.
2. Invite the bot with the `bot` and `applications.commands` scopes. Grant `View Channels`, `Send Messages`, `Embed Links`, `Read Message History`, and `Manage Messages`.
3. Create the environment file:

```sh
cp .env.example .env
```

Set `DISCORD_TOKEN` in `.env`. Other variables are optional:

| Variable | Default | Purpose |
| --- | --- | --- |
| `DATABASE_PATH` | `./data/presentations.db` | SQLite file; created automatically. |
| `GUILD_ID` | global | Register slash commands instantly to one server. |
| `ADMIN_ROLE_ID` | anyone | Restrict management commands to this role plus the server owner. |
| `DEFAULT_LOG_CHANNEL_ID` | disabled | Fallback channel for audit embeds. |

## Build

```sh
cargo build --release
```

Run the binary:

```sh
./target/release/presentation-reminder
```

For development, use `cargo run`. No privileged Discord intents are required.

## Use

```
/schedule create channel:#presentations title:"Physics" class_day:Friday start_date:2026-12-04
/schedule import schedule_id:1 file:<attachment>
/schedule show schedule_id:1
/schedule list
/schedule remove schedule_id:1
/schedule restore schedule_id:1

/item add schedule_id:1 who:"Alice & Bob" theme:"Rust ownership"
/item remove item_id:3
/item restore item_id:3
/item skip item_id:2 move_to_end:true
/item reschedule item_id:2 date:2026-12-18

/config log_channel channel:#bot-log
```

`start_date` must fall on the selected class day. The posted schedule has **Done / Advance** and **Skip** buttons; stale clicks are rejected safely.

CSV import is semicolon-delimited with a header:

```csv
who;theme
Alice & Bob;Rust ownership
Carol;Async runtimes
```

## Licence

MIT [LICENCE](./LICENCE)
