# SpaceTime Shooter Game

A minimalistic multiplayer shooter game built with SpacetimeDB and ratatui.

## Quick Start

```bash
# Terminal 1: Start SpaceTime dev server
cd spacetimedb
spacetime dev shooter-game

# Terminal 2: Run first player (after bindings are generated)
cargo run --bin shooter -- Player1

# Terminal 3: Run second player
cargo run --bin shooter -- Player2
```

## Features

- Real-time multiplayer gameplay
- Entity Component System architecture on the backend
- Terminal-based UI with ratatui
- Simple shooting mechanics
- Health and scoring system
- Collision detection

## Prerequisites

**Install SpacetimeDB CLI**:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://install.spacetimedb.com | sh
```

That's it! The `spacetime dev` command will handle starting the database instance for you.

## Setup

### Start Development Mode

From the project root directory:

```bash
cd spacetimedb
spacetime dev shooter-game
```

This will automatically:
- Compile and publish the Rust module
- Generate client bindings in `src/module_bindings`
- Watch for file changes and auto-reload
- Start a local SpacetimeDB instance if needed

Keep this terminal open - it will watch for changes and auto-rebuild.

## Running the Game

In a new terminal (keep `spacetime dev` running in the first terminal):

### Start the first player:

```bash
cargo run --bin shooter -- "Player1"
```

### Start additional players (in different terminals):

```bash
cargo run --bin shooter -- "Player2"
cargo run --bin shooter -- "Player3"
```

If you don't provide a name, a random one will be generated.

**Note**: Make sure `spacetime dev` has finished generating the bindings before running the client!

## Controls

- **Arrow Keys** or **WASD**: Move your player
- **Space**: Shoot in the direction you're facing
- **R**: Respawn after death
- **Q** or **Esc**: Quit

## Game Mechanics

- **Health**: Each player starts with 100 HP
- **Damage**: Bullets deal 10 damage on hit
- **Scoring**: You get 100 points for eliminating another player
- **Board Size**: 80x30 grid
- **Bullet Lifetime**: Bullets disappear after 5 seconds or when they hit something

## Visual Guide

- `@` - Your player (green)
- `P` - Other players (red)
- `•` - Bullets (cyan for yours, magenta for others)

## Architecture

### Backend (SpacetimeDB)

The game uses an Entity Component System (ECS) architecture:

**Tables**:
- `Entity`: Registry of all game entities
- `Position`: X/Y coordinates
- `Velocity`: Movement vectors
- `Health`: Current and max health
- `Player`: Player-specific data (name, score, direction)
- `Bullet`: Bullet metadata (owner, creation time)

**Reducers** (Server-side functions):
- `spawn_player`: Create a new player entity
- `move_player`: Update player position
- `shoot`: Fire a bullet
- `update_game_state`: Update bullet positions and handle collisions
- `despawn_entity`: Remove an entity from the game

### Frontend (ratatui)

- Terminal UI using ratatui framework
- Real-time rendering of game state
- Keyboard input handling
- SpacetimeDB SDK integration for live updates

## Environment Variables

You can customize the connection with environment variables:

```bash
export SPACETIMEDB_HOST=http://localhost:3000
export SPACETIMEDB_DB_NAME=shooter-game
cargo run --bin shooter
```

## Development

The `spacetime dev` command watches for changes and auto-rebuilds, so you just need to:

1. Edit files in `spacetimedb/src/lib.rs` or `src/shooter*.rs`
2. Save the file
3. `spacetime dev` will automatically rebuild the module and regenerate bindings
4. Restart your game clients to pick up changes

### View server logs:

```bash
spacetime logs shooter-game
```

### List all databases:

```bash
spacetime database list
```

### Manual publish (if not using spacetime dev):

```bash
cd spacetimedb
spacetime publish shooter-game --clear-database
cd ..
spacetime generate --out-dir src/module_bindings --lang rust shooter-game
```

## Troubleshooting

**Connection errors**: Make sure `spacetime dev` is running in the spacetimedb directory

**Module not found**: Check that `spacetime dev` has successfully published the module (watch its output)

**Compilation errors**:
- Make sure `spacetime dev` has finished generating bindings
- Check for errors in the `spacetime dev` terminal
- If bindings are missing, try running `spacetime dev` again

**Game won't start**: Ensure the `src/module_bindings` directory exists and is populated by `spacetime dev`

## Next Steps

Potential enhancements:
- Add obstacles/walls
- Power-ups (health packs, speed boosts)
- Different weapon types
- Spectator mode
- Leaderboard
- Respawn delay/cooldowns
- Team-based gameplay

## License

MIT
