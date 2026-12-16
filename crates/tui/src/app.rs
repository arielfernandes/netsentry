use std::io;
use std::time::{Duration, Instant};

use netsentry_application::AppError;
use netsentry_application::dto::{
    AlertsSnapshot, ConnectionsSnapshot, DevicesSnapshot, TrafficSnapshot,
};
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};

use crate::layout;
use crate::theme::Theme;
use crate::view::View;

pub trait DataProvider {
    fn traffic(&mut self, now: Instant) -> Result<TrafficSnapshot, AppError>;
    fn connections(&mut self) -> Result<ConnectionsSnapshot, AppError>;
    fn devices(&mut self) -> Result<DevicesSnapshot, AppError>;
    fn alerts(&mut self) -> Result<AlertsSnapshot, AppError>;
}

pub struct App {
    pub traffic: TrafficSnapshot,
    pub connections: ConnectionsSnapshot,
    pub devices: DevicesSnapshot,
    pub alerts: AlertsSnapshot,
    pub view: View,
    pub selected_interface: usize,
    pub last_error: Option<String>,
    theme_index: usize,
    should_quit: bool,
}

impl App {
    fn new(theme: &str) -> Self {
        Self {
            traffic: TrafficSnapshot::default(),
            connections: ConnectionsSnapshot::default(),
            devices: DevicesSnapshot::default(),
            alerts: AlertsSnapshot::default(),
            view: View::Overview,
            selected_interface: 0,
            last_error: None,
            theme_index: Theme::index_of(theme),
            should_quit: false,
        }
    }

    pub fn theme(&self) -> &Theme {
        &Theme::ALL[self.theme_index]
    }

    fn on_key(&mut self, code: KeyCode, modifiers: KeyModifiers) {
        match code {
            KeyCode::Char(c) if View::from_key(c).is_some() => {
                self.view = View::from_key(c).unwrap();
            }
            KeyCode::Char('t') => self.theme_index = (self.theme_index + 1) % Theme::ALL.len(),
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
        self.last_error = None;
        match provider.traffic(Instant::now()) {
            Ok(snapshot) => self.traffic = snapshot,
            Err(e) => self.last_error = Some(e.to_string()),
        }
        match provider.connections() {
            Ok(snapshot) => self.connections = snapshot,
            Err(e) => self.last_error = Some(e.to_string()),
        }
        match provider.devices() {
            Ok(snapshot) => self.devices = snapshot,
            Err(e) => self.last_error = Some(e.to_string()),
        }
        match provider.alerts() {
            Ok(snapshot) => self.alerts = snapshot,
            Err(e) => self.last_error = Some(e.to_string()),
        }
    }
}

pub fn run(provider: impl DataProvider, tick_rate: Duration, theme: &str) -> io::Result<()> {
    let mut terminal = ratatui::init();
    let result = event_loop(&mut terminal, provider, tick_rate, theme);
    ratatui::restore();
    result
}

fn event_loop(
    terminal: &mut DefaultTerminal,
    mut provider: impl DataProvider,
    tick_rate: Duration,
    theme: &str,
) -> io::Result<()> {
    let mut app = App::new(theme);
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
