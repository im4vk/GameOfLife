use clap::{Arg, Command};
use crossterm::{
    cursor::{self, Hide, Show},
    event::{self, Event, KeyCode},
    execute,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{self, ClearType},
};
use rand::Rng;
use std::io::{self, stdout};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq)]
enum Cell {
    Dead,
    Alive,
}

impl Cell {
    fn is_alive(&self) -> bool {
        matches!(self, Cell::Alive)
    }

    fn to_char(&self) -> char {
        match self {
            Cell::Alive => '█',
            Cell::Dead => ' ',
        }
    }
}

struct GameOfLife {
    width: usize,
    height: usize,
    grid: Vec<Vec<Cell>>,
    generation: u64,
}

impl GameOfLife {
    fn new(width: usize, height: usize) -> Self {
        let grid = vec![vec![Cell::Dead; width]; height];
        Self {
            width,
            height,
            grid,
            generation: 0,
        }
    }

    fn randomize(&mut self, density: f64) {
        let mut rng = rand::thread_rng();
        for row in &mut self.grid {
            for cell in row {
                *cell = if rng.gen::<f64>() < density {
                    Cell::Alive
                } else {
                    Cell::Dead
                };
            }
        }
    }

    fn set_pattern(&mut self, pattern: &str) {
        self.clear();
        match pattern {
            "glider" => self.add_glider(1, 1),
            "blinker" => self.add_blinker(self.width / 2, self.height / 2),
            "block" => self.add_block(self.width / 2, self.height / 2),
            "toad" => self.add_toad(self.width / 2, self.height / 2),
            "beacon" => self.add_beacon(self.width / 2, self.height / 2),
            "pulsar" => self.add_pulsar(self.width / 2, self.height / 2),
            _ => {
                // Default to random if pattern not recognized
                self.randomize(0.3);
            }
        }
    }

    fn clear(&mut self) {
        for row in &mut self.grid {
            for cell in row {
                *cell = Cell::Dead;
            }
        }
        self.generation = 0;
    }

    fn add_glider(&mut self, x: usize, y: usize) {
        let pattern = [
            (1, 0), (2, 1), (0, 2), (1, 2), (2, 2)
        ];
        for (dx, dy) in pattern {
            let nx = x + dx;
            let ny = y + dy;
            if nx < self.width && ny < self.height {
                self.grid[ny][nx] = Cell::Alive;
            }
        }
    }

    fn add_blinker(&mut self, x: usize, y: usize) {
        let pattern = [(0, 0), (1, 0), (2, 0)];
        for (dx, dy) in pattern {
            let nx = x + dx;
            let ny = y + dy;
            if nx < self.width && ny < self.height {
                self.grid[ny][nx] = Cell::Alive;
            }
        }
    }

    fn add_block(&mut self, x: usize, y: usize) {
        let pattern = [(0, 0), (1, 0), (0, 1), (1, 1)];
        for (dx, dy) in pattern {
            let nx = x + dx;
            let ny = y + dy;
            if nx < self.width && ny < self.height {
                self.grid[ny][nx] = Cell::Alive;
            }
        }
    }

    fn add_toad(&mut self, x: usize, y: usize) {
        let pattern = [(1, 0), (2, 0), (3, 0), (0, 1), (1, 1), (2, 1)];
        for (dx, dy) in pattern {
            let nx = x + dx;
            let ny = y + dy;
            if nx < self.width && ny < self.height {
                self.grid[ny][nx] = Cell::Alive;
            }
        }
    }

    fn add_beacon(&mut self, x: usize, y: usize) {
        let pattern = [
            (0, 0), (1, 0), (0, 1), (1, 1),
            (2, 2), (3, 2), (2, 3), (3, 3)
        ];
        for (dx, dy) in pattern {
            let nx = x + dx;
            let ny = y + dy;
            if nx < self.width && ny < self.height {
                self.grid[ny][nx] = Cell::Alive;
            }
        }
    }

    fn add_pulsar(&mut self, x: usize, y: usize) {
        let pattern = [
            // Top part
            (2, 0), (3, 0), (4, 0), (8, 0), (9, 0), (10, 0),
            (0, 2), (5, 2), (7, 2), (12, 2),
            (0, 3), (5, 3), (7, 3), (12, 3),
            (0, 4), (5, 4), (7, 4), (12, 4),
            (2, 5), (3, 5), (4, 5), (8, 5), (9, 5), (10, 5),
            // Bottom part (mirrored)
            (2, 7), (3, 7), (4, 7), (8, 7), (9, 7), (10, 7),
            (0, 8), (5, 8), (7, 8), (12, 8),
            (0, 9), (5, 9), (7, 9), (12, 9),
            (0, 10), (5, 10), (7, 10), (12, 10),
            (2, 12), (3, 12), (4, 12), (8, 12), (9, 12), (10, 12),
        ];
        for (dx, dy) in pattern {
            let nx = x.saturating_sub(6) + dx;
            let ny = y.saturating_sub(6) + dy;
            if nx < self.width && ny < self.height {
                self.grid[ny][nx] = Cell::Alive;
            }
        }
    }

    fn count_neighbors(&self, x: usize, y: usize) -> u8 {
        let mut count = 0;
        for dy in -1..=1i32 {
            for dx in -1..=1i32 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                
                let nx = x as i32 + dx;
                let ny = y as i32 + dy;
                
                if nx >= 0 && nx < self.width as i32 && ny >= 0 && ny < self.height as i32 {
                    if self.grid[ny as usize][nx as usize].is_alive() {
                        count += 1;
                    }
                }
            }
        }
        count
    }

    fn step(&mut self) {
        let mut new_grid = self.grid.clone();
        
        for y in 0..self.height {
            for x in 0..self.width {
                let neighbors = self.count_neighbors(x, y);
                let current_cell = self.grid[y][x];
                
                new_grid[y][x] = match (current_cell, neighbors) {
                    // Live cell with 2 or 3 neighbors survives
                    (Cell::Alive, 2) | (Cell::Alive, 3) => Cell::Alive,
                    // Dead cell with exactly 3 neighbors becomes alive
                    (Cell::Dead, 3) => Cell::Alive,
                    // All other cells die or stay dead
                    _ => Cell::Dead,
                };
            }
        }
        
        self.grid = new_grid;
        self.generation += 1;
    }

    fn display(&self) -> io::Result<()> {
        // Clear screen and move cursor to top-left
        execute!(
            stdout(),
            terminal::Clear(ClearType::All),
            cursor::MoveTo(0, 0)
        )?;
        
        // Display header
        execute!(
            stdout(),
            SetForegroundColor(Color::Cyan),
            Print(format!("Game of Life - Generation: {}\n", self.generation)),
            Print("Press 'q' to quit, 'r' to randomize, 'c' to clear, SPACE to pause\n"),
            ResetColor
        )?;

        // Display grid
        for row in &self.grid {
            for cell in row {
                let color = match cell {
                    Cell::Alive => Color::Green,
                    Cell::Dead => Color::DarkGrey,
                };
                execute!(
                    stdout(),
                    SetForegroundColor(color),
                    Print(cell.to_char()),
                    ResetColor
                )?;
            }
            execute!(stdout(), Print("\n"))?;
        }

        // Display statistics at the bottom
        execute!(
            stdout(),
            SetForegroundColor(Color::Yellow),
            Print(format!("\nLive cells: {} | Grid: {}x{}", 
                self.count_alive(), self.width, self.height)),
            ResetColor
        )?;

        Ok(())
    }

    fn count_alive(&self) -> usize {
        self.grid
            .iter()
            .flatten()
            .filter(|cell| cell.is_alive())
            .count()
    }
}

fn main() -> io::Result<()> {
    let matches = Command::new("Game of Life")
        .version("0.1.0")
        .author("Your Name")
        .about("Conway's Game of Life simulation in Rust")
        .arg(
            Arg::new("width")
                .short('w')
                .long("width")
                .value_name("WIDTH")
                .help("Width of the grid")
                .default_value("80")
        )
        .arg(
            Arg::new("height")
                .short('H')
                .long("height")
                .value_name("HEIGHT")
                .help("Height of the grid")
                .default_value("40")
        )
        .arg(
            Arg::new("speed")
                .short('s')
                .long("speed")
                .value_name("MILLISECONDS")
                .help("Delay between generations in milliseconds")
                .default_value("100")
        )
        .arg(
            Arg::new("pattern")
                .short('p')
                .long("pattern")
                .value_name("PATTERN")
                .help("Initial pattern (random, glider, blinker, block, toad, beacon, pulsar)")
                .default_value("random")
        )
        .arg(
            Arg::new("density")
                .short('d')
                .long("density")
                .value_name("DENSITY")
                .help("Density of random cells (0.0 to 1.0)")
                .default_value("0.3")
        )
        .get_matches();

    let width: usize = matches.get_one::<String>("width").unwrap().parse().unwrap_or(80);
    let height: usize = matches.get_one::<String>("height").unwrap().parse().unwrap_or(40);
    let speed: u64 = matches.get_one::<String>("speed").unwrap().parse().unwrap_or(100);
    let pattern = matches.get_one::<String>("pattern").unwrap();
    let density: f64 = matches.get_one::<String>("density").unwrap().parse().unwrap_or(0.3);

    // Initialize terminal
    terminal::enable_raw_mode()?;
    execute!(stdout(), Hide)?;

    let mut game = GameOfLife::new(width, height);
    
    if pattern == "random" {
        game.randomize(density);
    } else {
        game.set_pattern(pattern);
    }

    let mut paused = false;
    let mut last_alive_count = 0;
    let mut stable_generations = 0;

    loop {
        // Display the current state
        game.display()?;

        // Check for stability (no change in alive cells for several generations)
        let current_alive = game.count_alive();
        if current_alive == last_alive_count {
            stable_generations += 1;
        } else {
            stable_generations = 0;
        }
        last_alive_count = current_alive;

        if stable_generations > 10 {
            execute!(
                stdout(),
                SetForegroundColor(Color::Red),
                Print(" | STABLE - Press 'r' for new pattern"),
                ResetColor
            )?;
        }

        // Check for input (non-blocking)
        if event::poll(Duration::from_millis(speed))? {
            if let Event::Key(key_event) = event::read()? {
                match key_event.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Char('r') => {
                        game.randomize(density);
                        stable_generations = 0;
                    }
                    KeyCode::Char('c') => {
                        game.clear();
                        stable_generations = 0;
                    }
                    KeyCode::Char(' ') => {
                        paused = !paused;
                    }
                    KeyCode::Char('1') => game.set_pattern("glider"),
                    KeyCode::Char('2') => game.set_pattern("blinker"),
                    KeyCode::Char('3') => game.set_pattern("block"),
                    KeyCode::Char('4') => game.set_pattern("toad"),
                    KeyCode::Char('5') => game.set_pattern("beacon"),
                    KeyCode::Char('6') => game.set_pattern("pulsar"),
                    _ => {}
                }
            }
        }

        if !paused {
            game.step();
        }
    }

    // Cleanup
    terminal::disable_raw_mode()?;
    execute!(
        stdout(),
        Show,
        terminal::Clear(ClearType::All),
        cursor::MoveTo(0, 0)
    )?;

    println!("Thanks for playing Conway's Game of Life!");
    Ok(())
}