use super::{BotEvent, EventListener};
use chrono::{DateTime, Local};
use diself::prelude::*;

pub struct MessageLogListener;

#[async_trait]
impl EventListener for MessageLogListener {
    fn name(&self) -> &'static str {
        "message_create"
    }

    async fn run(&self, _ctx: &Context, event: &BotEvent) -> Result<()> {
        if let BotEvent::MessageCreate(msg) = event {
            let dt = DateTime::parse_from_rfc3339(&msg.timestamp)
                .unwrap()
                .with_timezone(&Local);
            let time = dt.format("%H:%M:%S").to_string();
            println!("[{}] {}: {}", time, msg.author.tag(), msg.content);
        }
        Ok(())
    }
}
