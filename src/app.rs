use crate::event::{AppEvent, Event, EventHandler};
use ratatui::{
    DefaultTerminal,
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
};

/// Position on the game board.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub x: u16,
    pub y: u16,
}

/// Direction of the snake.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    /// Returns the opposite direction.
    pub fn opposite(&self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

/// Application.
#[derive(Debug)]
pub struct App {
    /// Is the application running?
    pub running: bool,
    /// Snake body (head is at index 0).
    pub snake: Vec<Position>,
    /// Current direction of the snake.
    pub direction: Direction,
    /// Next direction (queued to prevent instant 180-degree turns).
    pub next_direction: Direction,
    /// Food position.
    pub food: Position,
    /// Score.
    pub score: u32,
    /// Is the game over?
    pub game_over: bool,
    /// Game board width.
    pub board_width: u16,
    /// Game board height.
    pub board_height: u16,
    /// Event handler.
    pub events: EventHandler,
}

impl Default for App {
    fn default() -> Self {
        let board_width = 40;
        let board_height = 20;
        let snake = vec![
            Position { x: board_width / 2, y: board_height / 2 },
            Position { x: board_width / 2 - 1, y: board_height / 2 },
            Position { x: board_width / 2 - 2, y: board_height / 2 },
        ];
        let food = Position { x: board_width / 4, y: board_height / 4 };

        Self {
            running: true,
            snake,
            direction: Direction::Right,
            next_direction: Direction::Right,
            food,
            score: 0,
            game_over: false,
            board_width,
            board_height,
            events: EventHandler::new(),
        }
    }
}

impl App {
    /// Constructs a new instance of [`App`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Run the application's main loop.
    pub fn run(mut self, mut terminal: DefaultTerminal) -> color_eyre::Result<()> {
        while self.running {
            terminal.draw(|frame| frame.render_widget(&self, frame.area()))?;
            self.handle_events()?;
        }
        Ok(())
    }

    pub fn handle_events(&mut self) -> color_eyre::Result<()> {
        match self.events.next()? {
            Event::Tick => subsecond::call(|| self.tick()),
            Event::Crossterm(event) => match event {
                crossterm::event::Event::Key(key_event)
                    if key_event.kind == crossterm::event::KeyEventKind::Press =>
                {
                    self.handle_key_event(key_event)?
                }
                _ => {}
            },
            Event::App(app_event) => match app_event {
                AppEvent::ChangeDirection(direction) => self.change_direction(direction),
                AppEvent::Restart => self.restart(),
                AppEvent::Quit => self.quit(),
            },
        }
        Ok(())
    }

    /// Handles the key events and updates the state of [`App`].
    pub fn handle_key_event(&mut self, key_event: KeyEvent) -> color_eyre::Result<()> {
        match key_event.code {
            KeyCode::Esc | KeyCode::Char('q') => self.events.send(AppEvent::Quit),
            KeyCode::Char('c' | 'C') if key_event.modifiers == KeyModifiers::CONTROL => {
                self.events.send(AppEvent::Quit)
            }
            KeyCode::Up | KeyCode::Char('w') => {
                self.events.send(AppEvent::ChangeDirection(Direction::Up))
            }
            KeyCode::Down | KeyCode::Char('s') => {
                self.events.send(AppEvent::ChangeDirection(Direction::Down))
            }
            KeyCode::Left | KeyCode::Char('a') => {
                self.events.send(AppEvent::ChangeDirection(Direction::Left))
            }
            KeyCode::Right | KeyCode::Char('d') => {
                self.events.send(AppEvent::ChangeDirection(Direction::Right))
            }
            KeyCode::Char('r') => self.events.send(AppEvent::Restart),
            // Other handlers you could add here.
            _ => {}
        }
        Ok(())
    }

    /// Handles the tick event of the terminal.
    ///
    /// The tick event is where you can update the state of your application with any logic that
    /// needs to be updated at a fixed frame rate. E.g. polling a server, updating an animation.
    pub fn tick(&mut self) {
        if self.game_over {
            return;
        }

        // Update direction from queued direction
        self.direction = self.next_direction;

        // Calculate new head position
        let head = self.snake[0];
        let new_head = match self.direction {
            Direction::Up => Position {
                x: head.x,
                y: if head.y == 0 { self.board_height - 1 } else { head.y - 1 },
            },
            Direction::Down => Position {
                x: head.x,
                y: (head.y + 1) % self.board_height,
            },
            Direction::Left => Position {
                x: if head.x == 0 { self.board_width - 1 } else { head.x - 1 },
                y: head.y,
            },
            Direction::Right => Position {
                x: (head.x + 1) % self.board_width,
                y: head.y,
            },
        };

        // Check collision with self
        if self.snake.contains(&new_head) {
            self.game_over = true;
            return;
        }

        // Move snake
        self.snake.insert(0, new_head);

        // Check if food was eaten
        if new_head == self.food {
            self.score += 10;
            self.spawn_food();
        } else {
            // Remove tail if no food was eaten
            self.snake.pop();
        }
    }

    /// Set running to false to quit the application.
    pub fn quit(&mut self) {
        self.running = false;
    }

    /// Change the direction of the snake.
    pub fn change_direction(&mut self, new_direction: Direction) {
        // Prevent 180-degree turns
        if new_direction != self.direction.opposite() {
            self.next_direction = new_direction;
        }
    }

    /// Restart the game.
    pub fn restart(&mut self) {
        *self = Self {
            events: std::mem::replace(&mut self.events, EventHandler::new()),
            ..Default::default()
        };
    }

    /// Spawn food at a random position.
    fn spawn_food(&mut self) {
        use std::time::{SystemTime, UNIX_EPOCH};

        // Simple pseudo-random number generation based on current time
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .subsec_nanos();

        loop {
            let x = (nanos % self.board_width as u32) as u16;
            let y = ((nanos / self.board_width as u32) % self.board_height as u32) as u16;
            let pos = Position { x, y };

            // Make sure food doesn't spawn on the snake
            if !self.snake.contains(&pos) {
                self.food = pos;
                break;
            }
            // If collision, try a different position by adding offset
            let offset = (nanos % 100) as u16;
            let x = (x + offset) % self.board_width;
            let y = (y + offset) % self.board_height;
            let pos = Position { x, y };
            if !self.snake.contains(&pos) {
                self.food = pos;
                break;
            }
        }
    }
}
