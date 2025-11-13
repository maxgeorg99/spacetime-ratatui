use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph, Widget},
};

use crate::app::App;

impl Widget for &App {
    /// Renders the user interface widgets.
    ///
    // This is where you add new widgets.
    // See the following resources:
    // - https://docs.rs/ratatui/latest/ratatui/widgets/index.html
    // - https://github.com/ratatui/ratatui/tree/master/examples
    fn render(self, area: Rect, buf: &mut Buffer) {
        // Split the area into header and game area
        let chunks = Layout::vertical([
            Constraint::Length(3), // Header
            Constraint::Min(0),    // Game area
        ])
        .split(area);

        // Render header with score
        let title = if self.game_over {
            format!(
                "Snake Game - GAME OVER! Score: {} | Press 'r' to restart or 'q' to quit",
                self.score
            )
        } else {
            format!(
                "Snake Game - Score: {} | Arrow keys/WASD to move, 'r' to restart, 'q' to quit",
                self.score
            )
        };

        let header = Block::bordered()
            .title(title)
            .title_alignment(Alignment::Center)
            .border_type(BorderType::Rounded)
            .style(if self.game_over {
                Style::default().fg(Color::Red)
            } else {
                Style::default().fg(Color::Green)
            });

        header.render(chunks[0], buf);

        // Render game board
        self.render_game_board(chunks[1], buf);
    }
}

impl App {
    fn render_game_board(&self, area: Rect, buf: &mut Buffer) {
        // Create a bordered block for the game area
        let game_block = Block::bordered()
            .border_type(BorderType::Double)
            .style(Style::default().fg(Color::White));

        let game_area = game_block.inner(area);
        game_block.render(area, buf);

        // Calculate cell size
        let cell_width = game_area.width / self.board_width;
        let cell_height = game_area.height / self.board_height;

        // Only render if cells are visible
        if cell_width == 0 || cell_height == 0 {
            return;
        }

        // Render snake
        for (i, segment) in self.snake.iter().enumerate() {
            let x = game_area.x + segment.x * cell_width;
            let y = game_area.y + segment.y * cell_height;

            // Make sure we're within bounds
            if x < game_area.x + game_area.width && y < game_area.y + game_area.height {
                let symbol = if i == 0 { "◉" } else { "●" }; // Head vs body
                let style = if i == 0 {
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::Green)
                };

                buf.set_string(x, y, symbol, style);
            }
        }

        // Render food
        let food_x = game_area.x + self.food.x * cell_width;
        let food_y = game_area.y + self.food.y * cell_height;

        if food_x < game_area.x + game_area.width && food_y < game_area.y + game_area.height {
            buf.set_string(
                food_x,
                food_y,
                "◆",
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            );
        }

        // Show game over message
        if self.game_over {
            let game_over_text = vec![
                Line::from(vec![Span::styled(
                    "GAME OVER!",
                    Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
                )]),
                Line::from(vec![Span::styled(
                    format!("Final Score: {}", self.score),
                    Style::default().fg(Color::Yellow),
                )]),
                Line::from(vec![Span::styled(
                    "Press 'r' to restart",
                    Style::default().fg(Color::White),
                )]),
            ];

            let game_over_paragraph = Paragraph::new(game_over_text)
                .alignment(Alignment::Center)
                .block(
                    Block::bordered()
                        .title("Game Over")
                        .title_alignment(Alignment::Center)
                        .border_type(BorderType::Thick)
                        .style(Style::default().fg(Color::Red).bg(Color::Black)),
                );

            // Center the game over message
            let popup_area = centered_rect(40, 30, area);
            game_over_paragraph.render(popup_area, buf);
        }
    }
}

/// Helper function to create a centered rectangle
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::vertical([
        Constraint::Percentage((100 - percent_y) / 2),
        Constraint::Percentage(percent_y),
        Constraint::Percentage((100 - percent_y) / 2),
    ])
    .split(r);

    Layout::horizontal([
        Constraint::Percentage((100 - percent_x) / 2),
        Constraint::Percentage(percent_x),
        Constraint::Percentage((100 - percent_x) / 2),
    ])
    .split(popup_layout[1])[1]
}
