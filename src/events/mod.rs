use std::{collections::HashMap, sync::Arc};

use diself::prelude::*;

pub mod message_log;
pub mod ready_log;

pub enum BotEvent {
    Ready(User),
    MessageCreate(Message),
}

#[async_trait]
pub trait EventListener: Send + Sync {
    fn name(&self) -> &'static str;
    async fn run(&self, ctx: &Context, event: &BotEvent) -> Result<()>;
}

pub struct EventRegistry {
    map: HashMap<String, Vec<Arc<dyn EventListener>>>,
}

impl EventRegistry {
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
        }
    }

    pub fn register<E>(&mut self, listener: E)
    where
        E: EventListener + 'static,
    {
        self.map
            .entry(listener.name().to_string())
            .or_default()
            .push(Arc::new(listener));
    }

    pub async fn dispatch(&self, name: &str, ctx: &Context, event: &BotEvent) -> Result<()> {
        let Some(listeners) = self.map.get(name) else {
            return Ok(());
        };

        for listener in listeners {
            listener.run(ctx, event).await?;
        }

        Ok(())
    }
}

pub fn build_registry() -> EventRegistry {
    let mut registry = EventRegistry::new();
    registry.register(ready_log::ReadyLogListener);
    registry.register(message_log::MessageLogListener);
    registry
}
