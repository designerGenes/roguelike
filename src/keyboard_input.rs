use std::io;

use ratatui::{
    backend::CrosstermBackend,
    widgets::{Block, Borders, Paragraph},
    Terminal,
};

use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};

use crate::game_board;

pub enum Action {
    MoveUp,
    MoveDown,
    MoveLeft,
    MoveRight,
    Quit,
    OpenInventory,
    OpenHelp,
    OpenSettings,
    OpenEquipment,
    OpenCharacterSheet,
    IdentifyOnscreenEntity,
    CastSpell,
    Throw,
    Wait,
}

fn map_key_to_action(key: event::KeyEvent) -> Option<Action> {
    match key.code {
        KeyCode::Up | KeyCode::Char('w') => Some(Action::MoveUp),
        KeyCode::Down | KeyCode::Char('s') => Some(Action::MoveDown),
        KeyCode::Left | KeyCode::Char('a') => Some(Action::MoveLeft),
        KeyCode::Right | KeyCode::Char('d') => Some(Action::MoveRight),
        KeyCode::Char('q') | KeyCode::Esc => Some(Action::Quit),
        KeyCode::Char('i') => Some(Action::OpenInventory),
        KeyCode::Char('h') => Some(Action::OpenHelp),
        KeyCode::Char(',') => Some(Action::OpenSettings),
        KeyCode::Char('e') => Some(Action::OpenEquipment),
        KeyCode::Char('?') => Some(Action::IdentifyOnscreenEntity),
        KeyCode::Char('!') => Some(Action::CastSpell),
        KeyCode::Char('t') => Some(Action::Throw),
        KeyCode::Char('~') => Some(Action::Wait),
        KeyCode::Char('c') => Some(Action::OpenCharacterSheet),
        _ => None,
    }
}

pub fn begin_tracking_input() -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let run_result = run_keyboard_input_loop(&mut terminal);
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    run_result
}

pub fn run_keyboard_input_loop(
    terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>,
) -> io::Result<()> {
    loop {
        if let Event::Key(key) = event::read()? {
            if key.kind == event::KeyEventKind::Press {
                if let Some(action) = map_key_to_action(key) {
                    match action {
                        Action::Quit => break,
                        Action::OpenInventory => game_board::open_inventory(),
                        Action::OpenEquipment => game_board::open_equipment(),
                        Action::OpenSettings => game_board::open_settings(),
                        Action::OpenCharacterSheet => game_board::open_character_sheet(),
                        Action::IdentifyOnscreenEntity => game_board::identify_onscreen_entity(),
                        Action::Throw => {
                            // fill in later
                        }
                        Action::Wait => {
                            // fill in later
                        }
                        Action::MoveUp => game_board::move_character(game_board::Direction::Up),
                        Action::MoveDown => game_board::move_character(game_board::Direction::Down),
                        Action::MoveLeft => game_board::move_character(game_board::Direction::Left),
                        Action::MoveRight => {
                            game_board::move_character(game_board::Direction::Right)
                        }
                        Action::CastSpell => {
                            // fill in later
                        }
                        _ => {}
                    };
                }
            }
        }
    }
    Ok(())
}
