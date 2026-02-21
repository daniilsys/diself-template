use diself::prelude::*;

use super::{BotEvent, EventListener};
pub struct ReadyLogListener;

#[async_trait]
impl EventListener for ReadyLogListener {
    fn name(&self) -> &'static str {
        "ready"
    }

    async fn run(&self, _ctx: &Context, event: &BotEvent) -> Result<()> {
        if let BotEvent::Ready(user) = event {
            println!("Logged in as {}", user.tag());
        }

        Ok(())
    }
}
