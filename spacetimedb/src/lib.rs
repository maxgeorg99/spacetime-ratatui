use spacetimedb::{ReducerContext, Table};

// Entity registry
#[spacetimedb::table(name = entity)]
pub struct Entity {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    pub entity_type: String, // "player", "bullet", "obstacle"
}

// Components
#[spacetimedb::table(name = position)]
pub struct Position {
    #[primary_key]
    pub entity_id: u64,
    pub x: f32,
    pub y: f32,
}

#[spacetimedb::table(name = velocity)]
pub struct Velocity {
    #[primary_key]
    pub entity_id: u64,
    pub vx: f32,
    pub vy: f32,
}

#[spacetimedb::table(name = health)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Health {
    #[primary_key]
    pub entity_id: u64,
    pub current: i32,
    pub max: i32,
}

#[spacetimedb::table(name = player)]
pub struct Player {
    #[primary_key]
    pub entity_id: u64,
    pub name: String,
    pub score: i32,
    pub direction: u8, // 0=up, 1=right, 2=down, 3=left
}

#[spacetimedb::table(name = bullet)]
pub struct Bullet {
    #[primary_key]
    pub entity_id: u64,
    pub owner_id: u64,
    pub created_at: u64,
}

// Game constants
const BOARD_WIDTH: f32 = 80.0;
const BOARD_HEIGHT: f32 = 30.0;
const BULLET_SPEED: f32 = 2.0;
const PLAYER_SPEED: f32 = 1.0;
const BULLET_LIFETIME_MS: u64 = 5000; // 5 seconds

#[spacetimedb::reducer(init)]
pub fn init(_ctx: &ReducerContext) {
    log::info!("Shooter game module initialized");
}

#[spacetimedb::reducer(client_connected)]
pub fn identity_connected(_ctx: &ReducerContext) {
    log::info!("Client connected");
}

#[spacetimedb::reducer(client_disconnected)]
pub fn identity_disconnected(_ctx: &ReducerContext) {
    log::info!("Client disconnected, cleaning up entities");
}

#[spacetimedb::reducer]
pub fn spawn_player(ctx: &ReducerContext, name: String, x: f32, y: f32) {
    // Create entity
    let entity_id = ctx
        .db
        .entity()
        .insert(Entity {
            id: 0, // Auto-incremented
            entity_type: "player".to_string(),
        })
        .id;

    // Add components
    ctx.db.position().insert(Position {
        entity_id,
        x: x.clamp(0.0, BOARD_WIDTH),
        y: y.clamp(0.0, BOARD_HEIGHT),
    });

    ctx.db.velocity().insert(Velocity {
        entity_id,
        vx: 0.0,
        vy: 0.0,
    });

    ctx.db.health().insert(Health {
        entity_id,
        current: 100,
        max: 100,
    });

    ctx.db.player().insert(Player {
        entity_id,
        name: name.clone(),
        score: 0,
        direction: 1, // Start facing right
    });

    log::info!(
        "Player {} spawned at ({}, {}) with entity_id {}",
        name,
        x,
        y,
        entity_id
    );
}

#[spacetimedb::reducer]
pub fn move_player(ctx: &ReducerContext, entity_id: u64, dx: f32, dy: f32) {
    // Update position
    if let Some(mut pos) = ctx.db.position().entity_id().find(entity_id) {
        pos.x = (pos.x + dx * PLAYER_SPEED).clamp(0.0, BOARD_WIDTH);
        pos.y = (pos.y + dy * PLAYER_SPEED).clamp(0.0, BOARD_HEIGHT);
        ctx.db.position().entity_id().update(pos);

        // Update direction for rendering
        if let Some(mut player) = ctx.db.player().entity_id().find(entity_id) {
            if dx > 0.0 {
                player.direction = 1; // right
            } else if dx < 0.0 {
                player.direction = 3; // left
            } else if dy > 0.0 {
                player.direction = 2; // down
            } else if dy < 0.0 {
                player.direction = 0; // up
            }
            ctx.db.player().entity_id().update(player);
        }
    }
}

#[spacetimedb::reducer]
pub fn shoot(ctx: &ReducerContext, player_entity_id: u64) {
    // Get player position and direction
    let pos = match ctx.db.position().entity_id().find(player_entity_id) {
        Some(p) => p,
        None => return,
    };

    let player = match ctx.db.player().entity_id().find(player_entity_id) {
        Some(p) => p,
        None => return,
    };

    // Calculate bullet velocity based on player direction
    let (vx, vy) = match player.direction {
        0 => (0.0, -BULLET_SPEED), // up
        1 => (BULLET_SPEED, 0.0),  // right
        2 => (0.0, BULLET_SPEED),  // down
        3 => (-BULLET_SPEED, 0.0), // left
        _ => (BULLET_SPEED, 0.0),  // default right
    };

    // Create bullet entity
    let bullet_id = ctx
        .db
        .entity()
        .insert(Entity {
            id: 0,
            entity_type: "bullet".to_string(),
        })
        .id;

    // Add bullet components
    ctx.db.position().insert(Position {
        entity_id: bullet_id,
        x: pos.x,
        y: pos.y,
    });

    ctx.db.velocity().insert(Velocity {
        entity_id: bullet_id,
        vx,
        vy,
    });

    ctx.db.bullet().insert(Bullet {
        entity_id: bullet_id,
        owner_id: player_entity_id,
        created_at: ctx.timestamp.to_micros_since_unix_epoch() as u64,
    });

    log::info!(
        "Player {} shot bullet {} at ({}, {})",
        player_entity_id,
        bullet_id,
        pos.x,
        pos.y
    );
}

#[spacetimedb::reducer]
pub fn update_game_state(ctx: &ReducerContext) {
    let current_time = ctx.timestamp.to_micros_since_unix_epoch() as u64;

    // Update bullet positions
    for bullet in ctx.db.bullet().iter() {
        if let (Some(mut pos), Some(vel)) = (
            ctx.db.position().entity_id().find(bullet.entity_id),
            ctx.db.velocity().entity_id().find(bullet.entity_id),
        ) {
            // Update position
            pos.x += vel.vx;
            pos.y += vel.vy;

            // Check if bullet is out of bounds or too old
            if pos.x < 0.0
                || pos.x > BOARD_WIDTH
                || pos.y < 0.0
                || pos.y > BOARD_HEIGHT
                || current_time - bullet.created_at > BULLET_LIFETIME_MS
            {
                // Delete bullet
                ctx.db.bullet().entity_id().delete(bullet.entity_id);
                ctx.db.position().entity_id().delete(bullet.entity_id);
                ctx.db.velocity().entity_id().delete(bullet.entity_id);
                ctx.db.entity().id().delete(bullet.entity_id);
            } else {
                ctx.db.position().entity_id().update(pos);
            }
        }
    }

    // Simple collision detection: bullets vs players
    for bullet in ctx.db.bullet().iter() {
        if let Some(bullet_pos) = ctx.db.position().entity_id().find(bullet.entity_id) {
            for player in ctx.db.player().iter() {
                // Don't hit own bullets
                if player.entity_id == bullet.owner_id {
                    continue;
                }

                if let Some(player_pos) = ctx.db.position().entity_id().find(player.entity_id) {
                    // Simple distance-based collision (within 2 units)
                    let dx = bullet_pos.x - player_pos.x;
                    let dy = bullet_pos.y - player_pos.y;
                    let dist_sq = dx * dx + dy * dy;

                    if dist_sq < 4.0 {
                        // Hit! Reduce health
                        if let Some(mut health) = ctx.db.health().entity_id().find(player.entity_id)
                        {
                            health.current = (health.current - 10).max(0);
                            let new_health = health.current;
                            let is_dead = new_health <= 0;

                            ctx.db.health().entity_id().update(health);

                            log::info!("Player {} hit! Health: {}", player.entity_id, new_health);

                            // If dead, remove player
                            if is_dead {
                                // Award score to shooter
                                if let Some(mut shooter) =
                                    ctx.db.player().entity_id().find(bullet.owner_id)
                                {
                                    shooter.score += 100;
                                    ctx.db.player().entity_id().update(shooter);
                                }

                                // Remove player
                                ctx.db.player().entity_id().delete(player.entity_id);
                                ctx.db.position().entity_id().delete(player.entity_id);
                                ctx.db.velocity().entity_id().delete(player.entity_id);
                                ctx.db.health().entity_id().delete(player.entity_id);
                                ctx.db.entity().id().delete(player.entity_id);

                                log::info!("Player {} eliminated!", player.entity_id);
                            }
                        }

                        // Remove bullet
                        ctx.db.bullet().entity_id().delete(bullet.entity_id);
                        ctx.db.position().entity_id().delete(bullet.entity_id);
                        ctx.db.velocity().entity_id().delete(bullet.entity_id);
                        ctx.db.entity().id().delete(bullet.entity_id);

                        break;
                    }
                }
            }
        }
    }
}

#[spacetimedb::reducer]
pub fn despawn_entity(ctx: &ReducerContext, entity_id: u64) {
    // Clean up all components for this entity
    ctx.db.position().entity_id().delete(entity_id);
    ctx.db.velocity().entity_id().delete(entity_id);
    ctx.db.health().entity_id().delete(entity_id);
    ctx.db.player().entity_id().delete(entity_id);
    ctx.db.bullet().entity_id().delete(entity_id);
    ctx.db.entity().id().delete(entity_id);

    log::info!("Entity {} despawned", entity_id);
}
