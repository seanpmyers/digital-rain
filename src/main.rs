use std::io::Write;

use rand::RngExt;

use crate::color::Color;

const COLUMNS: usize = 700usize;
const ROWS: usize = 700usize;
const CHARACTER_LIST: [char; 69] = [
    'ﾊ', 'ﾐ', 'ﾋ', 'ｰ', 'ｳ', 'ｼ', 'ﾅ', 'ﾓ', 'ﾆ', 'ｻ', 'ﾜ', 'ﾂ', 'ｵ', 'ﾘ', 'ｱ', 'ﾎ', 'ﾃ', 'ﾏ', 'ｹ',
    'ﾒ', 'ｴ', 'ｶ', 'ｷ', 'ﾑ', 'ﾕ', 'ﾗ', 'ｾ', 'ﾈ', 'ｽ', 'ﾀ', 'ﾇ', 'ﾍ', 'ｦ', 'ｲ', 'ｸ', 'ｺ', 'ｿ', 'ﾁ',
    'ﾄ', 'ﾉ', 'ﾌ', 'ﾔ', 'ﾖ', 'ﾙ', 'ﾚ', 'ﾛ', 'ﾝ', '0', '1', '2', '3', '4', '5', '7', '8', '9', 'Z',
    ':', '.', '"', '=', '*', '+', '-', '<', '>', '¦', '╌', 'ç',
];

pub mod color {
    #[derive(Copy, Clone, Debug)]
    pub struct Color {
        pub red: u8,
        pub green: u8,
        pub blue: u8,
        pub alpha: u8,
    }

    impl Color {
        pub fn from_rgba(red: u8, green: u8, blue: u8, alpha: u8) -> Self {
            Self {
                red,
                green,
                blue,
                alpha,
            }
        }
    }
}

#[derive(Debug, Copy, Clone)]
pub struct Glyph {
    pub character: char,
    pub alpha: u8,
}

impl Glyph {
    pub fn new(character: char, alpha: u8) -> Self {
        Self { character, alpha }
    }

    pub fn random_glyph_character(rng: &mut impl rand::Rng) -> char {
        CHARACTER_LIST[rng.random_range(0..CHARACTER_LIST.len())]
    }

    pub fn random(&mut self, rng: &mut impl rand::Rng) {
        self.character = Self::random_glyph_character(rng);
    }

    pub fn empty() -> Self {
        Self {
            character: ' ',
            alpha: 1,
        }
    }

    pub fn fade_color(&mut self) {
        self.alpha = self.alpha.saturating_sub(12u8);
        if self.alpha == 0 {
            self.character = ' ';
        }
    }

    pub fn render(
        &self,
        writer: &mut impl std::io::Write,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.character == ' ' || self.alpha == 0 {
            crossterm::queue!(writer, crossterm::style::Print(' '))?;
            return Ok(());
        }

        if self.alpha == u8::MAX {
            crossterm::queue!(
                writer,
                crossterm::style::SetForegroundColor(crossterm::style::Color::Yellow),
                crossterm::style::Print(self.character)
            )?;
            return Ok(());
        }

        let scale: f32 = self.alpha as f32 / 255.0f32;
        let r: u8 = 0u8;
        let g: u8 = (255.0f32 * scale) as u8;
        let b: u8 = (50.0f32 * scale) as u8;
        let color: crossterm::style::Color = crossterm::style::Color::Rgb { r, g, b };

        crossterm::queue!(
            writer,
            crossterm::style::SetForegroundColor(color),
            crossterm::style::Print(self.character),
        )?;

        Ok(())
    }
}

#[derive(Debug, Copy, Clone)]
pub struct Column {
    pub data: [Glyph; ROWS],
    pub head: usize,
    pub float_head: f32,
    pub speed: f32,
    pub len: usize,
    pub color: Color,
}

impl Column {
    pub fn new() -> Self {
        Self {
            data: [const {
                Glyph {
                    character: ' ',
                    alpha: 0u8,
                }
            }; ROWS],
            head: 0usize,
            float_head: 0f32,
            speed: 1f32,
            len: 0usize,
            color: Color::from_rgba(0, 0, 0, 1),
        }
    }

    pub fn render(
        &self,
        writer: &mut impl std::io::Write,
        row: usize,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.data[row].render(writer)?;
        Ok(())
    }

    /// Fully randomizes a column to start a new drop sequence from above the screen
    pub fn spawn_or_reset(&mut self, rng: &mut impl rand::Rng) {
        self.speed = rng.random_range(0.25f32..0.85f32);
        self.len = rng.random_range(6..22);
        // Using a negative starting position staggers when different columns first appear
        self.float_head = -(rng.random_range(0.0f32..30.0f32));
        self.head = 0;
        self.data = [const {
            Glyph {
                character: ' ',
                alpha: 0,
            }
        }; ROWS];
    }

    pub fn fade_column(&mut self, rows: usize) {
        for i in 0..rows {
            self.data[i].fade_color();
        }
    }

    pub fn step(&mut self, random_number_generator: &mut impl rand::Rng, rows: usize) {
        self.fade_column(rows);

        let old_head: usize = self.float_head.max(0f32) as usize;
        self.float_head += self.speed;
        let new_head: usize = self.float_head.max(0f32) as usize;

        if old_head > rows + self.len {
            self.spawn_or_reset(random_number_generator);
            return;
        }

        // Step 4: If our head advanced forward into a brand new row cell
        if self.float_head >= 0.0 && new_head != old_head && new_head < rows {
            self.head = new_head;

            self.data[self.head] = Glyph {
                character: Glyph::random_glyph_character(random_number_generator),
                alpha: u8::MAX,
            };

            // Soften the immediate previous head character to blend into the green fading tail
            if old_head < rows {
                self.data[old_head].alpha = 220;
            }
        }

        self.glitch(random_number_generator, rows);
    }

    pub fn glitch(&mut self, random_number_generator: &mut impl rand::Rng, rows: usize) {
        for i in 0..rows {
            if !(self.data[i].alpha > 0 && random_number_generator.random_bool(0.02)) {
                continue;
            }
            self.data[i].random(random_number_generator);
        }
    }
}

#[derive(Debug)]
pub struct DigitalRain {
    pub grid: [Column; COLUMNS],
    pub rows: usize,
    pub columns: usize,
}

impl DigitalRain {
    pub fn new(columns: usize, rows: usize) -> Self {
        Self {
            grid: [Column::new(); COLUMNS],
            rows: rows.min(ROWS),
            columns: columns.min(COLUMNS),
        }
    }

    pub fn resize(&mut self, columns: usize, rows: usize) {
        self.columns = columns;
        self.rows = rows;
    }

    pub fn render<W: std::io::Write>(
        &self,
        writer: &mut W,
    ) -> Result<(), Box<dyn std::error::Error>> {
        crossterm::queue!(writer, crossterm::cursor::Hide)?;
        crossterm::queue!(writer, crossterm::cursor::MoveTo(0u16, 0u16))?;

        for row in 0..self.rows {
            for column in 0..self.columns {
                self.grid[column].render(writer, row)?;
            }
            if row < self.rows - 1 {
                crossterm::queue!(writer, crossterm::style::Print("\r\n"))?;
            }
        }

        crossterm::queue!(writer, crossterm::style::Print("\r\n"))?;

        Ok(())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (columns, rows): (u16, u16) = crossterm::terminal::size()?;

    let mut display: DigitalRain = DigitalRain::new(columns as usize, rows as usize);

    let bytes = std::mem::size_of_val(&display);
    println!(
        "columns {columns:?} rows {rows:?}\nsize {:?}MB {:?}bytes",
        bytes as f64 / 1_000_000 as f64,
        bytes
    );

    let mut standard_output: std::io::BufWriter<std::io::Stdout> =
        std::io::BufWriter::with_capacity(2048, std::io::stdout());
    let mut random_number_generator: rand::prelude::ThreadRng = rand::rng();

    for column in display.grid.iter_mut() {
        column.spawn_or_reset(&mut random_number_generator);
    }
    crossterm::terminal::enable_raw_mode()?;
    crossterm::queue!(
        standard_output,
        crossterm::terminal::EnterAlternateScreen,
        crossterm::cursor::Hide
    )?;

    loop {
        if crossterm::event::poll(std::time::Duration::from_millis(8u64))? {
            match crossterm::event::read()? {
                crossterm::event::Event::FocusGained => {}
                crossterm::event::Event::FocusLost => {}
                crossterm::event::Event::Key(key_event) => {
                    if key_event.code == crossterm::event::KeyCode::Char('q')
                        || key_event.code == crossterm::event::KeyCode::Esc
                    {
                        break;
                    }
                }
                crossterm::event::Event::Mouse(_mouse_event) => {}
                crossterm::event::Event::Paste(_) => {}
                crossterm::event::Event::Resize(columns, rows) => {
                    display.resize(columns as usize, rows as usize);
                    crossterm::queue!(
                        standard_output,
                        crossterm::terminal::Clear(crossterm::terminal::ClearType::All)
                    )?;
                }
            }
        }

        for i in 0..display.columns {
            display.grid[i].step(&mut random_number_generator, display.rows);
        }

        display.render(&mut standard_output)?;
        standard_output.flush()?;

        std::thread::sleep(std::time::Duration::from_millis(8u64));
    }

    crossterm::execute!(
        standard_output,
        crossterm::terminal::LeaveAlternateScreen,
        crossterm::cursor::Show
    )?;
    crossterm::terminal::disable_raw_mode()?;
    Ok(())
}
