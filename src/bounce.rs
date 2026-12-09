use crate::utils::{is_quit_key, Rotate};
use color_eyre::Result;
use crossterm::event::KeyEventKind;
use glam::{DVec2, DVec3};
use ratatui::{
    crossterm::event::{self, Event, KeyCode},
    layout::Rect,
    style::Color,
    symbols::Marker,
    widgets::{
        canvas::{Canvas, Line},
        Paragraph, Widget,
    },
    DefaultTerminal, Frame,
};
use std::{
    f64::consts::PI,
    time::{Duration, Instant},
};

trait ToScreenPos {
    fn to_screen_position(self, playgrground: Rect, val: f64) -> DVec2;
    fn to_screen_position_orthographic(self, playgrground: Rect) -> DVec2;
}

impl ToScreenPos for DVec3 {
    fn to_screen_position(self, playground: Rect, val: f64) -> DVec2 {
        let z = self.z;
        let x = (self.x) / (val * z);
        let y = (self.y) / (val * z);

        DVec2 {
            x: x + playground.right() as f64 * 0.5,
            y: y + playground.bottom() as f64 * 0.5,
        }
    }

    fn to_screen_position_orthographic(self, playground: Rect) -> DVec2 {
        let x = 3.0 * self.x + 0.4 * self.z * 3.0;
        let y = 3.0 * self.y + 0.4 * self.z * 3.0;

        DVec2 {
            x: x + playground.right() as f64 * 0.5,
            y: y + playground.bottom() as f64 * 0.5,
        }
    }
}

pub struct App {
    exit: bool,
    playground: Rect,
    tick_count: u64,
    debug_text: String,
    marker: Marker,
    orthographic: bool,
    val: f64,
    points: Vec<DVec3>,
    x_rotation_speed: f64,
    y_rotation_speed: f64,
    z_rotation_speed: f64,
    pos: DVec2,
    direction: DVec2,
    color: u8,
}

impl App {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        terminal_width: u16,
        terminal_height: u16,
        marker: Marker,
        orthographic: bool,
        x_rotation_speed: f64,
        y_rotation_speed: f64,
        z_rotation_speed: f64,
    ) -> Self {
        let scale_factor = terminal_height as f32 / terminal_width as f32;
        let font_scale_factor = 2.0;
        let width = terminal_width as f32;
        let height = width * scale_factor * font_scale_factor;

        let mut points = Vec::new();
        for r in 0..5 {
            points.push(DVec3::new(-1.0, -1.0, -1.0).rotate_y(r as f64 * PI * 0.5));
            points.push(DVec3::new(-1.0, 1.0, -1.0).rotate_y(r as f64 * PI * 0.5));
            points.push(DVec3::new(1.0, 1.0, -1.0).rotate_y(r as f64 * PI * 0.5));
            points.push(DVec3::new(1.0, -1.0, -1.0).rotate_y(r as f64 * PI * 0.5));
            points.push(DVec3::new(-1.0, -1.0, -1.0).rotate_y(r as f64 * PI * 0.5));
        }

        Self {
            exit: false,
            playground: Rect::new(0, 0, width as u16, height as u16),
            tick_count: 0,
            marker,
            debug_text: String::new(),
            orthographic,
            val: 0.01,
            points,
            x_rotation_speed,
            y_rotation_speed,
            z_rotation_speed,
            pos: DVec2::ZERO,
            direction: DVec2::new(0.3, 0.5).normalize() * 0.3,
            color: 1,
        }
    }

    pub fn run(mut self, mut terminal: DefaultTerminal, tick_rate: u64) -> Result<()> {
        let tick_rate = Duration::from_millis(tick_rate);
        let mut last_tick = Instant::now();

        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            let timeout = tick_rate.saturating_sub(last_tick.elapsed());
            if event::poll(timeout)? {
                match event::read()? {
                    Event::Key(key) => self.handle_key_press(key),
                    Event::Resize(_columns, _rows) => {
                        // self.debug_text = format!("{} {}", columns, rows);
                    }
                    _ => (),
                }
            }

            if last_tick.elapsed() >= tick_rate {
                last_tick = Instant::now();
                self.tick_count += 1;
                if self.pos.x.abs() > (self.playground.right() as f64 * 0.5 - 3.0) {
                    self.direction.x = -self.direction.x;
                    self.color = 1 + (self.color % 15);
                }
                if self.pos.y.abs() > (self.playground.bottom() as f64 * 0.5 - 3.0) {
                    self.direction.y = -self.direction.y;
                    self.color = 1 + (self.color % 15);
                }
                self.pos += self.direction;
            }
        }
        Ok(())
    }

    fn handle_key_press(&mut self, key: event::KeyEvent) {
        if key.kind != KeyEventKind::Press {
            return;
        }
        match key.code {
            KeyCode::Char('a') => self.val += 0.001,
            KeyCode::Char('d') => self.val -= 0.001,
            _ => {
                if is_quit_key(key) {
                    self.exit = true;
                }
            }
        }
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self.canvas(), frame.area());
        if !self.debug_text.is_empty() {
            let debug_text = Paragraph::new(self.debug_text.clone());
            frame.render_widget(debug_text, frame.area());
        }
    }

    fn canvas(&self) -> impl Widget + '_ {
        Canvas::default()
            .marker(self.marker)
            .paint(|ctx| {
                let t = self.tick_count as f64 * 0.01;
                for win in self.points.windows(5) {
                    let mut line_points: [DVec2; 5] = [DVec2::ZERO; 5];
                    for (i, point) in win.iter().enumerate() {
                        let mut modified_point = point
                            .rotate_x(t * self.x_rotation_speed)
                            .rotate_y(t * self.y_rotation_speed)
                            .rotate_z(t * self.z_rotation_speed);

                        if self.orthographic {
                            line_points[i] = modified_point
                                .to_screen_position_orthographic(self.playground)
                                + self.pos;
                        } else {
                            modified_point += 30.0 * DVec3::Z;
                            line_points[i] = modified_point
                                .to_screen_position(self.playground, self.val)
                                + self.pos;
                        }
                    }

                    let p0 = line_points[0];
                    let p1 = line_points[1];
                    let line = Line::new(p0.x, p0.y, p1.x, p1.y, Color::Indexed(self.color));
                    ctx.draw(&line);
                }
            })
            .x_bounds([
                self.playground.left() as f64,
                self.playground.right() as f64,
            ])
            .y_bounds([
                self.playground.top() as f64,
                self.playground.bottom() as f64,
            ])
    }
}
