use diself::prelude::*;

use super::Command;

pub struct HelpCommand;

#[async_trait]
impl Command for HelpCommand {
    fn name(&self) -> &'static str {
        "help"
    }

    async fn run(&self, ctx: &Context, msg: &Message, _args: &[&str]) -> Result<()> {
        let help_message = "Available commands:\n\
            - `ping`: Responds with 'Pong!'\n\
            - `echo <message>`: Repeats the message back to you\n\
            - `help`: Shows this help message";

        msg.edit(&ctx.http, help_message).await?;
        Ok(())
    }
}
