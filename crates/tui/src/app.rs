use std::io;
use std::time::{Duration, Instant};

use netsentry_application::AppError;
use netsentry_application::dto::TrafficSnapshot;
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};

use crate::layout;

pub trait DataProvider {
    fn traffic(&mut self, now: Instant) -> Result<TrafficSnapshot, AppError>;
}

pub struct App {
    pub traffic: TrafficSnapshot,
    pub selected_interface: usize,
    pub last_error: Option<String>,
    should_quit: bool,
}

impl App {
    fn new() -> Self {
        Self {
            traffic: TrafficSnapshot::default(),
            selected_interface: 0,
            last_error: None,
            should_quit: false,
        }
    }

    fn on_key(&mut self, code: KeyCode, modifiers: KeyModifiers) {
        match code {
            KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
            KeyCode::Char('c') if modifiers.contains(KeyModifiers::CONTROL) => {
                self.should_quit = true
            }
            KeyCode::Down | KeyCode::Char('j') => {
                let max = self.traffic.interfaces.len().saturating_sub(1);
                self.selected_interface = (self.selected_interface + 1).min(max);
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.selected_interface = self.selected_interface.saturating_sub(1);
            }
            _ => {}
        }
    }

    fn refresh(&mut self, provider: &mut impl DataProvider) {
        match provider.traffic(Instant::now()) {
            Ok(snapshot) => {
                self.traffic = snapshot;
                self.last_error = None;
            }
            Err(e) => self.last_error = Some(e.to_string()),
        }
    }
}

pub fn run(provider: impl DataProvider, tick_rate: Duration) -> io::Result<()> {
    let mut terminal = ratatui::init();
    let result = event_loop(&mut terminal, provider, tick_rate);
    ratatui::restore();
    result
}

fn event_loop(
    terminal: &mut DefaultTerminal,
    mut provider: impl DataProvider,
    tick_rate: Duration,
) -> io::Result<()> {
    let mut app = App::new();
    app.refresh(&mut provider);
    let mut last_tick = Instant::now();

    while !app.should_quit {
        terminal.draw(|frame| layout::render(frame, &app))?;

        let timeout = tick_rate.saturating_sub(last_tick.elapsed());
        if event::poll(timeout)?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            app.on_key(key.code, key.modifiers);
        }
        if last_tick.elapsed() >= tick_rate {
            app.refresh(&mut provider);
            last_tick = Instant::now();
        }
    }
    Ok(())
}
