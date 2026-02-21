use diself::prelude::*;

use super::Command;

pub struct EchoCommand;

#[async_trait]
impl Command for EchoCommand {
    fn name(&self) -> &'static str {
        "echo"
    }

    async fn run(&self, ctx: &Context, msg: &Message, args: &[&str]) -> Result<()> {
        let response = args.join(" ");

        if let Some(channel) = msg.channel(&ctx.http).await {
            let _ = msg.delete(&ctx.http); // No awaiting to response faster
            let _ = channel.send(&ctx.http, &response).await;
        }

        Ok(())
    }
}
