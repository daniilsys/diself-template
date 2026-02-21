mod commands;
mod events;
mod utils;

use diself::prelude::*;
use tokio::time::{Duration, sleep};

const PREFIX: &str = ".";

struct MyHandler {
    commands: commands::CommandRegistry,
    events: events::EventRegistry,
}

impl MyHandler {
    fn new() -> Self {
        Self {
            commands: commands::build_registry(),
            events: events::build_registry(),
        }
    }
}

#[async_trait]
impl EventHandler for MyHandler {
    async fn on_ready(&self, ctx: &Context, user: User) {
        if let Err(err) = self
            .events
            .dispatch("ready", ctx, &events::BotEvent::Ready(user))
            .await
        {
            tracing::error!("ready event handler failed: {err}");
        }
    }

    async fn on_message_create(&self, ctx: &Context, msg: Message) {
        // Ignore messages from other users
        if ctx.user.id != msg.author.id {
            return;
        }
        sleep(Duration::from_millis(1000)).await; // Waiting to avoid discord's anti-bot measures and rate limits

        if let Some((name, args)) = msg.parse_command(PREFIX) {
            match self.commands.execute(name, ctx, &msg, &args).await {
                Ok(true) => {}
                Ok(false) => {
                    tracing::warn!("unknown command: {name}");
                }
                Err(err) => {
                    tracing::error!("command '{name}' failed: {err}");
                }
            }
        }

        if let Err(err) = self
            .events
            .dispatch("message_create", ctx, &events::BotEvent::MessageCreate(msg))
            .await
        {
            tracing::error!("message_create event handler failed: {err}");
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();
    dotenvy::dotenv().ok();
    let token = std::env::var("TOKEN").expect("Missing TOKEN environment variable");

    println!("Starting bot...");
    let client = Client::builder(&token, MyHandler::new())
        .with_cache_config(CacheConfig {
            cache_users: true,
            cache_channels: true,
            cache_guilds: true,
            cache_relationships: true,
        })
        .build();

    client.start().await
}
