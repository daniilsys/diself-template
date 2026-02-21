# diself-template

[![Crates.io](https://img.shields.io/crates/v/diself?style=for-the-badge&logo=rust)](https://crates.io/crates/diself)
[![Docs.rs](https://img.shields.io/docsrs/diself?style=for-the-badge&logo=docs.rs)](https://docs.rs/diself)
[![Rust](https://img.shields.io/badge/Rust-Edition%202024-orange?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/License-MIT-blue?style=for-the-badge)](./LICENCE)

A modular starter template for building a `diself` client with a clean command/event architecture.

`diself` links:

- Crate: [crates.io/crates/diself](https://crates.io/crates/diself)
- Repository: [github.com/daniilsys/diself](https://github.com/daniilsys/diself)

## Why This Template

- Fast onboarding for Rust beginners
- Clear modular structure (`commands`, `events`)
- Easy to scale from 3 commands to larger bots/clients
- Uses `.env` for local configuration

## Project Structure

```text
src/
  main.rs
  commands/
    mod.rs
    ping.rs
    echo.rs
    help.rs
  events/
    mod.rs
    ready_log.rs
    message_log.rs
  utils/
    mod.rs
```

## Quick Start

1. Clone this repository.
2. Create your environment file:

```bash
cp .env.example .env
```

If you do not have `.env.example`, create `.env` manually.

3. Add your token:

```env
TOKEN=your_token_here
```

4. Run:

```bash
cargo run
```

## Dynamic Flow

```mermaid
flowchart LR
  A[Message received] --> B{Starts with prefix?}
  B -- No --> C[Dispatch event listeners]
  B -- Yes --> D[Parse command + args]
  D --> E{Command exists?}
  E -- Yes --> F[Run command handler]
  E -- No --> G[Warn unknown command]
  F --> C
  G --> C
```

## How Commands Work

Commands implement this trait in `src/commands/mod.rs`:

```rust
#[async_trait]
pub trait Command: Send + Sync {
    fn name(&self) -> &'static str;
    async fn run(&self, ctx: &Context, msg: &Message, args: &[&str]) -> Result<()>;
}
```

Registered in `build_registry()`:

```rust
registry.register(ping::PingCommand);
registry.register(echo::EchoCommand);
registry.register(help::HelpCommand);
```

### Add a New Command

1. Create `src/commands/avatar.rs`
2. Implement `Command`
3. Export the module in `src/commands/mod.rs`
4. Register it in `build_registry()`

## How Events Work

Events use `BotEvent` + `EventListener` in `src/events/mod.rs`.

```rust
#[async_trait]
pub trait EventListener: Send + Sync {
    fn name(&self) -> &'static str;
    async fn run(&self, ctx: &Context, event: &BotEvent) -> Result<()>;
}
```

### Add a New Event Listener

1. Create a new file in `src/events/`
2. Implement `EventListener`
3. Export and register it in `src/events/mod.rs`
4. Dispatch the matching `BotEvent` in `src/main.rs`

## Tips

- Start simple: keep handlers small and focused
- Move shared logic to helper modules when needed
- Optimize clones/allocation only after profiling

## License

See `LICENCE`.
