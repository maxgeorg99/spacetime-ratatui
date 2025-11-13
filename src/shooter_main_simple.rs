use color_eyre::Result;
use crossterm::event::{self, Event, KeyEventKind};
use std::{
    env,
    sync::{Arc, Mutex},
    time::Duration,
};

mod shooter;
use shooter::{GameAction, GameEntity, ShooterGame};

// Simple approach: Use SpacetimeDB SDK directly without generated bindings
// This is a temporary solution until proper bindings are generated

use spacetimedb_sdk::{DbConnectionBuilder, Identity};
use spacetimedb_sats::{de::Deserialize, ser::Serialize};

// Define minimal table types
#[derive(Serialize, Deserialize, Clone, Debug)]
struct Position {
    entity_id: u64,
    x: f32,
    y: f32,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
struct Health {
    entity_id: u64,
    current: i32,
    max: i32,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
struct Player {
    entity_id: u64,
    name: String,
    score: i32,
    direction: u8,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
struct Bullet {
    entity_id: u64,
    owner_id: u64,
    created_at: u64,
}

fn main() -> Result<()> {
    color_eyre::install()?;

    let player_name = env::args()
        .nth(1)
        .unwrap_or_else(|| format!("Player{}", rand::random::<u16>()));

    let game = Arc::new(Mutex::new(ShooterGame::new(player_name.clone())));

    let host =
        env::var("SPACETIMEDB_HOST").unwrap_or_else(|_| "ws://localhost:3000".to_string());
    let db_name = env::var("SPACETIMEDB_DB_NAME").unwrap_or_else(|_| "shooter-game".to_string());

    println!("Connecting to SpacetimeDB at {} (database: {})", host, db_name);
    println!("Player name: {}", player_name);
    println!();
    println!("NOTE: This client requires:");
    println!("1. SpacetimeDB server running (spacetime start)");
    println!("2. shooter-game module deployed");
    println!("3. Generate proper bindings with: spacetime generate --lang rust");
    println!();

    // Create connection with proper module name and URI
    let mut builder = DbConnectionBuilder::new();
    builder
        .with_module_name(&db_name)
        .with_uri(&host);

    // Set up connection callback
    let game_connect = Arc::clone(&game);
    let player_name_connect = player_name.clone();

    builder.on_connect(move |ctx: &spacetimedb_sdk::DbContext, identity: &Identity, _token: &str| {
        println!("Connected! Identity: {}", identity.to_hex());

        // Mark as connected
        {
            let mut g = game_connect.lock().unwrap();
            g.connected = true;
        }

        // Call spawn_player reducer
        // Note: Without generated bindings, we need to call reducers manually
        // This would normally be: ctx.reducers().spawn_player(name, x, y)

        println!("Connected - call spawn_player via SpacetimeDB console or generated client");
        println!("Example: spacetime call shooter-game spawn_player '\"{}\"' 40.0 15.0", player_name_connect);
    });

    // Set up error callback
    builder.on_connect_error(|_ctx, error| {
        eprintln!("Connection error: {:?}", error);
        eprintln!();
        eprintln!("Make sure:");
        eprintln!("1. SpacetimeDB is running: spacetime start");
        eprintln!("2. Module is published: cd spacetimedb && spacetime publish shooter-game");
        std::process::exit(1);
    });

    // Build the connection
    let conn = match builder.build() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Failed to build connection: {}", e);
            return Err(e.into());
        }
    };

    println!("Connection initiated...");

    // Subscribe to tables
    // IMPORTANT: Keep the subscription handle alive!
    let subscription = conn.subscription_builder().subscribe(vec![
        "SELECT * FROM entity",
        "SELECT * FROM position",
        "SELECT * FROM velocity",
        "SELECT * FROM health",
        "SELECT * FROM player",
        "SELECT * FROM bullet",
    ]);

    println!("Subscription created");

    // Wrap connection in Arc for sharing
    let conn = Arc::new(conn);

    // Game loop: periodically call update_game_state reducer
    let conn_for_game_loop = Arc::clone(&conn);
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_millis(50)); // 20 FPS
        // Note: Without generated bindings, we can't easily call reducers
        // let _ = conn_for_game_loop.reducers().update_game_state();
    });

    // Run UI on the main thread
    run_ui(game, conn)?;

    // Important: Keep subscription alive until here
    drop(subscription);

    Ok(())
}

fn run_ui(
    game: Arc<Mutex<ShooterGame>>,
    conn: Arc<spacetimedb_sdk::DbConnection<()>>,
) -> Result<()> {
    let mut terminal = ratatui::init();
    terminal.clear()?;

    loop {
        // CRITICAL: Process all pending messages from SpacetimeDB
        let _ = conn.frame_tick();

        // Draw
        terminal.draw(|frame| {
            let game = game.lock().unwrap();
            frame.render_widget(&*game, frame.area());
        })?;

        // Handle input
        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    let action = {
                        let game = game.lock().unwrap();
                        game.handle_key_event(key)
                    };

                    match action {
                        Some(GameAction::Move(_dx, _dy)) => {
                            // Note: Without generated bindings, we can't easily call reducers
                            println!("Move action - bindings needed");
                        }
                        Some(GameAction::Shoot) => {
                            println!("Shoot action - bindings needed");
                        }
                        Some(GameAction::Respawn) => {
                            let mut g = game.lock().unwrap();
                            g.game_over = false;
                            g.player_id = None;
                            println!("Respawn action - bindings needed");
                        }
                        Some(GameAction::Quit) => {
                            break;
                        }
                        None => {}
                    }
                }
            }
        }
    }

    ratatui::restore();
    Ok(())
}
