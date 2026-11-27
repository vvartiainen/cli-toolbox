use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, List, ListItem, ListState, Padding, Paragraph, Wrap};

use super::app::{App, Category, PickerState, ResultState, Screen};

/// Rows used by the launcher below the shell prompt.
pub(super) const HEIGHT: u16 = 12;

const ACCENT: Color = Color::Cyan;
const HELP_SEARCH: &str = "↑↓ move · ⏎ run · F1/? help · esc back";
const HELP_PICKER: &str = "type to filter · ⏎ select · F5 refresh · F1/? help · esc back";
const HELP_RESULT: &str = "↑↓ scroll · ⏎/esc back · F1/? help";
const HELP_OVERLAY: &str = "any key closes help";

/// Update viewport-dependent state before drawing, including after a resize.
pub(super) fn update_scroll_bounds(app: &mut App, area: Rect) {
    if let Screen::Result(result) = &mut app.screen {
        let inner = panel(Vec::new(), String::new(), "").inner(area);
        let [_, body] = result_layout(inner);
        result.scroll = result
            .scroll
            .min(max_scroll(&result_paragraph(result), body));
    }
}

fn max_scroll(paragraph: &Paragraph<'_>, area: Rect) -> u16 {
    paragraph
        .line_count(area.width)
        .saturating_sub(usize::from(area.height))
        .min(usize::from(u16::MAX)) as u16
}

fn result_layout(inner: Rect) -> [Rect; 2] {
    Layout::vertical([Constraint::Length(1), Constraint::Min(1)])
        .spacing(1)
        .areas(inner)
}

pub(crate) fn draw(frame: &mut Frame<'_>, app: &App) {
    if app.show_help {
        draw_help(frame, app);
        return;
    }
    match &app.screen {
        Screen::Home => draw_home(frame, app),
        Screen::Picker(picker) => draw_picker(frame, app, picker),
        Screen::Result(result) => draw_result(frame, result),
    }
}

/// The shared frame: a rounded border with the location on the left, context
/// on the right and key hints in the bottom border.
fn panel<'a>(title: Vec<Span<'a>>, context: String, help: &'a str) -> Block<'a> {
    let mut spans = vec![Span::raw(" ")];
    spans.extend(title);
    spans.push(Span::raw(" "));
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .padding(Padding::horizontal(1))
        .border_style(Style::new().fg(Color::DarkGray))
        .title_top(Line::from(spans))
        .title_bottom(Line::from(format!(" {help} ").dark_gray()));
    if context.is_empty() {
        return block;
    }
    block.title_top(Line::from(format!(" {} ", clean_text(&context)).dark_gray()).right_aligned())
}

fn breadcrumb(category: Category, page: &str) -> Vec<Span<'static>> {
    vec![
        Span::styled("cli-toolbox", Style::new().fg(ACCENT).bold()),
        " › ".dark_gray(),
        Span::raw(category.label()),
        " › ".dark_gray(),
        Span::styled(page.to_string(), Style::new().bold()),
    ]
}

fn tab_keys() -> String {
    let keys: Vec<String> = Category::ALL
        .iter()
        .map(|category| category.hotkey().to_string())
        .collect();
    keys.join("/")
}

fn home_help() -> String {
    format!(
        "{} [ ] tabs · 1/2 run · / search · F1/? help · q quit",
        tab_keys()
    )
}

/// Every key of the current screen, shown by `?` or F1.
fn help_entries(app: &App) -> Vec<(String, &'static str)> {
    let entry = |keys: &str, what| (keys.to_string(), what);
    let mut entries = match &app.screen {
        Screen::Home if app.searching => vec![
            entry("type", "search all actions"),
            entry("↑↓ ^P ^N", "move"),
            entry("PgUp PgDn", "move by page"),
            entry("Home End", "first / last"),
            entry("⏎", "run the action"),
            entry("^U", "clear the search"),
            entry("esc", "back to tabs"),
        ],
        Screen::Home => vec![
            entry(&tab_keys(), "go to tab"),
            entry("[ ] ←→ h l", "previous / next tab"),
            entry("1 / 2", "run the numbered action"),
            entry("↑↓ j k", "move"),
            entry("Home End", "first / last"),
            entry("⏎", "run the action"),
            entry("/", "search all actions"),
            entry("q esc", "quit"),
        ],
        Screen::Picker(_) => vec![
            entry("type", "filter the list"),
            entry("↑↓ ^P ^N", "move"),
            entry("PgUp PgDn", "move by page"),
            entry("Home End", "first / last"),
            entry("^U", "clear the filter"),
            entry("⏎", "select"),
            entry("F5", "refresh"),
            entry("esc", "back"),
        ],
        Screen::Result(_) => vec![entry("↑↓ PgUp PgDn", "scroll"), entry("⏎ esc", "back")],
    };
    entries.push(entry("^C", "quit at any point"));
    entries
}

fn draw_help(frame: &mut Frame<'_>, app: &App) {
    let area = frame.area();
    let block = panel(
        vec![
            Span::styled("cli-toolbox", Style::new().fg(ACCENT).bold()),
            " › ".dark_gray(),
            Span::styled("Keys", Style::new().bold()),
        ],
        String::new(),
        HELP_OVERLAY,
    );
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let entries = help_entries(app);
    let key_width = entries
        .iter()
        .map(|(keys, _)| keys.chars().count())
        .max()
        .unwrap_or_default();
    let line = |(keys, what): &(String, &str)| {
        Line::from(vec![
            Span::styled(format!("{keys:<key_width$}  "), Style::new().fg(ACCENT)),
            Span::raw(what.to_string()),
        ])
    };
    // Two columns keep every screen's keys inside the inline viewport.
    let rows = usize::from(inner.height.max(1));
    let columns: [Rect; 2] = if entries.len() > rows {
        Layout::horizontal([Constraint::Fill(1), Constraint::Fill(1)])
            .spacing(2)
            .areas(inner)
    } else {
        [inner, Rect::default()]
    };
    let (left, right) = entries.split_at(entries.len().min(rows));
    frame.render_widget(
        Paragraph::new(left.iter().map(line).collect::<Vec<_>>()),
        columns[0],
    );
    frame.render_widget(
        Paragraph::new(right.iter().map(line).collect::<Vec<_>>()),
        columns[1],
    );
}

fn draw_home(frame: &mut Frame<'_>, app: &App) {
    let area = frame.area();
    let help = if app.searching {
        HELP_SEARCH.to_string()
    } else {
        home_help()
    };
    let block = panel(
        vec![Span::styled("cli-toolbox", Style::new().fg(ACCENT).bold())],
        app.cwd_display.clone(),
        &help,
    );
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let [header, list] = Layout::vertical([Constraint::Length(1), Constraint::Min(1)])
        .spacing(1)
        .areas(inner);
    let header_line = if app.searching {
        search_line("/", &app.home_query)
    } else {
        tabs_line(app.category)
    };
    frame.render_widget(Paragraph::new(header_line), header);

    let tools = app.home_tools();
    if tools.is_empty() {
        frame.render_widget(
            Paragraph::new("No actions match this search.".dark_gray()),
            list,
        );
        return;
    }
    let label_width = tools.iter().map(|t| t.label().chars().count()).max();
    let label_width = label_width.unwrap_or_default() + 3;
    let items: Vec<ListItem> = tools
        .iter()
        .enumerate()
        .map(|(index, tool)| {
            let key = if app.searching {
                format!("{:<9}", tool.category().label())
            } else {
                format!("{}", index + 1)
            };
            ListItem::new(Line::from(vec![
                Span::styled(format!(" {key}  "), Style::new().fg(ACCENT)),
                Span::raw(format!("{:<label_width$}", tool.label())),
                tool.description().dark_gray(),
            ]))
        })
        .collect();
    render_list(frame, list, items, app.home_selected);
}

fn tabs_line(active: Category) -> Line<'static> {
    let mut spans = Vec::new();
    for category in Category::ALL {
        let key = format!(" {} ", category.hotkey());
        let label = format!("{} ", category.label());
        if category == active {
            let style = Style::new().fg(Color::Black).bg(ACCENT);
            spans.push(Span::styled(key, style));
            spans.push(Span::styled(label, style.bold()));
        } else {
            spans.push(Span::styled(key, Style::new().fg(ACCENT)));
            spans.push(Span::raw(label));
        }
        spans.push(Span::raw("  "));
    }
    Line::from(spans)
}

fn search_line(prompt: &str, query: &str) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{prompt} "), Style::new().fg(ACCENT).bold()),
        Span::raw(clean_text(query)),
        Span::styled("▏", Style::new().fg(ACCENT)),
    ])
}

fn render_list(frame: &mut Frame<'_>, area: Rect, items: Vec<ListItem<'_>>, selected: usize) {
    let mut state = ListState::default();
    if !items.is_empty() {
        state.select(Some(selected.min(items.len() - 1)));
    }
    let widget = List::new(items).highlight_symbol("▌").highlight_style(
        Style::new()
            .bg(Color::DarkGray)
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
    );
    frame.render_stateful_widget(widget, area, &mut state);
}

fn draw_picker(frame: &mut Frame<'_>, app: &App, picker: &PickerState) {
    let area = frame.area();
    let visible = picker.visible_indices();
    let count = if app.loading.is_some() {
        "loading…".to_string()
    } else {
        format!("{}/{}", visible.len(), picker.resources.len())
    };
    let block = panel(
        breadcrumb(picker.tool.category(), picker.tool.picker_title()),
        count,
        HELP_PICKER,
    );
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let message = if let Some(error) = &picker.error {
        Some(format!("Error: {}", clean_text(error)))
    } else if app.loading.is_some() {
        Some(format!(
            "Reading {}…",
            picker.tool.picker_title().to_ascii_lowercase()
        ))
    } else if picker.resources.is_empty() {
        Some(format!(
            "No {} found. Press F5 to refresh or Esc to go back.",
            picker.tool.picker_title().to_ascii_lowercase()
        ))
    } else if visible.is_empty() {
        Some("No matches. Press Backspace or Ctrl-U to change the search.".to_string())
    } else {
        None
    };
    let [search, list, message_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(u16::from(message.is_some())),
    ])
    .areas(inner);
    frame.render_widget(Paragraph::new(search_line("›", &picker.query)), search);

    let items: Vec<ListItem> = visible
        .into_iter()
        .filter_map(|index| picker.resources.get(index))
        .map(|resource| ListItem::new(format!(" {}", clean_text(&resource.label()))))
        .collect();
    render_list(frame, list, items, picker.selected);

    if let Some(message) = message {
        let color = if picker.error.is_some() {
            Color::Red
        } else {
            Color::Yellow
        };
        frame.render_widget(
            Paragraph::new(message).style(Style::new().fg(color)),
            message_area,
        );
    }
}
fn draw_result(frame: &mut Frame<'_>, result: &ResultState) {
    let area = frame.area();
    let (status, color) = if result.failed {
        ("✗ Failed", Color::Red)
    } else {
        ("✓ Done", Color::Green)
    };
    let block = panel(
        vec![
            Span::styled("cli-toolbox", Style::new().fg(ACCENT).bold()),
            " › ".dark_gray(),
            Span::styled(status, Style::new().fg(color).bold()),
        ],
        String::new(),
        HELP_RESULT,
    );
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let [title, body] = result_layout(inner);
    frame.render_widget(
        Paragraph::new(clean_text(&result.title))
            .style(Style::new().fg(color).add_modifier(Modifier::BOLD)),
        title,
    );
    let paragraph = result_paragraph(result);
    let scroll = result.scroll.min(max_scroll(&paragraph, body));
    frame.render_widget(paragraph.scroll((scroll, 0)), body);
}

fn result_paragraph(result: &ResultState) -> Paragraph<'static> {
    Paragraph::new(clean_text(&result.body)).wrap(Wrap { trim: false })
}

fn clean_text(text: &str) -> String {
    text.chars()
        .map(|ch| match ch {
            '\n' => '\n',
            '\t' => ' ',
            '\r' => ' ',
            ch if ch.is_control() => '�',
            ch => ch,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::draw;
    use crate::aws::Profile;
    use crate::tui::app::{App, Resource, Screen, ToolId};
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    fn rendered(app: &App, width: u16, height: u16) -> String {
        let backend = TestBackend::new(width, height);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|frame| draw(frame, app)).unwrap();
        let buffer = terminal.backend().buffer();
        buffer
            .content()
            .iter()
            .map(|cell| cell.symbol().to_string())
            .collect::<Vec<_>>()
            .join("")
    }

    #[test]
    fn wrapped_result_scroll_clamps_state_and_moves_back_immediately() {
        let mut app = App::new("/tmp/project".into());
        app.finished("Created".into(), "界".repeat(150), false);
        for _ in 0..100 {
            app.handle_key(KeyEvent::new(KeyCode::PageDown, KeyModifiers::NONE));
        }
        super::update_scroll_bounds(&mut app, ratatui::layout::Rect::new(0, 0, 20, 8));
        let Screen::Result(result) = &app.screen else {
            panic!("expected result")
        };
        let bottom = result.scroll;
        assert!(bottom > 0 && bottom < 100);
        app.handle_key(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE));
        let Screen::Result(result) = &app.screen else {
            panic!("expected result")
        };
        assert_eq!(result.scroll, bottom - 1);
        super::update_scroll_bounds(&mut app, ratatui::layout::Rect::new(0, 0, 100, 30));
        let Screen::Result(result) = &app.screen else {
            panic!("expected result")
        };
        assert_eq!(result.scroll, 0);
    }

    #[test]
    fn renders_home_and_result_with_test_backend() {
        let app = App::new("/tmp/project".into());
        let home = rendered(&app, 80, super::HEIGHT);
        assert!(home.contains("Select profile"));
        assert!(home.contains(" a AWS"));
        assert!(home.contains(" z Azure"));
        assert!(home.contains(" t Terminal"));
        assert!(home.contains("/tmp/project"));

        let mut result_app = App::new("/tmp/project".into());
        result_app.finished("Created".into(), "line one\nline two".into(), false);
        let result = rendered(&result_app, 80, 20);
        assert!(result.contains("Created"));
        assert!(result.contains("line one"));
    }

    #[test]
    fn renders_picker_errors_and_no_matches() {
        let mut error_app = App::new("/tmp/project".into());
        error_app.loaded(ToolId::AwsProfile, Err("profiles unavailable".into()));
        let error_text = rendered(&error_app, 60, 12);
        assert!(error_text.contains("profiles unavailable"));

        let mut empty_app = App::new("/tmp/project".into());
        empty_app.loaded(
            ToolId::AwsProfile,
            Ok(vec![Resource::Aws(Profile {
                name: "production".into(),
                settings: Default::default(),
            })]),
        );
        empty_app.handle_key(KeyEvent::new(KeyCode::Char('z'), KeyModifiers::NONE));
        let empty_text = rendered(&empty_app, 60, 12);
        assert!(empty_text.contains("No matches"));
    }

    #[test]
    fn renders_result_in_a_tiny_terminal() {
        let mut app = App::new("/tmp/project".into());
        app.finished(
            "Profile ready".into(),
            "export AWS_PROFILE=dev".into(),
            false,
        );
        let text = rendered(&app, 2, 1);
        assert_eq!(text.chars().count(), 2);
    }

    #[test]
    fn help_overlay_lists_tab_keys() {
        let mut app = App::new("/tmp/project".into());
        app.handle_key(KeyEvent::new(KeyCode::Char('?'), KeyModifiers::NONE));
        let text = rendered(&app, 80, super::HEIGHT);
        assert!(text.contains("[ ]"), "{text}");
        assert!(text.contains("go to tab"), "{text}");
    }

    #[test]
    fn replaces_terminal_controls_in_results() {
        let mut app = App::new("/tmp/project".into());
        app.finished("Title\u{1b}".into(), "safe\u{7}".into(), false);
        let text = rendered(&app, 40, 8);
        assert!(!text.contains('\u{1b}'));
        assert!(!text.contains('\u{7}'));
    }
}
