use std::io;
use std::io::prelude::*;
use std::time::Duration;

use std::sync::mpsc;

use std::net::TcpListener;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::Rect,
    style::Style,
    style::Stylize,
    symbols::border,
    text::{Line, Text},
    widgets::{Block, Cell, Paragraph, Widget},
};
use ratatui::{
    layout::Constraint,
    widgets::{Row, Table},
};

fn main() -> io::Result<()> {
    let mut terminal = ratatui::init();
    let mut app = App::default();
    let (tx, rx) = mpsc::channel();

    std::thread::spawn(move || {
        let listener = TcpListener::bind("127.0.0.1:7878").unwrap();

        for stream in listener.incoming() {
            let stream = stream.unwrap();

            let buf_reader = io::BufReader::new(&stream);
            let lines: Vec<_> = buf_reader.lines().map(|result| result.unwrap()).collect();
            let message = LogMessage::new(
                lines.get(0).unwrap_or(&String::from("default type")).into(),
                lines
                    .get(1)
                    .unwrap_or(&String::from("default level"))
                    .into(),
                lines
                    .get(2)
                    .unwrap_or(&String::from("default message"))
                    .into(),
                lines
                    .get(3)
                    .unwrap_or(&String::from("default context"))
                    .into(),
            );
            tx.send(message).unwrap();
        }
    });
    let app_result = app.run(&mut terminal, rx);
    ratatui::restore();
    app_result
}

#[derive(Debug, Default, Clone)]
struct LogMessage {
    log_type: String,
    level: String,
    message: String,
    context: String,
}

impl LogMessage {
    pub fn new(log_type: String, level: String, message: String, context: String) -> Self {
        Self {
            log_type,
            level,
            message,
            context,
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct App {
    counter: u8,
    rows: Vec<LogMessage>,
    show_info: bool,
    exit: bool,
}

impl App {
    /// runs the application's main loop until the user quits
    pub fn run(
        &mut self,
        terminal: &mut DefaultTerminal,
        rx: mpsc::Receiver<LogMessage>,
    ) -> io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events(&rx)?;
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    /// updates the application's state based on user input
    fn handle_events(&mut self, rx: &mpsc::Receiver<LogMessage>) -> io::Result<()> {
        if event::poll(Duration::from_millis(10)).unwrap() {
            match event::read()? {
                // it's important to check that the event is a key press event as
                // crossterm also emits key release and repeat events on Windows.
                Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                    self.handle_key_event(key_event)
                }
                _ => {}
            };
        } else {
            match rx.try_recv() {
                Ok(m) => self.rows.push(m),
                Err(_) => {}
            }
        }
        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            KeyCode::Left => self.decrement_counter(),
            KeyCode::Right => self.increment_counter(),
            KeyCode::Enter => self.show_info = true,
            KeyCode::Esc => self.show_info = false,
            _ => {}
        }
    }

    fn exit(&mut self) {
        self.exit = true;
    }

    fn increment_counter(&mut self) {
        self.counter += 1;
    }

    fn decrement_counter(&mut self) {
        self.counter -= 1;
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let size = area.as_size();
        let title = Line::from(vec![
            " Counter App Tutorial ".bold(),
            format!("{}, {} ", size.height, size.width).blue(),
            format!("{}/{} ", self.counter + 1, self.rows.len()).yellow(),
        ]);
        let instructions = Line::from(vec![
            " Decrement ".into(),
            "<Left>".blue().bold(),
            " Increment ".into(),
            "<Right>".blue().bold(),
            " Quit ".into(),
            "<Q> ".blue().bold(),
        ]);

        let block = Block::bordered()
            .title(title.centered())
            .title_bottom(instructions.centered())
            .border_set(border::THICK);

        if self.show_info {
            let m = self.rows[self.counter as usize].clone();
            let counter_text =
                Text::from(format!("{} \n {}", m.message, m.context).replace("\\n", "\n"));

            Paragraph::new(counter_text).block(block).render(area, buf);

            return;
        }

        let mut rows = vec![];
        for (i, v) in self.rows.iter().enumerate() {
            let row = Row::new(vec![
                Cell::from(v.log_type.clone()),
                match v.level.as_str() {
                    "info" => Cell::from(v.level.clone().blue()),
                    "warning" => Cell::from(v.level.clone().yellow()),
                    "error" => Cell::from(v.level.clone().red()),
                    _ => Cell::from(v.level.clone()),
                },
                Cell::from(v.message.clone()),
                Cell::from(v.context.clone()),
            ]);

            if i == self.counter.into() {
                rows.push(row.style(Style::new().reversed()));
            } else {
                rows.push(row);
            }
        }
        let widths = [
            Constraint::Length(5),
            Constraint::Length(8),
            Constraint::Length(90),
            Constraint::Length(90),
        ];
        let table = Table::new(rows, widths).italic().block(block);
        table.render(area, buf);
    }
}
