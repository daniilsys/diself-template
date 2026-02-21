use std::{collections::HashMap, sync::Arc};

use diself::prelude::*;

pub mod echo;
pub mod help;
pub mod ping;

#[async_trait]
pub trait Command: Send + Sync {
    fn name(&self) -> &'static str;
    async fn run(&self, ctx: &Context, msg: &Message, args: &[&str]) -> Result<()>;
}

pub struct CommandRegistry {
    map: HashMap<String, Arc<dyn Command>>,
}

impl CommandRegistry {
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
        }
    }

    pub fn register<C>(&mut self, command: C)
    where
        C: Command + 'static,
    {
        self.map
            .insert(command.name().to_string(), Arc::new(command));
    }

    pub async fn execute(
        &self,
        name: &str,
        ctx: &Context,
        msg: &Message,
        args: &[&str],
    ) -> Result<bool> {
        let Some(command) = self.map.get(name) else {
            return Ok(false);
        };

        command.run(ctx, msg, args).await?;
        Ok(true)
    }
}

pub fn build_registry() -> CommandRegistry {
    let mut registry = CommandRegistry::new();
    registry.register(ping::PingCommand);
    registry.register(echo::EchoCommand);
    registry.register(help::HelpCommand);
    registry
}
