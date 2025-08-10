use eframe::egui;
use rand::Rng;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq)]
enum Cell {
    Dead,
    Alive,
}

impl Cell {
    fn is_alive(&self) -> bool {
        matches!(self, Cell::Alive)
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
        self.generation = 0;
    }

    fn clear(&mut self) {
        for row in &mut self.grid {
            for cell in row {
                *cell = Cell::Dead;
            }
        }
        self.generation = 0;
    }

    fn set_pattern(&mut self, pattern: &str) {
        self.clear();
        match pattern {
            "glider" => self.add_glider(5, 5),
            "blinker" => self.add_blinker(self.width / 2, self.height / 2),
            "block" => self.add_block(self.width / 2, self.height / 2),
            "toad" => self.add_toad(self.width / 2, self.height / 2),
            "beacon" => self.add_beacon(self.width / 2, self.height / 2),
            "pulsar" => self.add_pulsar(self.width / 2, self.height / 2),
            "gosper_gun" => self.add_gosper_gun(5, 5),
            _ => {}
        }
    }

    fn add_glider(&mut self, x: usize, y: usize) {
        let pattern = [(1, 0), (2, 1), (0, 2), (1, 2), (2, 2)];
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
            (2, 0), (3, 0), (4, 0), (8, 0), (9, 0), (10, 0),
            (0, 2), (5, 2), (7, 2), (12, 2),
            (0, 3), (5, 3), (7, 3), (12, 3),
            (0, 4), (5, 4), (7, 4), (12, 4),
            (2, 5), (3, 5), (4, 5), (8, 5), (9, 5), (10, 5),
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

    fn add_gosper_gun(&mut self, x: usize, y: usize) {
        let pattern = [
            (1, 5), (1, 6), (2, 5), (2, 6),
            (11, 5), (11, 6), (11, 7), (12, 4), (12, 8), (13, 3), (13, 9), (14, 3), (14, 9),
            (15, 6), (16, 4), (16, 8), (17, 5), (17, 6), (17, 7), (18, 6),
            (21, 3), (21, 4), (21, 5), (22, 3), (22, 4), (22, 5), (23, 2), (23, 6),
            (25, 1), (25, 2), (25, 6), (25, 7),
            (35, 3), (35, 4), (36, 3), (36, 4)
        ];
        for (dx, dy) in pattern {
            let nx = x + dx;
            let ny = y + dy;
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
                    (Cell::Alive, 2) | (Cell::Alive, 3) => Cell::Alive,
                    (Cell::Dead, 3) => Cell::Alive,
                    _ => Cell::Dead,
                };
            }
        }
        
        self.grid = new_grid;
        self.generation += 1;
    }

    fn count_alive(&self) -> usize {
        self.grid
            .iter()
            .flatten()
            .filter(|cell| cell.is_alive())
            .count()
    }

    fn toggle_cell(&mut self, x: usize, y: usize) {
        if x < self.width && y < self.height {
            self.grid[y][x] = match self.grid[y][x] {
                Cell::Alive => Cell::Dead,
                Cell::Dead => Cell::Alive,
            };
        }
    }
}

struct GameOfLifeApp {
    game: GameOfLife,
    is_running: bool,
    speed: f32,
    last_update: Instant,
    cell_size: f32,
    selected_pattern: String,
    density: f32,
    grid_width: usize,
    grid_height: usize,
    show_grid: bool,
}

impl Default for GameOfLifeApp {
    fn default() -> Self {
        let width = 80;
        let height = 60;
        Self {
            game: GameOfLife::new(width, height),
            is_running: false,
            speed: 10.0, // Updates per second
            last_update: Instant::now(),
            cell_size: 8.0,
            selected_pattern: "random".to_string(),
            density: 0.3,
            grid_width: width,
            grid_height: height,
            show_grid: true,
        }
    }
}

impl eframe::App for GameOfLifeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Auto-step if running
        if self.is_running {
            let now = Instant::now();
            if now.duration_since(self.last_update) >= Duration::from_secs_f32(1.0 / self.speed) {
                self.game.step();
                self.last_update = now;
            }
            ctx.request_repaint();
        }

        // Control panel
        egui::SidePanel::left("controls").show(ctx, |ui| {
            ui.heading("🎮 Conway's Game of Life");
            ui.separator();

            // Simulation controls
            ui.group(|ui| {
                ui.label("Simulation");
                
                if ui.button(if self.is_running { "⏸ Pause" } else { "▶ Play" }).clicked() {
                    self.is_running = !self.is_running;
                    if self.is_running {
                        self.last_update = Instant::now();
                    }
                }
                
                if ui.button("⏹ Stop").clicked() {
                    self.is_running = false;
                }
                
                if ui.button("⏭ Step").clicked() {
                    self.game.step();
                }
                
                ui.add(egui::Slider::new(&mut self.speed, 0.1..=30.0).text("Speed (FPS)"));
            });

            ui.separator();

            // Pattern controls
            ui.group(|ui| {
                ui.label("Patterns");
                
                egui::ComboBox::from_label("Select Pattern")
                    .selected_text(&self.selected_pattern)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.selected_pattern, "random".to_string(), "Random");
                        ui.selectable_value(&mut self.selected_pattern, "glider".to_string(), "Glider");
                        ui.selectable_value(&mut self.selected_pattern, "blinker".to_string(), "Blinker");
                        ui.selectable_value(&mut self.selected_pattern, "block".to_string(), "Block");
                        ui.selectable_value(&mut self.selected_pattern, "toad".to_string(), "Toad");
                        ui.selectable_value(&mut self.selected_pattern, "beacon".to_string(), "Beacon");
                        ui.selectable_value(&mut self.selected_pattern, "pulsar".to_string(), "Pulsar");
                        ui.selectable_value(&mut self.selected_pattern, "gosper_gun".to_string(), "Gosper Gun");
                    });
                
                if self.selected_pattern == "random" {
                    ui.add(egui::Slider::new(&mut self.density, 0.0..=1.0).text("Density"));
                }
                
                if ui.button("🎲 Apply Pattern").clicked() {
                    self.is_running = false;
                    if self.selected_pattern == "random" {
                        self.game.randomize(self.density as f64);
                    } else {
                        self.game.set_pattern(&self.selected_pattern);
                    }
                }
                
                if ui.button("🗑 Clear").clicked() {
                    self.is_running = false;
                    self.game.clear();
                }
            });

            ui.separator();

            // Grid controls
            ui.group(|ui| {
                ui.label("Grid Settings");
                
                let mut width_changed = false;
                let mut height_changed = false;
                
                ui.horizontal(|ui| {
                    ui.label("Width:");
                    width_changed = ui.add(egui::DragValue::new(&mut self.grid_width).clamp_range(10..=2000)).changed();
                });
                
                ui.horizontal(|ui| {
                    ui.label("Height:");
                    height_changed = ui.add(egui::DragValue::new(&mut self.grid_height).clamp_range(10..=1500)).changed();
                });
                
                if width_changed || height_changed {
                    self.game = GameOfLife::new(self.grid_width, self.grid_height);
                }
                
                ui.add(egui::Slider::new(&mut self.cell_size, 1.0..=20.0).text("Cell Size"));
                ui.checkbox(&mut self.show_grid, "Show Grid Lines");
            });

            ui.separator();

            // Statistics
            ui.group(|ui| {
                ui.label("Statistics");
                ui.label(format!("Generation: {}", self.game.generation));
                ui.label(format!("Live Cells: {}", self.game.count_alive()));
                ui.label(format!("Grid: {}×{}", self.game.width, self.game.height));
                ui.label(format!("Population: {:.1}%", 
                    (self.game.count_alive() as f64 / (self.game.width * self.game.height) as f64) * 100.0));
            });
        });

        // Main game area
        egui::CentralPanel::default().show(ctx, |ui| {
            let available_rect = ui.available_rect_before_wrap();
            let painter = ui.painter();

            // Calculate grid position to center it
            let grid_width_px = self.game.width as f32 * self.cell_size;
            let grid_height_px = self.game.height as f32 * self.cell_size;
            
            let start_x = available_rect.left() + (available_rect.width() - grid_width_px) / 2.0;
            let start_y = available_rect.top() + (available_rect.height() - grid_height_px) / 2.0;

            // Draw cells
            for (y, row) in self.game.grid.iter().enumerate() {
                for (x, cell) in row.iter().enumerate() {
                    let cell_rect = egui::Rect::from_min_size(
                        egui::pos2(
                            start_x + x as f32 * self.cell_size,
                            start_y + y as f32 * self.cell_size,
                        ),
                        egui::vec2(self.cell_size, self.cell_size),
                    );

                    let color = match cell {
                        Cell::Alive => egui::Color32::from_rgb(0, 255, 0),
                        Cell::Dead => egui::Color32::from_rgb(20, 20, 20),
                    };

                    painter.rect_filled(cell_rect, 0.0, color);

                    // Draw grid lines
                    if self.show_grid && self.cell_size > 4.0 {
                        painter.rect_stroke(
                            cell_rect,
                            0.0,
                            egui::Stroke::new(0.5, egui::Color32::from_rgb(60, 60, 60)),
                        );
                    }
                }
            }

            // Handle mouse clicks for cell editing
            if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
                if available_rect.contains(pos) && ui.input(|i| i.pointer.primary_clicked()) {
                    let grid_x = ((pos.x - start_x) / self.cell_size) as usize;
                    let grid_y = ((pos.y - start_y) / self.cell_size) as usize;
                    
                    if grid_x < self.game.width && grid_y < self.game.height {
                        self.game.toggle_cell(grid_x, grid_y);
                    }
                }
            }

            // Instructions
            ui.allocate_ui_at_rect(
                egui::Rect::from_min_size(
                    egui::pos2(available_rect.left() + 10.0, available_rect.bottom() - 40.0),
                    egui::vec2(400.0, 30.0),
                ),
                |ui| {
                    ui.label("💡 Click on cells to toggle them manually");
                },
            );
        });
    }
}

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            .with_title("Conway's Game of Life")
            .with_resizable(true),
        ..Default::default()
    };

    eframe::run_native(
        "Conway's Game of Life",
        options,
        Box::new(|_cc| Box::new(GameOfLifeApp::default())),
    )
}