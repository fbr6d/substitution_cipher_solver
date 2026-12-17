use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Layout, Margin, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span, Text},
    widgets::{
        Block, BorderType, List, ListItem, ListState, Padding, Paragraph, Scrollbar,
        ScrollbarOrientation, ScrollbarState, StatefulWidget, Widget, Wrap,
    },
};

use crate::app::{FREQ_ORDER, Focus};

use crate::app::{App, CharType};

use std::io::Write;

impl Widget for &mut App {
    /// Renders the user interface widgets.
    ///
    // This is where you add new widgets.
    // See the following resources:
    // - https://docs.rs/ratatui/latest/ratatui/widgets/index.html
    // - https://github.com/ratatui/ratatui/tree/master/examples
    fn render(self, area: Rect, buf: &mut Buffer) {
        let [rect_paragraph, rect_freq, rect_pair] = Layout::horizontal([
            Constraint::Fill(3),
            Constraint::Fill(2),
            Constraint::Fill(1),
        ])
        .areas(area);

        self.render_paragraph(rect_paragraph, buf);
        self.render_freq(rect_freq, buf);
        self.render_pair(rect_pair, buf);
    }
}

impl App {
    fn render_paragraph(&mut self, area: Rect, buf: &mut Buffer) {
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .padding(Padding::new(1, 1, 1, 1));

        let inner_area = block.inner(area);

        let original = &self
            .main_paragraph
            .string;

        let mut text_vec = Vec::new();

        for line in original {
            let mut line_vec = Vec::new();
            for chr in line {
                let styled_char = match chr.char {
                    CharType::Original(c) => Span::styled(c.to_string(), Style::new().red()),
                    CharType::Changed(c) => Span::styled(c.to_string(), Style::new().green()),
                    CharType::NoAlphabet => Span::styled(
                        chr.org_char
                            .to_string(),
                        Style::new().gray(),
                    ),
                };

                line_vec.push(styled_char);
            }
            text_vec.push(Line::from(line_vec));
        }

        let text = Text::from(text_vec);

        let paragraph = Paragraph::new(text)
            .block(block)
            .wrap(Wrap { trim: false })
            .scroll((self.cur as u16, 0));

        self.scroll_length = paragraph
            .line_count(inner_area.width)
            .saturating_sub(inner_area.height as usize + 5);

        paragraph.render(area, buf);

        let mut scrollbar_state = ScrollbarState::new(self.scroll_length).position(self.cur);

        Scrollbar::new(ScrollbarOrientation::VerticalRight)
            .begin_symbol(Some("↑"))
            .end_symbol(Some("↓"))
            .render(
                area.inner(Margin {
                    vertical: 1,
                    horizontal: 0,
                }),
                buf,
                &mut scrollbar_state,
            );
    }

    fn render_freq(&mut self, area: Rect, buf: &mut Buffer) {
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .padding(Padding::new(1, 3, 1, 1));

        let rows = self
            .frequency_pair
            .iter()
            .enumerate()
            .map(|(index, (chr, count))| {
                let bar = "█".repeat(
                    (((*count as f64 / self.frequency_pair[0].1 as f64)
                        * block
                            .inner(area)
                            .width as f64) as usize)
                        .max(1),
                );
                let padding = "░".repeat(
                    (block
                        .inner(area)
                        .width as usize)
                        .saturating_sub(
                            bar.chars()
                                .count(),
                        ),
                );
                format!("{} ➔ {} {}{padding}", chr, FREQ_ORDER[index], bar)
            })
            .map(ListItem::new);

        let mut state = ListState::default();

        state.select(Some(self.freq_select));

        let list = if self.focus == Focus::Freq {
            List::new(rows)
                .block(block)
                .highlight_symbol("> ")
                .highlight_style(
                    Style::new()
                        .bg(Color::Black)
                        .bold(),
                )
        } else {
            List::new(rows)
                .block(block)
                .highlight_symbol("> ")
                .highlight_style(
                    Style::new()
                        .bg(Color::Gray)
                        .bold(),
                )
        };

        StatefulWidget::render(list, area, buf, &mut state);
    }

    fn render_pair(&mut self, area: Rect, buf: &mut Buffer) {
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .padding(Padding::new(1, 1, 1, 1));
    }
}
