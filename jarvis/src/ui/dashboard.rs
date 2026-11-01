use crate::{app::App, utils::format::format_bytes};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Gauge, Paragraph},
    Frame,
};

fn panel(f: &mut Frame, app: &App, area: Rect, title: &str) -> Rect {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(app.theme.secondary))
        .title(Span::styled(
            format!(" {} ", title),
            Style::default()
                .fg(app.theme.primary)
                .add_modifier(Modifier::BOLD),
        ));
    let inner = block.inner(area);
    f.render_widget(block, area);
    inner
}

fn percent(used: u64, total: u64) -> f64 {
    if total == 0 {
        0.0
    } else {
        (used as f64 / total as f64).clamp(0.0, 1.0)
    }
}

fn gauge(f: &mut Frame, app: &App, area: Rect, ratio: f64, label: String) {
    let ratio = if ratio.is_finite() {
        ratio.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let color = if ratio >= 0.9 {
        app.theme.danger
    } else if ratio >= 0.7 {
        app.theme.warning
    } else {
        app.theme.primary
    };
    f.render_widget(
        Gauge::default()
            .ratio(ratio)
            .label(label)
            .gauge_style(Style::default().fg(color).bg(app.theme.background))
            .use_unicode(true),
        area,
    );
}

pub fn overview(f: &mut Frame, app: &mut App, area: Rect) {
    if area.width < 64 {
        let rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(area);
        cpu(f, app, rows[0]);
        memory(f, app, rows[1]);
        return;
    }
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
        .split(area);
    let top = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(rows[0]);
    let bottom = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(rows[1]);
    cpu(f, app, top[0]);
    memory(f, app, top[1]);
    disks(f, app, bottom[0]);
    network(f, app, bottom[1]);
}

pub fn cpu(f: &mut Frame, app: &App, area: Rect) {
    let data = app.metrics.get_cpu_info();
    let inner = panel(
        f,
        app,
        area,
        &format!("CPU / {} cores", data.per_core.len()),
    );
    if inner.height == 0 {
        return;
    }
    gauge(
        f,
        app,
        Rect { height: 1, ..inner },
        data.usage as f64 / 100.0,
        format!("{:.1}% utilization", data.usage),
    );
    let available = inner.height.saturating_sub(2) as usize;
    let columns = if inner.width >= 64 { 2 } else { 1 };
    let visible = available * columns;
    let reserve = usize::from(data.per_core.len() > visible);
    let visible = available.saturating_sub(reserve) * columns;
    for (index, usage) in data.per_core.iter().take(visible).enumerate() {
        let width = inner.width / columns as u16;
        let rect = Rect::new(
            inner.x + (index % columns) as u16 * width,
            inner.y + 2 + (index / columns) as u16,
            width.saturating_sub(1),
            1,
        );
        gauge(
            f,
            app,
            rect,
            *usage as f64 / 100.0,
            format!("Core {:02}  {:5.1}%", index, usage),
        );
    }
    if reserve == 1 && available > 0 {
        f.render_widget(
            Paragraph::new(format!(
                "+ {} more cores · enlarge terminal to see all",
                data.per_core.len().saturating_sub(visible)
            ))
            .style(Style::default().fg(app.theme.secondary)),
            Rect::new(inner.x, inner.bottom() - 1, inner.width, 1),
        );
    }
}

pub fn memory(f: &mut Frame, app: &App, area: Rect) {
    let data = app.metrics.get_memory_info();
    let inner = panel(f, app, area, "MEMORY / RAM + swap");
    let ratio = percent(data.used, data.total);
    let text = vec![
        Line::from(vec![
            Span::styled(
                format!("{}", format_bytes(data.used)),
                Style::default()
                    .fg(app.theme.text)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(format!(" used / {} total", format_bytes(data.total))),
        ]),
        Line::from(""),
        Line::from(""),
        Line::from(format!("{} available", format_bytes(data.available))),
        Line::from(""),
        Line::from(if data.swap_total == 0 {
            "Swap disabled".into()
        } else {
            format!(
                "Swap  {} / {}",
                format_bytes(data.swap_used),
                format_bytes(data.swap_total)
            )
        }),
    ];
    f.render_widget(
        Paragraph::new(text).style(Style::default().fg(app.theme.text)),
        inner,
    );
    if inner.height > 2 {
        gauge(
            f,
            app,
            Rect::new(inner.x, inner.y + 2, inner.width, 1),
            ratio,
            format!("{:.1}%", ratio * 100.0),
        );
    }
}

fn disks(f: &mut Frame, app: &App, area: Rect) {
    let inner = panel(f, app, area, "STORAGE / mounted volumes");
    let mut disks = app.metrics.get_disk_info();
    disks.sort_by_key(|d| (d.mount_point != "/", d.mount_point.clone()));
    if disks.is_empty() {
        f.render_widget(Paragraph::new("No mounted volumes available"), inner);
        return;
    }
    for (i, disk) in disks
        .iter()
        .take((inner.height as usize + 1) / 3)
        .enumerate()
    {
        let y = inner.y + i as u16 * 3;
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(
                    disk.mount_point.clone(),
                    Style::default()
                        .fg(app.theme.text)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(format!(
                    "  {} / {}",
                    format_bytes(disk.used),
                    format_bytes(disk.total)
                )),
            ])),
            Rect::new(inner.x, y, inner.width, 1),
        );
        if y + 1 < inner.bottom() {
            let ratio = percent(disk.used, disk.total);
            gauge(
                f,
                app,
                Rect::new(inner.x, y + 1, inner.width, 1),
                ratio,
                format!("{:.0}% used", ratio * 100.0),
            );
        }
    }
}

fn network(f: &mut Frame, app: &mut App, area: Rect) {
    let inner = panel(f, app, area, "NETWORK / traffic + connections");
    let data = app.metrics.get_network_info();
    let lines = vec![
        Line::from(vec![
            Span::styled("RECEIVED  ", Style::default().fg(app.theme.primary)),
            Span::raw(format_bytes(data.received)),
        ]),
        Line::from(vec![
            Span::styled("SENT      ", Style::default().fg(app.theme.accent)),
            Span::raw(format_bytes(data.sent)),
        ]),
        Line::from(""),
        Line::from(format!(
            "{} visible connections",
            app.network_connections.len()
        )),
        Line::from(""),
        Line::from(Span::styled(
            "Tab to Network for connection details",
            Style::default().fg(app.theme.secondary),
        )),
    ];
    f.render_widget(
        Paragraph::new(lines).style(Style::default().fg(app.theme.text)),
        inner,
    );
}
