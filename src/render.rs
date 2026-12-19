use crate::board::{HEIGHT, WIDTH};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
pub fn draw(
    frame: &mut Frame,
    board: &[[u8; WIDTH]; HEIGHT],
    piece: &[(usize, usize); 4],
    lines: usize,
    level: usize,
    score: usize,
    paused: bool,
    game_over: bool,
) {
    let area = frame.area();
    let rows = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).split(area);
    let status = if game_over {
        "  GAME OVER - r restarts"
    } else if paused {
        "  PAUSED"
    } else {
        ""
    };
    frame.render_widget(
        Paragraph::new(format!(
            "lines: {}  level: {}  score: {}{}",
            lines, level, score, status
        )),
        rows[0],
    );
    let mut text = Vec::new();
    for y in 0..HEIGHT {
        let mut cells = Vec::new();
        for x in 0..WIDTH {
            let filled = board[y][x] != 0 || piece.contains(&(x, y));
            let style = if filled {
                Style::default().fg(Color::Cyan)
            } else {
                Style::default().fg(Color::DarkGray)
            };
            cells.push(Span::styled(if filled { "##" } else { "  " }, style));
        }
        text.push(Line::from(cells));
    }
    let block = Block::default().borders(Borders::ALL).title("trp");
    frame.render_widget(Paragraph::new(text).block(block), rows[1]);
}
