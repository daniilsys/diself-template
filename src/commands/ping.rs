use diself::prelude::*;

use super::Command;

pub struct PingCommand;

#[async_trait]
impl Command for PingCommand {
    fn name(&self) -> &'static str {
        "ping"
    }

    async fn run(&self, ctx: &Context, msg: &Message, _args: &[&str]) -> Result<()> {
        msg.reply(&ctx.http, "Pong!").await?;
        Ok(())
    }
}
