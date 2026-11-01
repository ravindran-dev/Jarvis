use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    Frame,
};

use super::widgets;
use crate::app::{App, Screen};

pub fn render(f: &mut Frame, app: &mut App) {
    let size = f.size();

    use ratatui::{style::Style, widgets::Block};
    f.render_widget(
        Block::default().style(Style::default().fg(app.theme.text).bg(app.theme.background)),
        size,
    );
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(2),
            Constraint::Length(2),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(size);
    widgets::render_top_header(f, app, chunks[0]);
    widgets::render_navigation(f, app, chunks[1]);

    match app.current_screen {
        Screen::Overview => render_overview_screen(f, app, chunks[2]),
        Screen::Cpu => render_cpu_screen(f, app, chunks[2]),
        Screen::Memory => render_memory_screen(f, app, chunks[2]),
        Screen::Storage => crate::ui::storage::render(f, app, chunks[2]),
        Screen::Processes => crate::ui::processes::render(f, app, chunks[2]),
        Screen::Network => crate::ui::network::render(f, app, chunks[2]),
        Screen::Services => crate::ui::services::render(f, app, chunks[2]),
        Screen::Users => crate::ui::users::render(f, app, chunks[2]),
        Screen::Settings => crate::ui::settings::render(f, app, chunks[2]),
        _ => render_placeholder_screen(f, "NOT IMPLEMENTED", chunks[2]),
    }

    widgets::render_status_bar(f, app, chunks[3]);

    if app.confirm_action != crate::app::ConfirmAction::None {
        render_confirm_popup(f, app, size);
    }
}

fn render_overview_screen(f: &mut Frame, app: &mut App, area: Rect) {
    super::dashboard::overview(f, app, area);
}

fn render_cpu_screen(f: &mut Frame, app: &mut App, area: Rect) {
    super::dashboard::cpu(f, app, area);
}

fn render_memory_screen(f: &mut Frame, app: &mut App, area: Rect) {
    super::dashboard::memory(f, app, area);
}

fn render_placeholder_screen(f: &mut Frame, title: &str, area: Rect) {
    use ratatui::layout::Alignment;
    use ratatui::style::{Color, Modifier, Style};
    use ratatui::text::Span;
    use ratatui::widgets::{Block, BorderType, Borders, Paragraph};

    let paragraph = Paragraph::new("Screen under development or removed.")
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .title(Span::styled(
                    format!(" {} ", title),
                    Style::default()
                        .add_modifier(Modifier::BOLD)
                        .fg(Color::Yellow),
                ))
                .borders(Borders::ALL)
                .border_type(BorderType::Plain),
        );
    f.render_widget(paragraph, area);
}

fn render_confirm_popup(f: &mut Frame, app: &App, area: Rect) {
    use crate::app::ConfirmAction;
    use ratatui::layout::{Alignment, Constraint, Direction, Layout};
    use ratatui::style::{Color, Modifier, Style};
    use ratatui::text::{Line, Span};
    use ratatui::widgets::{Block, BorderType, Borders, Clear, Paragraph};

    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(40),
            Constraint::Length(6),
            Constraint::Percentage(40),
        ])
        .split(area);

    let popup_chunk = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(25),
            Constraint::Percentage(50),
            Constraint::Percentage(25),
        ])
        .split(popup_layout[1])[1];

    let (title_text, action_text, target_name) = match &app.confirm_action {
        ConfirmAction::KillProcess(p, n) => (
            " CONFIRM TERMINATION ",
            "Kill process",
            format!("{} (PID {})", n, p),
        ),
        ConfirmAction::ServiceAction(action, name) => {
            let title = match action.as_str() {
                "start" => " START SERVICE ",
                "stop" => " STOP SERVICE ",
                "restart" => " RESTART SERVICE ",
                "enable" => " ENABLE SERVICE ",
                "disable" => " DISABLE SERVICE ",
                _ => " SERVICE ACTION ",
            };
            (title, action.as_str(), name.clone())
        }
        _ => return,
    };

    let text = vec![
        Line::from(vec![
            Span::styled(format!("{} ", action_text), Style::default()),
            Span::styled(
                target_name,
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("?", Style::default()),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                "[y] Yes",
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("    "),
            Span::styled(
                "[n] No",
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            ),
        ]),
    ];

    let paragraph = Paragraph::new(text).alignment(Alignment::Center).block(
        Block::default()
            .title(Span::styled(
                title_text,
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            ))
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(Color::Red)),
    );

    f.render_widget(Clear, popup_chunk);
    f.render_widget(paragraph, popup_chunk);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::{ExecutionEngine, SessionContext};
    use jarvis_core::{cmdlang::ActionRegistry, events::EventBus};
    use ratatui::{backend::TestBackend, Terminal};
    use std::sync::{Arc, Mutex};

    #[test]
    fn responsive_dashboard_and_screen_navigation() {
        let engine =
            ExecutionEngine::new(Arc::new(Mutex::new(ActionRegistry::new())), EventBus::new());
        let mut app = App::new(engine, SessionContext::default(), Screen::Overview).unwrap();
        for (width, height) in [(120, 32), (80, 24), (40, 16), (20, 8), (1, 1)] {
            let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
            terminal.draw(|f| render(f, &mut app)).unwrap();
            if width >= 80 {
                let buffer = terminal.backend().buffer();
                let text: String = buffer.content.iter().map(|cell| cell.symbol()).collect();
                for label in ["JARVIS", "CPU /", "MEMORY /", "STORAGE /", "NETWORK /"] {
                    assert!(text.contains(label), "Missing {label} at {width}x{height}");
                }
            }
        }
        let mut screen = Screen::Overview;
        for _ in 0..9 {
            assert_eq!(screen.next().previous(), screen);
            screen = screen.next();
            assert!(!matches!(
                screen,
                Screen::Commands | Screen::Events | Screen::Help
            ));
        }
        assert_eq!(screen, Screen::Overview);
    }
}
