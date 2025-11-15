use color_eyre::Result;
use crossterm::event::{self, Event, KeyEventKind};
use std::{
    env,
    sync::{Arc, Mutex},
    time::Duration,
};

mod shooter;
use shooter::{GameAction, GameEntity, ShooterGame};

// Import the generated module bindings
#[allow(clippy::all)]
mod module_bindings;

use module_bindings::{
    bullet_table::BulletTableAccess, entity_table::EntityTableAccess,
    health_table::HealthTableAccess, move_player_reducer::move_player,
    player_table::PlayerTableAccess, position_table::PositionTableAccess, shoot_reducer::shoot,
    spawn_player_reducer::spawn_player, update_game_state_reducer::update_game_state, Bullet,
    DbConnection, Health, Player, Position,
};
use spacetimedb_sdk::{DbContext, Table, TableWithPrimaryKey};

fn main() -> Result<()> {
    color_eyre::install()?;

    // Get player name from args or use default
    let player_name = env::args()
        .nth(1)
        .unwrap_or_else(|| format!("Player{}", rand::random::<u16>()));

    // Shared game state
    let game = Arc::new(Mutex::new(ShooterGame::new(player_name.clone())));

    // Setup SpacetimeDB connection
    let host =
        env::var("SPACETIMEDB_HOST").unwrap_or_else(|_| "http://localhost:3000".to_string());
    let db_name = env::var("SPACETIMEDB_DB_NAME").unwrap_or_else(|_| "shooter-game".to_string());

    println!(
        "Connecting to SpacetimeDB at {} (database: {})",
        host, db_name
    );
    println!("Player name: {}", player_name);

    // Clone for callbacks
    let game_clone = Arc::clone(&game);
    let player_name_clone = player_name.clone();

    let conn = DbConnection::builder()
        .with_module_name(&db_name)
        .with_uri(&host)
        .on_connect(move |ctx, _identity, _token| {
            println!("Connected! Identity: {}", _identity.to_hex());

            // Mark as connected
            game_clone.lock().unwrap().connected = true;

            // Spawn player
            let (x, y) = (shooter::BOARD_WIDTH / 2.0, shooter::BOARD_HEIGHT / 2.0);
            ctx.reducers()
                .spawn_player(player_name_clone.clone(), x, y)
                .unwrap();
        })
        .on_connect_error(|_ctx, e| {
            eprintln!("Connection error: {:?}", e);
            std::process::exit(1);
        })
        .build()
        .unwrap();

    // Register table callbacks FIRST, before subscribing
    let game_pos = Arc::clone(&game);
    conn.db().position().on_insert(move |_ctx, pos| {
        update_entity_position(&game_pos, pos);
    });

    let game_pos_update = Arc::clone(&game);
    conn.db().position().on_update(move |_ctx, _old, new| {
        update_entity_position(&game_pos_update, new);
    });

    let game_pos_delete = Arc::clone(&game);
    conn.db().position().on_delete(move |_ctx, pos| {
        game_pos_delete.lock().unwrap().remove_entity(pos.entity_id);
    });

    let game_health = Arc::clone(&game);
    conn.db().health().on_insert(move |_ctx, health| {
        update_entity_health(&game_health, health);
    });

    let game_health_update = Arc::clone(&game);
    conn.db().health().on_update(move |_ctx, _old, new| {
        update_entity_health(&game_health_update, new);
    });

    let game_player = Arc::clone(&game);
    let player_name_for_callback = player_name.clone();
    conn.db().player().on_insert(move |_ctx, player| {
        update_entity_player(&game_player, player);

        // Set player ID if this is our player
        let mut g = game_player.lock().unwrap();
        if player.name == player_name_for_callback && g.player_id.is_none() {
            g.set_player_id(player.entity_id);
            println!("Player spawned with ID: {}", player.entity_id);
        }
    });

    let game_player_update = Arc::clone(&game);
    conn.db().player().on_update(move |_ctx, _old, new| {
        update_entity_player(&game_player_update, new);
    });

    let game_bullet = Arc::clone(&game);
    conn.db().bullet().on_insert(move |_ctx, bullet| {
        update_entity_bullet(&game_bullet, bullet);
    });

    let game_entity_delete = Arc::clone(&game);
    conn.db().entity().on_delete(move |_ctx, entity| {
        game_entity_delete.lock().unwrap().remove_entity(entity.id);
    });

    // NOW subscribe to all tables (after callbacks are registered)
    let _subscription = conn.subscription_builder().subscribe(vec![
        "SELECT * FROM entity",
        "SELECT * FROM position",
        "SELECT * FROM velocity",
        "SELECT * FROM health",
        "SELECT * FROM player",
        "SELECT * FROM bullet",
    ]);

    // Wrap connection in Arc for sharing across threads
    let conn = Arc::new(conn);

    // Game loop: periodically call update_game_state reducer
    let conn_for_game_loop = Arc::clone(&conn);
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_millis(50)); // 20 FPS
        let _ = conn_for_game_loop.reducers().update_game_state();
    });

    // Run UI on the main thread - it will call frame_tick() to process messages
    run_ui(game, conn)?;

    Ok(())
}

fn update_entity_position(game: &Arc<Mutex<ShooterGame>>, pos: &Position) {
    let mut game = game.lock().unwrap();
    game.entities
        .entry(pos.entity_id)
        .and_modify(|e| {
            e.x = pos.x;
            e.y = pos.y;
        })
        .or_insert_with(|| GameEntity {
            id: pos.entity_id,
            entity_type: "unknown".to_string(),
            x: pos.x,
            y: pos.y,
            health: None,
            max_health: None,
            direction: None,
            score: None,
            name: None,
            owner_id: None,
        });
}

fn update_entity_health(game: &Arc<Mutex<ShooterGame>>, health: &Health) {
    let mut game = game.lock().unwrap();
    game.entities
        .entry(health.entity_id)
        .and_modify(|e| {
            e.health = Some(health.current);
            e.max_health = Some(health.max);
        })
        .or_insert_with(|| GameEntity {
            id: health.entity_id,
            entity_type: "unknown".to_string(),
            x: 0.0,
            y: 0.0,
            health: Some(health.current),
            max_health: Some(health.max),
            direction: None,
            score: None,
            name: None,
            owner_id: None,
        });
}

fn update_entity_player(game: &Arc<Mutex<ShooterGame>>, player: &Player) {
    let mut game = game.lock().unwrap();
    game.entities
        .entry(player.entity_id)
        .and_modify(|e| {
            e.entity_type = "player".to_string();
            e.direction = Some(player.direction);
            e.score = Some(player.score);
            e.name = Some(player.name.clone());
        })
        .or_insert_with(|| GameEntity {
            id: player.entity_id,
            entity_type: "player".to_string(),
            x: 0.0,
            y: 0.0,
            health: None,
            max_health: None,
            direction: Some(player.direction),
            score: Some(player.score),
            name: Some(player.name.clone()),
            owner_id: None,
        });
}

fn update_entity_bullet(game: &Arc<Mutex<ShooterGame>>, bullet: &Bullet) {
    let mut game = game.lock().unwrap();
    game.entities
        .entry(bullet.entity_id)
        .and_modify(|e| {
            e.entity_type = "bullet".to_string();
            e.owner_id = Some(bullet.owner_id);
        })
        .or_insert_with(|| GameEntity {
            id: bullet.entity_id,
            entity_type: "bullet".to_string(),
            x: 0.0,
            y: 0.0,
            health: None,
            max_health: None,
            direction: None,
            score: None,
            name: None,
            owner_id: Some(bullet.owner_id),
        });
}

fn run_ui(game: Arc<Mutex<ShooterGame>>, conn: Arc<DbConnection>) -> Result<()> {
    let mut terminal = ratatui::init();
    terminal.clear()?;

    loop {
        // Process all pending messages from SpacetimeDB
        subsecond::call(|| {
            let _ = conn.frame_tick();
        });

        // Draw
        terminal.draw(|frame| {
            subsecond::call(|| {
                let game = game.lock().unwrap();
                frame.render_widget(&*game, frame.area());
            });
        })?;

        // Handle input
        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    let action = subsecond::call(|| {
                        let game = game.lock().unwrap();
                        game.handle_key_event(key)
                    });

                    match action {
                        Some(GameAction::Move(dx, dy)) => {
                            let player_id = game.lock().unwrap().player_id;
                            if let Some(id) = player_id {
                                let _ = conn.reducers().move_player(id, dx, dy);
                            }
                        }
                        Some(GameAction::Shoot) => {
                            let player_id = game.lock().unwrap().player_id;
                            if let Some(id) = player_id {
                                let _ = conn.reducers().shoot(id);
                            }
                        }
                        Some(GameAction::Respawn) => {
                            let mut g = game.lock().unwrap();
                            g.game_over = false;
                            g.player_id = None;
                            let name = g.player_name.clone();
                            drop(g);
                            let _ = conn.reducers().spawn_player(
                                name,
                                shooter::BOARD_WIDTH / 2.0,
                                shooter::BOARD_HEIGHT / 2.0,
                            );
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
