use std::cmp::Reverse;
use std::fs;
use std::str;

use crate::event::{AppEvent, Event, EventHandler};

use color_eyre::config::PanicHook;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::DefaultTerminal;

pub const FREQ_ORDER: [char; 26] = [
    'E', 'T', 'A', 'O', 'I', 'N', 'S', 'H', 'R', 'D', 'L', 'C', 'U', 'M', 'W', 'F', 'G', 'Y', 'P',
    'B', 'V', 'K', 'J', 'Q', 'X', 'Z',
];

#[derive(Debug)]
pub enum CharType {
    Original(char),
    Changed(char),
    NoAlphabet,
}

#[derive(Debug)]
pub struct IndivChar {
    pub changed: bool,
    pub org_char: char,
    pub char: CharType,
}

#[derive(Debug)]
pub struct MainParagraph {
    pub string: Vec<Vec<IndivChar>>,
    pub cur: (usize, usize),
}

impl MainParagraph {
    pub fn new(string: &str) -> Self {
        let mut string_vec: Vec<Vec<IndivChar>> = Vec::new();
        let lines = string.split('\n');

        for line in lines {
            let mut line_vec: Vec<IndivChar> = Vec::new();
            for chr in line.chars() {
                if chr.is_alphabetic() {
                    line_vec.push(IndivChar {
                        changed: false,
                        org_char: chr,
                        char: CharType::Original(chr.to_ascii_uppercase()),
                    });
                } else {
                    line_vec.push(IndivChar {
                        changed: false,
                        org_char: chr,
                        char: CharType::NoAlphabet,
                    });
                }
            }
            string_vec.push(line_vec);
        }

        MainParagraph {
            string: string_vec,
            cur: (0, 0),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Focus {
    Freq,
    Pair,
}

/// Application.
#[derive(Debug)]
pub struct App {
    pub main_paragraph: MainParagraph,
    pub frequency_pair: Vec<(char, usize)>,
    pub focus: Focus,
    pub cur: usize,
    pub scroll_length: usize,
    pub freq_select: usize,
    /// Is the application running?
    pub running: bool,
    pub change_char: bool,
    pub popup: bool,
    /// Event handler.
    pub events: EventHandler,
}

impl Default for App {
    fn default() -> Self {
        Self {
            main_paragraph: MainParagraph::new(""),
            frequency_pair: Vec::new(),
            focus: Focus::Freq,
            cur: 0,
            scroll_length: 0,
            freq_select: 0,
            running: true,
            change_char: false,
            popup: false,
            events: EventHandler::new(),
        }
    }
}

impl App {
    /// Constructs a new instance of [`App`].
    pub fn new() -> Self {
        App::default()
    }

    /// Run the application's main loop.
    pub fn run(mut self, mut terminal: DefaultTerminal) -> color_eyre::Result<()> {
        let content =
            fs::read_to_string("/home/leejaeik/Projects/substitution_cipher_solver/cipher.txt")
                .unwrap();
        self.main_paragraph = MainParagraph::new(&content);

        let alphabets: String = content
            .chars()
            .filter(|c| c.is_alphabetic())
            .map(|c| c.to_ascii_uppercase())
            .collect();

        let mut freq_pair: Vec<(char, usize)> = Vec::new();

        for chr in 'A'..='Z' {
            freq_pair.push((
                chr,
                alphabets
                    .chars()
                    .filter(|c| *c == chr)
                    .count(),
            ));
        }

        freq_pair.sort_by_key(|k| Reverse(k.1));

        self.frequency_pair = freq_pair;

        while self.running {
            terminal.draw(|frame| frame.render_widget(&mut self, frame.area()))?;
            self.handle_events()?;
        }
        Ok(())
    }

    pub fn handle_events(&mut self) -> color_eyre::Result<()> {
        match self
            .events
            .next()?
        {
            Event::Tick => self.tick(),
            Event::Crossterm(event) => match event {
                crossterm::event::Event::Key(key_event)
                    if key_event.kind == crossterm::event::KeyEventKind::Press =>
                {
                    self.handle_key_event(key_event)?
                }
                _ => {}
            },
            Event::App(app_event) => match app_event {
                AppEvent::LeftMenu => self.left_menu(),
                AppEvent::RightMenu => self.right_menu(),
                AppEvent::UpMenu => self.up_menu(),
                AppEvent::DownMenu => self.down_menu(),

                AppEvent::LeftSelect => self.left_select(),
                AppEvent::RightSelect => self.right_select(),

                AppEvent::UpParagraph => self.up_paragraph(),
                AppEvent::DownParagraph => self.down_paragraph(),

                AppEvent::Enter => self.enter(),

                AppEvent::Key(key) => self.key(key),

                AppEvent::Quit => self.quit(),
            },
        }
        Ok(())
    }

    /// Handles the key events and updates the state of [`App`].
    pub fn handle_key_event(&mut self, key_event: KeyEvent) -> color_eyre::Result<()> {
        let current_main = !self.popup && !self.change_char;
        let current_change_char = !self.popup && self.change_char;
        let current_popup = self.popup && !self.change_char;

        match key_event.code {
            KeyCode::Esc | KeyCode::Char('q') if current_main => self
                .events
                .send(AppEvent::Quit),
            KeyCode::Char('c' | 'C') if key_event.modifiers == KeyModifiers::CONTROL => self
                .events
                .send(AppEvent::Quit),

            KeyCode::Char('h') if current_main => self
                .events
                .send(AppEvent::LeftMenu),
            KeyCode::Char('l') if current_main => self
                .events
                .send(AppEvent::RightMenu),
            KeyCode::Char('k') if current_main => self
                .events
                .send(AppEvent::UpMenu),
            KeyCode::Char('j') if current_main => self
                .events
                .send(AppEvent::DownMenu),

            KeyCode::Char('h') if current_popup => self
                .events
                .send(AppEvent::LeftSelect),
            KeyCode::Char('l') if current_popup => self
                .events
                .send(AppEvent::RightSelect),

            KeyCode::Char('K') if current_main => self
                .events
                .send(AppEvent::UpParagraph),
            KeyCode::Char('J') if current_main => self
                .events
                .send(AppEvent::DownParagraph),

            KeyCode::Enter => self
                .events
                .send(AppEvent::Enter),

            KeyCode::Char(c) if current_change_char => self
                .events
                .send(AppEvent::Key(c)),
            // Other handlers you could add here.
            _ => {}
        }
        Ok(())
    }

    /// Handles the tick event of the terminal.
    ///
    /// The tick event is where you can update the state of your application with any logic that
    /// needs to be updated at a fixed frame rate. E.g. polling a server, updating an animation.
    pub fn tick(&mut self) {
        self.cur = self
            .cur
            .min(self.scroll_length);
    }

    /// Set running to false to quit the application.
    pub fn quit(&mut self) {
        self.running = false;
    }

    pub fn left_menu(&mut self) {
        self.focus = Focus::Freq;
    }

    pub fn right_menu(&mut self) {
        self.focus = Focus::Pair;
    }

    pub fn up_menu(&mut self) {
        if self.focus == Focus::Freq {
            self.freq_select = self
                .freq_select
                .saturating_sub(1);
        }
    }

    pub fn down_menu(&mut self) {
        if self.focus == Focus::Freq {
            if self.freq_select < 25 {
                self.freq_select += 1;
            }
        }
    }

    pub fn left_select(&mut self) {
        todo!();
    }

    pub fn right_select(&mut self) {
        todo!();
    }

    pub fn up_paragraph(&mut self) {
        self.cur = self
            .cur
            .saturating_sub(1);
    }

    pub fn down_paragraph(&mut self) {
        self.cur = self
            .cur
            .saturating_add(1);
        self.cur = self
            .cur
            .min(self.scroll_length);
    }

    pub fn enter(&mut self) {
        todo!();
    }

    pub fn key(&mut self, key: char) {
        todo!();
    }
}
