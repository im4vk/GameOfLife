# Conway's Game of Life in Rust

A fast and interactive implementation of Conway's Game of Life cellular automaton written in Rust, available in both terminal and graphical versions.

## Features

### 🖥️ **Two Versions Available:**
- **Terminal Version**: Clean, colorized terminal interface with keyboard controls
- **GUI Version**: Modern graphical interface with mouse interaction and visual controls

### 🎮 **Common Features:**
- **Interactive Controls**: Real-time controls for pausing, resetting, and pattern selection
- **Multiple Patterns**: Built-in classic patterns including glider, blinker, block, toad, beacon, pulsar, and Gosper Gun
- **Customizable Grid**: Adjustable grid size and simulation speed
- **Random Generation**: Configurable random cell density
- **Stability Detection**: Automatically detects when the simulation reaches a stable state

### ✨ **GUI-Specific Features:**
- **Mouse Interaction**: Click cells to toggle them manually
- **Visual Controls**: Sliders, buttons, and dropdowns for easy configuration
- **Real-time Statistics**: Live display of generation count, population, and more
- **Resizable Window**: Adjust window size and zoom level
- **Pattern Preview**: Visual pattern selection

## Installation

Make sure you have Rust installed on your system. If not, install it from [rustup.rs](https://rustup.rs/).

```bash
# Clone or navigate to the project directory
cd gameoflife

# Build the project
cargo build --release

# Run the simulation
cargo run
```

## Usage

### GUI Version (Recommended)

```bash
# Run the graphical version
cargo run --bin gameoflife-gui

# Or build and run the optimized version
cargo build --release --bin gameoflife-gui
./target/release/gameoflife-gui
```

The GUI version provides:
- **Easy controls** with buttons and sliders
- **Click to edit cells** directly on the grid
- **Real-time pattern switching** with visual feedback
- **Adjustable cell size** and grid dimensions
- **Statistics panel** with live updates

### Terminal Version

```bash
# Run with default settings (80x40 grid, random pattern)
cargo run --bin gameoflife

# Run with custom grid size
cargo run --bin gameoflife -- --width 100 --height 50

# Run with a specific pattern
cargo run --bin gameoflife -- --pattern glider

# Run with custom speed (delay in milliseconds)  
cargo run --bin gameoflife -- --speed 200
```

### Command Line Options

```
Options:
  -w, --width <WIDTH>          Width of the grid [default: 80]
  -H, --height <HEIGHT>        Height of the grid [default: 40]
  -s, --speed <MILLISECONDS>   Delay between generations in milliseconds [default: 100]
  -p, --pattern <PATTERN>      Initial pattern [default: random]
  -d, --density <DENSITY>      Density of random cells (0.0 to 1.0) [default: 0.3]
  -h, --help                   Print help information
```

### Available Patterns

- `random` - Random distribution of cells
- `glider` - Classic glider pattern that moves diagonally
- `blinker` - Simple oscillator that blinks between two states
- `block` - Static 2x2 block (still life)
- `toad` - 2-period oscillator
- `beacon` - 2-period oscillator
- `pulsar` - 3-period oscillator
- `gosper_gun` - Famous glider gun that produces gliders (GUI version only)

### Interactive Controls

While the simulation is running, you can use these keyboard controls:

- **`q`** - Quit the simulation
- **`r`** - Generate new random pattern
- **`c`** - Clear the grid
- **`SPACE`** - Pause/unpause the simulation
- **`1`** - Load glider pattern
- **`2`** - Load blinker pattern
- **`3`** - Load block pattern
- **`4`** - Load toad pattern
- **`5`** - Load beacon pattern
- **`6`** - Load pulsar pattern

## Examples

### Large Grid with Slow Speed
```bash
cargo run -- --width 120 --height 60 --speed 300
```

### Glider Pattern Demo
```bash
cargo run -- --pattern glider --width 50 --height 30
```

### Dense Random Pattern
```bash
cargo run -- --pattern random --density 0.5 --speed 50
```

### Pulsar Oscillator
```bash
cargo run -- --pattern pulsar --width 40 --height 40 --speed 500
```

## How It Works

Conway's Game of Life is a cellular automaton devised by mathematician John Conway. The game consists of a grid of cells that can be either alive or dead. The evolution of the grid follows these simple rules:

1. **Underpopulation**: Any live cell with fewer than two live neighbors dies
2. **Survival**: Any live cell with two or three live neighbors lives on to the next generation
3. **Overpopulation**: Any live cell with more than three live neighbors dies
4. **Reproduction**: Any dead cell with exactly three live neighbors becomes a live cell

These simple rules lead to complex and often surprising patterns that can evolve, oscillate, or even move across the grid.

## Dependencies

- `clap` - Command-line argument parsing
- `crossterm` - Cross-platform terminal manipulation
- `rand` - Random number generation

## Performance

This implementation is optimized for real-time display in the terminal. For very large grids or high-speed simulations, consider adjusting the speed parameter or grid size accordingly.

## Contributing

Feel free to submit issues, fork the repository, and create pull requests for any improvements.

## License

This project is open source and available under the MIT License.