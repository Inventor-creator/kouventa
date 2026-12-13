use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
};

use crate::{App, Field, Screen};

pub fn draw(frame: &mut Frame, app: &mut App) {
    match app.mode {
        Screen::Login | Screen::Register => draw_auth(frame, app),
        Screen::Rooms => draw_rooms(frame, app),
        Screen::Chat => draw_chat(frame, app),
        Screen::Invites => draw_invites(frame, app),
        Screen::InviteUser => draw_invite_user(frame, app),
        Screen::CreateRoom => draw_create_room(frame, app),
    }
    if app.menu.is_some() {
        draw_menu(frame, app);
    }
}

fn draw_chat(frame: &mut Frame, app: &mut App) {
    let areas = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(1),
        Constraint::Length(3),
        Constraint::Length(1),
    ])
    .split(frame.area());
    let color = if app.connected {
        Color::Green
    } else {
        Color::Yellow
    };
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            " AXUM / CHAT  ".cyan().bold(),
            format!(
                "{} • {}  ",
                app.username,
                app.room.as_ref().map_or("", |room| room.name.as_str())
            )
            .white(),
            app.status.as_str().fg(color),
        ]))
        .block(Block::default().borders(Borders::BOTTOM)),
        areas[0],
    );
    let width = areas[1].width.saturating_sub(2).max(1) as usize;
    let lines: Vec<_> = app
        .messages
        .iter()
        .flat_map(|message| message_lines(message, &app.username, width))
        .collect();
    let height = areas[1].height.saturating_sub(2) as usize;
    let max_scroll = lines.len().saturating_sub(height);
    app.viewport.width = width;
    app.viewport.height = height;
    app.viewport.max_scroll = max_scroll;
    app.scroll = app.scroll.min(max_scroll);
    if app.scroll == 0 {
        app.clear_unread();
    }
    let start = max_scroll.saturating_sub(app.scroll);
    let visible: Vec<_> = lines.into_iter().skip(start).take(height).collect();
    let history = app.room.as_ref().and_then(|room| app.history.get(&room.id));
    let title = if history.is_some_and(|history| history.loading) {
        " Messages • loading history… ".to_string()
    } else if let Some(error) = history.and_then(|history| history.error.as_ref()) {
        format!(" Messages • {error} ")
    } else {
        format!(
            " Messages • {}{} ",
            if app.scroll == 0 {
                "live"
            } else {
                "scrollback"
            },
            if history.is_some_and(|history| history.exhausted) {
                " • start of history"
            } else {
                ""
            }
        )
    };
    frame.render_widget(
        Paragraph::new(if app.messages.is_empty() {
            vec![Line::from("No messages loaded yet.").dark_gray()]
        } else {
            visible
        })
        .block(
            Block::bordered()
                .title(title)
                .border_style(Style::default().fg(Color::DarkGray)),
        ),
        areas[1],
    );
    // Draw on the history block's bottom border, directly above the composer.
    // This does not steal a content row when the indicator appears/disappears,
    // so the same message remains anchored in the viewport.
    let unread = app.unread();
    if unread > 0 && areas[1].height >= 2 && areas[1].width > 2 {
        frame.render_widget(
            Paragraph::new(format!(
                "↓ {unread} unread message{}",
                if unread == 1 { "" } else { "s" }
            ))
            .alignment(Alignment::Center)
            .yellow()
            .bold(),
            Rect::new(
                areas[1].x + 1,
                areas[1].y + areas[1].height - 1,
                areas[1].width - 2,
                1,
            ),
        );
    }
    let input_width = areas[2].width.saturating_sub(2).max(1) as usize;
    let mut draft = String::new();
    let mut used = 0;
    for c in app.input.chars().rev() {
        let w = ratatui::text::Span::raw(c.to_string()).width();
        if used + w >= input_width {
            break;
        }
        draft.insert(0, c);
        used += w;
    }
    frame.render_widget(
        Paragraph::new(draft).wrap(Wrap { trim: false }).block(
            Block::bordered()
                .title(" Message • Enter to send ")
                .border_style(Style::default().fg(Color::Cyan)),
        ),
        areas[2],
    );
    if app.menu.is_none() && areas[2].width > 2 && areas[2].height > 2 {
        frame.set_cursor_position((areas[2].x + 1 + used as u16, areas[2].y + 1));
    }
    frame.render_widget(
        Paragraph::new(format!(
            " Ctrl-P actions{} • Ctrl+U/D scroll • End latest • Esc rooms | {}",
            if app.can_invite() {
                " • Ctrl+N invite"
            } else {
                ""
            },
            app.server,
        ))
        .dark_gray(),
        areas[3],
    );
}

fn draw_rooms(frame: &mut Frame, app: &App) {
    let areas = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(1),
        Constraint::Length(3),
    ])
    .split(frame.area());
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            " AXUM / CHAT  ".cyan().bold(),
            format!("{} • My chatrooms", app.username).white(),
        ]))
        .block(Block::default().borders(Borders::BOTTOM)),
        areas[0],
    );
    let pending = if app.invites.busy {
        "Invites: loading…".to_string()
    } else if app.invites.loaded {
        format!("Pending invites: {} [I]", app.invites.rooms.len())
    } else {
        "Invites: unavailable [I]".to_string()
    };
    let badge_width = (pending.chars().count() as u16 + 2).min(areas[0].width);
    frame.render_widget(
        Paragraph::new(pending).alignment(Alignment::Right).cyan(),
        Rect::new(
            areas[0].right().saturating_sub(badge_width),
            areas[0].y + 1.min(areas[0].height.saturating_sub(1)),
            badge_width,
            areas[0].height.min(1),
        ),
    );
    let height = areas[1].height.saturating_sub(2) as usize;
    let start = app.selected.saturating_sub(height.saturating_sub(1));
    let visible = app.visible_rooms();
    let lines: Vec<Line> = if app.rooms_loading {
        vec![Line::from("Loading your chatrooms…").yellow()]
    } else if app.rooms_error && app.rooms.is_empty() {
        vec![Line::from("Could not load chatrooms. Press R to retry.").yellow()]
    } else if visible.is_empty() {
        vec![
            Line::from(if app.room_search.is_empty() {
                "No chatrooms to display. Press R to refresh."
            } else {
                "No matching chatrooms. Clear search to show all."
            })
            .dark_gray(),
        ]
    } else {
        visible
            .iter()
            .enumerate()
            .skip(start)
            .take(height)
            .map(|(index, &room_index)| {
                let room = &app.rooms[room_index];
                let line = Line::from(format!(
                    "{} {}",
                    if index == app.selected { "›" } else { " " },
                    room.name
                ));
                if index == app.selected {
                    line.cyan().bold()
                } else {
                    line
                }
            })
            .collect()
    };
    frame.render_widget(
        Paragraph::new(lines).block(
            Block::bordered()
                .title(" My chatrooms ")
                .border_style(Style::default().fg(Color::DarkGray)),
        ),
        areas[1],
    );
    frame.render_widget(
        Paragraph::new(if app.searching_rooms {
            format!(
                " Search: {}_\n Type to filter • Enter/Esc done • Ctrl-U clear • Ctrl+: / Ctrl-P actions",
                app.room_search
            )
        } else {
            format!(
                " {}\n ↑/↓ select • Enter open • C create • I invites • R refresh • Ctrl-P actions",
                app.status
            )
        }),
        areas[2],
    );
    if app.searching_rooms && app.menu.is_none() && areas[2].height > 0 {
        frame.set_cursor_position((
            areas[2].x
                + 9
                + app
                    .room_search
                    .chars()
                    .count()
                    .min(areas[2].width.saturating_sub(10) as usize) as u16,
            areas[2].y,
        ));
    }
}

fn draw_create_room(frame: &mut Frame, app: &App) {
    let areas = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(3),
        Constraint::Min(1),
        Constraint::Length(2),
    ])
    .split(frame.area());
    frame.render_widget(
        Paragraph::new(" AXUM / CHAT • Create chatroom ".cyan().bold())
            .block(Block::default().borders(Borders::BOTTOM)),
        areas[0],
    );
    let width = areas[1].width.saturating_sub(2) as usize;
    let name: String = app
        .create
        .name
        .chars()
        .rev()
        .take(width)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    frame.render_widget(
        Paragraph::new(name.clone()).block(
            Block::bordered()
                .title(" Chatroom name ")
                .border_style(Style::default().fg(Color::Cyan)),
        ),
        areas[1],
    );
    frame.render_widget(
        Paragraph::new(if app.create.status.is_empty() {
            "Create a room. You will be its creator and can invite other users."
        } else {
            app.create.status.as_str()
        })
        .wrap(Wrap { trim: false }),
        areas[2],
    );
    frame.render_widget(
        Paragraph::new("Enter create • Esc chatrooms • Ctrl-L logout\nCtrl+: / Ctrl-P actions")
            .dark_gray(),
        areas[3],
    );
    if !app.create.busy && app.menu.is_none() && areas[1].width > 2 && areas[1].height > 2 {
        frame.set_cursor_position((
            areas[1].x + 1 + (name.chars().count() as u16).min(areas[1].width - 2),
            areas[1].y + 1,
        ));
    }
}

fn draw_invites(frame: &mut Frame, app: &App) {
    let areas = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(1),
        Constraint::Length(3),
    ])
    .split(frame.area());
    frame.render_widget(
        Paragraph::new(" AXUM / CHAT • Pending invites ".cyan().bold())
            .block(Block::default().borders(Borders::BOTTOM)),
        areas[0],
    );
    let height = areas[1].height.saturating_sub(2) as usize;
    let start = app
        .invites
        .selected
        .saturating_sub(height.saturating_sub(1));
    let lines: Vec<Line> = if app.invites.busy {
        vec![Line::from(app.invites.status.as_str()).yellow()]
    } else if app.invites.rooms.is_empty() {
        vec![
            Line::from(if app.invites.loaded {
                "No pending invites."
            } else {
                "Invites unavailable. Press R to retry."
            })
            .dark_gray(),
        ]
    } else {
        app.invites
            .rooms
            .iter()
            .enumerate()
            .skip(start)
            .take(height)
            .map(|(index, room)| {
                let line = Line::from(format!(
                    "{} {}",
                    if index == app.invites.selected {
                        "›"
                    } else {
                        " "
                    },
                    room.name
                ));
                if index == app.invites.selected {
                    line.cyan().bold()
                } else {
                    line
                }
            })
            .collect()
    };
    frame.render_widget(
        Paragraph::new(lines).block(Block::bordered().title(" Pending invites ")),
        areas[1],
    );
    frame.render_widget(
        Paragraph::new(format!(
            "{}\n↑/↓ select • Enter accept • R refresh • Esc rooms • Ctrl-P actions",
            app.invites.status,
        )),
        areas[2],
    );
}

fn draw_invite_user(frame: &mut Frame, app: &App) {
    let areas = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(3),
        Constraint::Min(1),
        Constraint::Length(2),
    ])
    .split(frame.area());
    let room = app.room.as_ref().map_or("", |room| room.name.as_str());
    frame.render_widget(
        Paragraph::new(
            format!(" AXUM / CHAT • Invite someone to {room}")
                .cyan()
                .bold(),
        )
        .block(Block::default().borders(Borders::BOTTOM)),
        areas[0],
    );
    let width = areas[1].width.saturating_sub(2) as usize;
    let username: String = app
        .invites
        .username
        .chars()
        .rev()
        .take(width)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    frame.render_widget(
        Paragraph::new(username.clone()).block(
            Block::bordered()
                .title(" Username to invite ")
                .border_style(Style::default().fg(Color::Cyan)),
        ),
        areas[1],
    );
    frame.render_widget(
        Paragraph::new(app.invites.status.as_str()).wrap(Wrap { trim: false }),
        areas[2],
    );
    frame.render_widget(
        Paragraph::new(
            "Enter send invite • Esc back to chat\nCtrl+: / Ctrl-P actions • Ctrl-L logout",
        )
        .dark_gray(),
        areas[3],
    );
    if !app.invites.busy && app.menu.is_none() && areas[1].width > 2 && areas[1].height > 2 {
        frame.set_cursor_position((
            areas[1].x + 1 + (username.chars().count() as u16).min(areas[1].width - 2),
            areas[1].y + 1,
        ));
    }
}

fn draw_menu(frame: &mut Frame, app: &App) {
    let menu = app.menu.as_ref().expect("menu is open");
    let area = frame.area();
    if area.width == 0 || area.height == 0 {
        return;
    }
    let width = area.width.min(56);
    let height = area
        .height
        .min((menu.entries.len() as u16).saturating_add(2).max(3));
    let popup = Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    );
    frame.render_widget(Clear, popup);
    let visible_height = height.saturating_sub(2) as usize;
    let start = menu
        .selected
        .saturating_sub(visible_height.saturating_sub(1));
    let available = app.commands();
    let lines: Vec<_> = menu
        .entries
        .iter()
        .enumerate()
        .skip(start)
        .take(visible_height)
        .map(|(index, entry)| {
            let enabled = available
                .iter()
                .any(|current| current.action == entry.action);
            let text = format!(
                "{} {}  [{}]{}",
                if index == menu.selected { "›" } else { " " },
                entry.label,
                entry.shortcut,
                if enabled { "" } else { " (unavailable)" },
            );
            let line = Line::from(text);
            if !enabled {
                line.dark_gray()
            } else if index == menu.selected {
                line.cyan().bold()
            } else {
                line
            }
        })
        .collect();
    frame.render_widget(
        Paragraph::new(lines).block(
            Block::bordered()
                .title(" Actions • ↑/↓ Enter • Esc close ")
                .border_style(Style::default().fg(Color::Cyan)),
        ),
        popup,
    );
    if visible_height > 0 && width > 2 {
        frame.set_cursor_position((popup.x + 1, popup.y + 1 + (menu.selected - start) as u16));
    }
}

pub(crate) fn message_lines(message: &str, username: &str, width: usize) -> Vec<Line<'static>> {
    // The server broadcasts "username: message", including to the sender.
    let own = !username.is_empty() && message.starts_with(&format!("{username}: "));
    let alignment = if own {
        Alignment::Right
    } else {
        Alignment::Left
    };
    let mut lines = Vec::new();
    let mut line = String::new();
    let mut used = 0;
    // Pre-wrap so scrollback counts displayed lines, including wide Unicode.
    for c in message.chars() {
        let char_width = ratatui::text::Span::raw(c.to_string()).width();
        if used + char_width > width && !line.is_empty() {
            lines.push(Line::from(std::mem::take(&mut line)).alignment(alignment));
            used = 0;
        }
        line.push(c);
        used += char_width;
    }
    lines.push(Line::from(line).alignment(alignment));
    lines
}

fn draw_auth(frame: &mut Frame, app: &App) {
    let areas = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(3),
        Constraint::Length(3),
        Constraint::Length(3),
        Constraint::Length(3),
        Constraint::Min(1),
    ])
    .split(frame.area());
    let title = if app.mode == Screen::Login {
        " Log in "
    } else {
        " Register "
    };
    frame.render_widget(
        Paragraph::new(" AXUM / CHAT ".cyan().bold())
            .block(Block::default().borders(Borders::BOTTOM)),
        areas[0],
    );
    frame.render_widget(Paragraph::new(title).bold(), areas[1]);
    let fields = [
        (
            " Username ",
            app.username.clone(),
            Field::Username,
            areas[2],
        ),
        (
            " Password ",
            "*".repeat(app.password.chars().count()),
            Field::Password,
            areas[3],
        ),
        (
            " Confirm password ",
            "*".repeat(app.confirm.chars().count()),
            Field::Confirm,
            areas[4],
        ),
    ];
    for (label, value, field, area) in fields {
        if app.mode == Screen::Login && matches!(field, Field::Confirm) {
            continue;
        }
        let active = std::mem::discriminant(&app.field) == std::mem::discriminant(&field);
        frame.render_widget(
            Paragraph::new(value.clone()).block(Block::bordered().title(label).border_style(
                Style::default().fg(if active { Color::Cyan } else { Color::DarkGray }),
            )),
            area,
        );
        if active && !app.loading && app.menu.is_none() && area.width > 2 && area.height > 2 {
            frame.set_cursor_position((
                area.x + 1 + (value.chars().count() as u16).min(area.width - 2),
                area.y + 1,
            ));
        }
    }
    frame.render_widget(
        Paragraph::new(format!(
            "{}\nTab: next field • Enter: submit • Ctrl-R: {} • Ctrl+: / Ctrl-P actions\n{}",
            app.status,
            if app.mode == Screen::Login {
                "register"
            } else {
                "log in"
            },
            app.server,
        ))
        .fg(if app.loading {
            Color::Yellow
        } else {
            Color::White
        }),
        areas[5],
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};
    use std::collections::VecDeque;

    #[test]
    fn composer_stays_below_history_and_small_terminals_render() {
        for (width, height) in [(80, 24), (20, 8), (1, 1)] {
            let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("terminal");
            let mut app = App {
                username: "alice".into(),
                server: "localhost".into(),
                mode: Screen::Chat,
                field: Field::Username,
                password: String::new(),
                confirm: String::new(),
                loading: false,
                session: None,
                rooms: Vec::new(),
                selected: 0,
                rooms_loading: false,
                rooms_error: false,
                room_search: String::new(),
                searching_rooms: false,
                room: None,
                input: "draft".into(),
                messages: VecDeque::from(["alice: hello".into()]),
                status: "Connected".into(),
                connected: true,
                scroll: 0,
                viewport: Default::default(),
                room_messages: Default::default(),
                history: Default::default(),
                invites: Default::default(),
                create: Default::default(),
                created_rooms: Default::default(),
                menu: None,
            };
            terminal.draw(|f| draw(f, &mut app)).expect("render");
            if width == 80 {
                let buffer = terminal.backend().buffer();
                let row = |y| {
                    (0..width)
                        .map(|x| buffer[(x, y)].symbol())
                        .collect::<String>()
                };
                assert!(row(4).contains("alice: hello"));
                assert!(row(21).contains("draft"));
                for n in 0..40 {
                    app.push(format!("bob: line {n}"));
                }
                terminal.draw(|f| draw(f, &mut app)).expect("render");
                app.activate(crate::Action::ScrollUp);
                terminal.draw(|f| draw(f, &mut app)).expect("render");
                let top_before = (1..79)
                    .map(|x| terminal.backend().buffer()[(x, 4)].symbol())
                    .collect::<String>();
                // A long live message adds multiple rendered lines.
                app.push(format!("bob: {}", "new ".repeat(80)));
                terminal.draw(|f| draw(f, &mut app)).expect("render");
                let top_after = (1..79)
                    .map(|x| terminal.backend().buffer()[(x, 4)].symbol())
                    .collect::<String>();
                assert_eq!(top_before, top_after);
                assert_eq!(app.input, "draft");
                app.scroll = 0;
                app.push("bob: following again".into());
                terminal.draw(|f| draw(f, &mut app)).expect("render");
                assert_eq!(app.scroll, 0);
                let last_line = (1..79)
                    .map(|x| terminal.backend().buffer()[(x, 18)].symbol())
                    .collect::<String>();
                assert!(last_line.contains("following again"));
            }
        }
    }

    #[test]
    fn own_messages_align_right_and_other_messages_align_left() {
        let mut terminal = Terminal::new(TestBackend::new(40, 16)).expect("terminal");
        let mut app = App {
            username: "alice".into(),
            server: "localhost".into(),
            mode: Screen::Chat,
            field: Field::Username,
            password: String::new(),
            confirm: String::new(),
            loading: false,
            session: None,
            rooms: Vec::new(),
            selected: 0,
            rooms_loading: false,
            rooms_error: false,
            room_search: String::new(),
            searching_rooms: false,
            room: None,
            input: String::new(),
            messages: VecDeque::from([
                "alice: hello".into(),
                "bob: hello".into(),
                "alice: 1234567890123456789012345678901234567890".into(),
            ]),
            status: "Connected".into(),
            connected: true,
            scroll: 0,
            viewport: Default::default(),
            room_messages: Default::default(),
            history: Default::default(),
            invites: Default::default(),
            create: Default::default(),
            created_rooms: Default::default(),
            menu: None,
        };
        terminal.draw(|f| draw(f, &mut app)).expect("render");
        let buffer = terminal.backend().buffer();
        let row = |y| (0..40).map(|x| buffer[(x, y)].symbol()).collect::<String>();
        assert!(row(4).find("alice: hello").unwrap() > 20);
        assert!(row(5).find("bob: hello").unwrap() < 10);
        // Both wrapped lines retain the sender's alignment.
        assert!(row(6).find("alice: 123").unwrap() < 10);
        assert!(row(7).find("890").unwrap() > 1);
    }

    #[test]
    fn room_list_renders_empty_error_and_selection() {
        let mut terminal = Terminal::new(TestBackend::new(80, 18)).expect("terminal");
        let mut app = App {
            username: "alice".into(),
            server: "localhost".into(),
            mode: Screen::Rooms,
            field: Field::Username,
            password: String::new(),
            confirm: String::new(),
            loading: false,
            session: None,
            rooms: Vec::new(),
            selected: 0,
            rooms_loading: false,
            rooms_error: false,
            room_search: String::new(),
            searching_rooms: false,
            room: None,
            input: String::new(),
            messages: VecDeque::new(),
            status: String::new(),
            connected: false,
            scroll: 0,
            viewport: Default::default(),
            room_messages: Default::default(),
            history: Default::default(),
            invites: Default::default(),
            create: Default::default(),
            created_rooms: Default::default(),
            menu: None,
        };
        let row = |terminal: &Terminal<TestBackend>, y| {
            (0..80)
                .map(|x| terminal.backend().buffer()[(x, y)].symbol())
                .collect::<String>()
        };
        terminal.draw(|f| draw(f, &mut app)).unwrap();
        assert!(row(&terminal, 4).contains("No chatrooms"));
        app.rooms_error = true;
        terminal.draw(|f| draw(f, &mut app)).unwrap();
        assert!(row(&terminal, 4).contains("Could not load"));
        app.rooms_error = false;
        app.rooms.push(crate::network::Room {
            id: uuid::Uuid::nil(),
            name: "Friends".into(),
        });
        terminal.draw(|f| draw(f, &mut app)).unwrap();
        assert!(row(&terminal, 4).contains("Friends"));
        app.invites.loaded = true;
        app.invites.rooms = app.rooms.clone();
        terminal.draw(|f| draw(f, &mut app)).unwrap();
        assert!(row(&terminal, 1).contains("Pending invites: 1 [I]"));
        app.mode = Screen::Invites;
        terminal.draw(|f| draw(f, &mut app)).unwrap();
        assert!(row(&terminal, 4).contains("Friends"));
    }

    #[test]
    fn action_popup_renders_on_every_screen_even_when_small() {
        let mut app = App {
            username: "alice".into(),
            server: "localhost".into(),
            mode: Screen::Login,
            field: Field::Password,
            password: "secret".into(),
            confirm: String::new(),
            loading: false,
            session: None,
            rooms: Vec::new(),
            selected: 0,
            rooms_loading: false,
            rooms_error: false,
            room_search: String::new(),
            searching_rooms: false,
            room: None,
            input: "draft".into(),
            messages: VecDeque::new(),
            status: String::new(),
            connected: false,
            scroll: 0,
            viewport: Default::default(),
            room_messages: Default::default(),
            history: Default::default(),
            invites: Default::default(),
            create: Default::default(),
            created_rooms: Default::default(),
            menu: None,
        };
        for mode in [
            Screen::Login,
            Screen::Register,
            Screen::Rooms,
            Screen::Chat,
            Screen::Invites,
            Screen::InviteUser,
            Screen::CreateRoom,
        ] {
            app.mode = mode;
            app.menu = Some(crate::Menu {
                entries: app.commands(),
                selected: 0,
            });
            for (width, height) in [(80, 24), (20, 8), (1, 1)] {
                let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
                terminal.draw(|frame| draw(frame, &mut app)).unwrap();
                if width == 80 {
                    let buffer = terminal.backend().buffer();
                    let rendered = (0..height)
                        .flat_map(|y| (0..width).map(move |x| buffer[(x, y)].symbol().to_string()))
                        .collect::<String>();
                    assert!(rendered.contains("Actions"));
                }
            }
        }
        assert_eq!(app.input, "draft");
        assert_eq!(app.password, "secret");
    }
}
