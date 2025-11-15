# Subsecond Hot-Patching Setup

This project is now integrated with [Subsecond](https://github.com/DioxusLabs/dioxus) for hot-patching/hot module reloading! 🔥

## What is Subsecond?

Subsecond enables hot-patching for Rust applications, allowing you to edit your code and see changes instantly without restarting your app. This works in tandem with the Dioxus CLI (`dx`).

## Installation

First, install the Dioxus CLI:

```bash
cargo install dioxus-cli
```

## Usage

### For the Snake Game

Instead of running with `cargo run --bin snake`, use:

```bash
dx serve --bin snake
```

### For the Shooter Game

> **Note**: The shooter game requires SpacetimeDB module bindings to be generated first. Once those are set up, you can use:

```bash
dx serve --bin shooter
```

## What Can You Hot-Reload?

Thanks to the `subsecond::call()` integration points, you can hot-reload:

### Snake Game (`src/app.rs`)
- **Game Logic**: Edit the `tick()` function to change how the snake moves, collision detection, scoring, etc.
- **Input Handling**: Modify `handle_key_event()` to change controls
- **Game State**: Update game mechanics like speed, board size calculations, etc.
- **Rendering**: Modify the Widget implementation in `src/ui.rs` to change colors, symbols, layout

### Shooter Game (`src/shooter_main.rs` and `src/shooter.rs`)
- **Rendering Logic**: Edit the game rendering in the Widget implementation
- **Input Handling**: Modify `handle_key_event()` to add new controls or change existing ones
- **Game Updates**: Change how the game processes SpacetimeDB updates
- **UI Elements**: Edit colors, symbols, health bars, score display, etc.

## Example Hot-Reload Edits

Try these edits while the game is running to see instant updates:

### Snake Game

1. **Change the snake head symbol** in `src/ui.rs:82`:
   ```rust
   let symbol = if i == 0 { "🐍" } else { "●" }; // Change "◉" to "🐍"
   ```

2. **Change scoring** in `src/app.rs:191`:
   ```rust
   self.score += 100; // Change from 10 to 100
   ```

3. **Modify movement speed** by changing the tick rate in `src/event.rs`

### Shooter Game

1. **Change player symbol** in `src/shooter.rs:178`:
   ```rust
   let symbol = if is_self { "👾" } else { "P" }; // Change "@" to "👾"
   ```

2. **Change bullet symbol** in `src/shooter.rs:193`:
   ```rust
   let symbol = "→"; // Change "•" to "→"
   ```

3. **Update health bar colors** in `src/shooter.rs:108-114`

## How It Works

The integration uses `subsecond::call()` at key points in the game loop:

1. **Snake**: Wraps the `tick()` function which handles all game logic updates
2. **Shooter**: Wraps the rendering, input handling, and SpacetimeDB update processing

When you save a file, the Dioxus CLI detects the change, recompiles the modified code, and hot-patches it into your running application - all without restarting or losing state!

## Limitations

- Struct layout changes may require a full restart
- Some state may be lost during hot-patching if struct definitions change
- Changes to the main game loop structure require a restart

## Learn More

- [Subsecond Announcement](https://dioxuslabs.com/blog/subsecond)
- [Dioxus Documentation](https://dioxuslabs.com/learn/0.6/)
- [Ratatui Integration Example](https://github.com/DioxusLabs/dioxus)
