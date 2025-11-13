use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Widget},
};
use std::collections::HashMap;

// Game constants (must match server)
pub const BOARD_WIDTH: f32 = 80.0;
pub const BOARD_HEIGHT: f32 = 30.0;

#[derive(Debug, Clone)]
pub struct GameEntity {
    pub id: u64,
    pub entity_type: String,
    pub x: f32,
    pub y: f32,
    pub health: Option<i32>,
    pub max_health: Option<i32>,
    pub direction: Option<u8>,
    pub score: Option<i32>,
    pub name: Option<String>,
    pub owner_id: Option<u64>,
}

pub struct ShooterGame {
    pub player_id: Option<u64>,
    pub player_name: String,
    pub entities: HashMap<u64, GameEntity>,
    pub connected: bool,
    pub game_over: bool,
}

impl ShooterGame {
    pub fn new(player_name: String) -> Self {
        Self {
            player_id: None,
            player_name,
            entities: HashMap::new(),
            connected: false,
            game_over: false,
        }
    }

    pub fn set_player_id(&mut self, id: u64) {
        self.player_id = Some(id);
    }

    pub fn update_entity(&mut self, entity: GameEntity) {
        // Check if our player died
        if let Some(player_id) = self.player_id {
            if entity.id == player_id && entity.health.map_or(false, |h| h <= 0) {
                self.game_over = true;
            }
        }
        self.entities.insert(entity.id, entity);
    }

    pub fn remove_entity(&mut self, entity_id: u64) {
        self.entities.remove(&entity_id);

        // Check if our player was removed
        if let Some(player_id) = self.player_id {
            if entity_id == player_id {
                self.game_over = true;
            }
        }
    }

    pub fn get_player_entity(&self) -> Option<&GameEntity> {
        self.player_id.and_then(|id| self.entities.get(&id))
    }

    pub fn get_player_position(&self) -> (f32, f32) {
        self.get_player_entity()
            .map(|e| (e.x, e.y))
            .unwrap_or((BOARD_WIDTH / 2.0, BOARD_HEIGHT / 2.0))
    }

    pub fn get_player_health(&self) -> (i32, i32) {
        self.get_player_entity()
            .and_then(|e| e.health.zip(e.max_health))
            .unwrap_or((100, 100))
    }

    pub fn get_player_score(&self) -> i32 {
        self.get_player_entity()
            .and_then(|e| e.score)
            .unwrap_or(0)
    }
}

impl Widget for &ShooterGame {
    fn render(self, area: Rect, buf: &mut ratatui::prelude::Buffer) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3), // Header
                Constraint::Min(0),    // Game board
            ])
            .split(area);

        // Header
        let (current_health, max_health) = self.get_player_health();
        let health_percent = (current_health as f32 / max_health as f32 * 100.0) as i32;
        let health_color = if health_percent > 60 {
            Color::Green
        } else if health_percent > 30 {
            Color::Yellow
        } else {
            Color::Red
        };

        let status = if !self.connected {
            "Connecting..."
        } else if self.game_over {
            "GAME OVER - Press 'r' to respawn"
        } else {
            "Playing"
        };

        let header = Paragraph::new(Line::from(vec![
            Span::styled(
                format!(" {} ", self.player_name),
                Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
            ),
            Span::raw(" | "),
            Span::styled(
                format!("Health: {}/{} ", current_health, max_health),
                Style::default().fg(health_color),
            ),
            Span::raw(" | "),
            Span::styled(
                format!("Score: {} ", self.get_player_score()),
                Style::default().fg(Color::Yellow),
            ),
            Span::raw(" | "),
            Span::styled(
                status,
                Style::default().fg(if self.game_over {
                    Color::Red
                } else if self.connected {
                    Color::Green
                } else {
                    Color::Gray
                }),
            ),
        ]))
        .block(Block::default().borders(Borders::ALL).title(" Shooter "));
        header.render(chunks[0], buf);

        // Game board
        let game_block = Block::default()
            .borders(Borders::ALL)
            .title(" Arena ")
            .style(Style::default().fg(Color::White));
        let game_area = game_block.inner(chunks[1]);
        game_block.render(chunks[1], buf);

        // Render entities
        for entity in self.entities.values() {
            let x = entity.x as u16;
            let y = entity.y as u16;

            // Check bounds
            if x >= game_area.width || y >= game_area.height {
                continue;
            }

            let screen_x = game_area.x + x;
            let screen_y = game_area.y + y;

            match entity.entity_type.as_str() {
                "player" => {
                    let is_self = self.player_id.map_or(false, |id| id == entity.id);
                    let symbol = if is_self { "@" } else { "P" };
                    let color = if is_self {
                        Color::Green
                    } else {
                        Color::Red
                    };

                    buf[(screen_x, screen_y)]
                        .set_symbol(symbol)
                        .set_style(Style::default().fg(color).add_modifier(Modifier::BOLD));
                }
                "bullet" => {
                    let is_own_bullet = self
                        .player_id
                        .map_or(false, |id| entity.owner_id == Some(id));
                    let symbol = "•";
                    let color = if is_own_bullet {
                        Color::Cyan
                    } else {
                        Color::Magenta
                    };

                    buf[(screen_x, screen_y)]
                        .set_symbol(symbol)
                        .set_style(Style::default().fg(color));
                }
                _ => {}
            }
        }

        // Help text at bottom
        let help_y = chunks[1].y + chunks[1].height - 1;
        let help_text = if self.game_over {
            "Press 'r' to respawn | Press 'q' to quit"
        } else {
            "Arrow keys: Move | Space: Shoot | 'q': Quit"
        };

        let help = Paragraph::new(help_text)
            .style(Style::default().fg(Color::DarkGray))
            .alignment(Alignment::Center);

        help.render(
            Rect {
                x: chunks[1].x,
                y: help_y,
                width: chunks[1].width,
                height: 1,
            },
            buf,
        );
    }
}

pub enum GameAction {
    Move(f32, f32),
    Shoot,
    Respawn,
    Quit,
}

impl ShooterGame {
    pub fn handle_key_event(&self, key: KeyEvent) -> Option<GameAction> {
        if self.game_over {
            return match key.code {
                KeyCode::Char('r') | KeyCode::Char('R') => Some(GameAction::Respawn),
                KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => Some(GameAction::Quit),
                _ => None,
            };
        }

        match key.code {
            KeyCode::Up | KeyCode::Char('w') | KeyCode::Char('W') => {
                Some(GameAction::Move(0.0, -1.0))
            }
            KeyCode::Down | KeyCode::Char('s') | KeyCode::Char('S') => {
                Some(GameAction::Move(0.0, 1.0))
            }
            KeyCode::Left | KeyCode::Char('a') | KeyCode::Char('A') => {
                Some(GameAction::Move(-1.0, 0.0))
            }
            KeyCode::Right | KeyCode::Char('d') | KeyCode::Char('D') => {
                Some(GameAction::Move(1.0, 0.0))
            }
            KeyCode::Char(' ') => Some(GameAction::Shoot),
            KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => Some(GameAction::Quit),
            _ => None,
        }
    }
}
