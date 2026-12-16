use std::io;
use std::net::IpAddr;
use std::time::{Duration, Instant};

use chrono::Local;
use netsentry_application::AppError;
use netsentry_application::dto::{
    AlertsSnapshot, CaptureSnapshot, ConnectionsSnapshot, DevicesSnapshot, HealthSnapshot,
    HistorySnapshot, NetInfo, ScanSnapshot, TrafficSnapshot,
};
use netsentry_domain::connection::ConnectionState;
use netsentry_domain::device::TrustLevel;
use netsentry_domain::shared::MacAddress;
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
    fn health(&mut self) -> HealthSnapshot;
    fn net_info(&mut self) -> NetInfo;
    fn history(&mut self) -> HistorySnapshot;
    fn capture(&mut self) -> CaptureSnapshot;
    fn request_scan(&mut self, target: IpAddr);
    fn scan(&mut self) -> ScanSnapshot;
    fn request_discovery(&mut self);
    fn set_device_trust(&mut self, mac: MacAddress, trust: TrustLevel);
    fn set_device_alias(&mut self, mac: MacAddress, alias: Option<String>);
    fn export_report(&mut self, filename: &str, content: &str) -> Result<String, AppError>;
    fn clear_alerts(&mut self);
}

pub struct App {
    pub traffic: TrafficSnapshot,
    pub connections: ConnectionsSnapshot,
    pub devices: DevicesSnapshot,
    pub alerts: AlertsSnapshot,
    pub health: HealthSnapshot,
    pub net_info: NetInfo,
    pub history: HistorySnapshot,
    pub capture: CaptureSnapshot,
    pub scan: ScanSnapshot,
    pub view: View,
    pub selected_interface: usize,
    pub selected_device: usize,
    pub last_error: Option<String>,
    pub notice: Option<String>,
    pub filter: String,
    pub filtering: bool,
    pending_export: bool,
    pending_clear: bool,
    pending_scan: Option<IpAddr>,
    pending_discovery: bool,
    pending_trust: Option<(MacAddress, TrustLevel)>,
    pending_alias: Option<(MacAddress, Option<String>)>,
    pub editing: Option<(MacAddress, String)>,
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
            health: HealthSnapshot::default(),
            net_info: NetInfo::default(),
            history: HistorySnapshot::default(),
            capture: CaptureSnapshot::default(),
            scan: ScanSnapshot::default(),
            view: View::Overview,
            selected_interface: 0,
            selected_device: 0,
            last_error: None,
            notice: None,
            filter: String::new(),
            filtering: false,
            pending_export: false,
            pending_clear: false,
            pending_scan: None,
            pending_discovery: false,
            pending_trust: None,
            pending_alias: None,
            editing: None,
            theme_index: Theme::index_of(theme),
            should_quit: false,
        }
    }

    pub fn theme(&self) -> &Theme {
        &Theme::ALL[self.theme_index]
    }

    fn on_key(&mut self, code: KeyCode, modifiers: KeyModifiers) {
        if self.editing.is_some() {
            self.on_edit_key(code);
            return;
        }
        if self.filtering {
            self.on_filter_key(code);
            return;
        }
        match code {
            KeyCode::Char('/')
                if matches!(
                    self.view,
                    View::Connections | View::Processes | View::History | View::Capture
                ) =>
            {
                self.filtering = true;
            }
            KeyCode::Char('a') if self.view == View::Lan => self.start_alias_edit(),
            KeyCode::Char(c) if View::from_key(c).is_some() => {
                if let Some(view) = View::from_key(c) {
                    self.view = view;
                }
            }
            KeyCode::Char('e') => self.pending_export = true,
            KeyCode::Char('x') if self.view == View::Security => self.pending_clear = true,
            KeyCode::Char('t') => self.theme_index = (self.theme_index + 1) % Theme::ALL.len(),
            KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
            KeyCode::Char('c') if modifiers.contains(KeyModifiers::CONTROL) => {
                self.should_quit = true
            }
            KeyCode::Char('s') if self.view == View::Lan => {
                if let Some(device) = self.devices.devices.get(self.selected_device) {
                    self.pending_scan = Some(device.ip);
                }
            }
            KeyCode::Char('d') if self.view == View::Lan => self.pending_discovery = true,
            KeyCode::Char('f') if self.view == View::Lan => self.mark_selected(TrustLevel::Trusted),
            KeyCode::Char('b') if self.view == View::Lan => self.mark_selected(TrustLevel::Blocked),
            KeyCode::Char('u') if self.view == View::Lan => self.mark_selected(TrustLevel::Unknown),
            KeyCode::Down | KeyCode::Char('j') => self.move_selection(1),
            KeyCode::Up | KeyCode::Char('k') => self.move_selection(-1),
            _ => {}
        }
    }

    fn on_edit_key(&mut self, code: KeyCode) {
        let Some((mac, buffer)) = &mut self.editing else {
            return;
        };
        match code {
            KeyCode::Esc => self.editing = None,
            KeyCode::Enter => {
                let alias = buffer.trim();
                let alias = if alias.is_empty() {
                    None
                } else {
                    Some(alias.to_string())
                };
                self.pending_alias = Some((*mac, alias));
                self.editing = None;
            }
            KeyCode::Backspace => {
                buffer.pop();
            }
            KeyCode::Char(c) => buffer.push(c),
            _ => {}
        }
    }

    fn on_filter_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc => {
                self.filtering = false;
                self.filter.clear();
            }
            KeyCode::Enter => self.filtering = false,
            KeyCode::Backspace => {
                self.filter.pop();
            }
            KeyCode::Char(c) => self.filter.push(c),
            _ => {}
        }
    }

    pub fn matches_filter(&self, haystack: &str) -> bool {
        self.filter.is_empty()
            || haystack
                .to_lowercase()
                .contains(&self.filter.to_lowercase())
    }

    fn start_alias_edit(&mut self) {
        if let Some(device) = self.devices.devices.get(self.selected_device) {
            self.editing = Some((device.mac, String::new()));
        }
    }

    fn take_pending_alias(&mut self) -> Option<(MacAddress, Option<String>)> {
        self.pending_alias.take()
    }

    fn move_selection(&mut self, delta: isize) {
        if self.view == View::Lan {
            let max = self.devices.devices.len().saturating_sub(1);
            self.selected_device = step(self.selected_device, delta, max);
        } else {
            let max = self.traffic.interfaces.len().saturating_sub(1);
            self.selected_interface = step(self.selected_interface, delta, max);
        }
    }

    fn take_pending_scan(&mut self) -> Option<IpAddr> {
        self.pending_scan.take()
    }

    fn take_pending_discovery(&mut self) -> bool {
        std::mem::take(&mut self.pending_discovery)
    }

    fn mark_selected(&mut self, trust: TrustLevel) {
        if let Some(device) = self.devices.devices.get(self.selected_device) {
            self.pending_trust = Some((device.mac, trust));
        }
    }

    fn take_pending_trust(&mut self) -> Option<(MacAddress, TrustLevel)> {
        self.pending_trust.take()
    }

    fn build_report(&self) -> String {
        let mut out = String::new();
        out.push_str("# NetSentry report\n\n");
        out.push_str(&format!(
            "Generated {}\n\n",
            Local::now().format("%Y-%m-%d %H:%M:%S")
        ));

        out.push_str("## Interfaces\n\n");
        for i in &self.traffic.interfaces {
            out.push_str(&format!(
                "- {} down {} up {}\n",
                i.name, i.total_rx, i.total_tx
            ));
        }

        out.push_str(&format!(
            "\n## LAN devices ({})\n\n",
            self.devices.devices.len()
        ));
        for d in &self.devices.devices {
            out.push_str(&format!(
                "- {} {} {} [{}] {}\n",
                d.ip,
                d.mac,
                d.name,
                trust_word(d.trust),
                if d.online { "online" } else { "offline" }
            ));
        }

        let listening: Vec<_> = self
            .connections
            .connections
            .iter()
            .filter(|c| c.state == ConnectionState::Listen)
            .collect();
        out.push_str(&format!("\n## Listening ports ({})\n\n", listening.len()));
        for c in listening {
            out.push_str(&format!(
                "- {} {} {}\n",
                c.protocol,
                c.local,
                c.process_label()
            ));
        }

        out.push_str(&format!("\n## Alerts ({})\n\n", self.alerts.alerts.len()));
        for a in &self.alerts.alerts {
            out.push_str(&format!(
                "- [{:?}] {} — {}\n",
                a.severity, a.title, a.detail
            ));
        }

        out.push_str(&format!(
            "\n## Connections ({})\n\n",
            self.connections.connections.len()
        ));
        for c in self.connections.connections.iter().take(100) {
            out.push_str(&format!(
                "- {} {} -> {} {}\n",
                c.protocol,
                c.local,
                c.remote_label(),
                c.process_label()
            ));
        }
        out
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
        self.health = provider.health();
        self.net_info = provider.net_info();
        if self.view == View::History {
            self.history = provider.history();
        }
        if self.view == View::Capture {
            self.capture = provider.capture();
        }
    }
}

fn trust_word(trust: TrustLevel) -> &'static str {
    match trust {
        TrustLevel::Trusted => "trusted",
        TrustLevel::Blocked => "blocked",
        TrustLevel::Unknown => "unknown",
    }
}

fn step(current: usize, delta: isize, max: usize) -> usize {
    let next = current as isize + delta;
    next.clamp(0, max as isize) as usize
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
        if let Some(target) = app.take_pending_scan() {
            provider.request_scan(target);
        }
        if app.take_pending_discovery() {
            provider.request_discovery();
        }
        if let Some((mac, trust)) = app.take_pending_trust() {
            provider.set_device_trust(mac, trust);
        }
        if let Some((mac, alias)) = app.take_pending_alias() {
            provider.set_device_alias(mac, alias);
        }
        if app.pending_export {
            app.pending_export = false;
            let filename = format!("netsentry-{}.md", Local::now().format("%Y%m%d-%H%M%S"));
            let content = app.build_report();
            match provider.export_report(&filename, &content) {
                Ok(path) => app.notice = Some(format!("report saved: {path}")),
                Err(e) => app.last_error = Some(e.to_string()),
            }
        }
        if app.pending_clear {
            app.pending_clear = false;
            provider.clear_alerts();
            app.alerts = AlertsSnapshot::default();
            app.notice = Some("alerts cleared".to_string());
        }
        app.scan = provider.scan();
        if last_tick.elapsed() >= tick_rate {
            app.refresh(&mut provider);
            last_tick = Instant::now();
        }
    }
    Ok(())
}
