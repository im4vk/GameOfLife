#!/bin/bash

echo "Conway's Game of Life Demo"
echo "=========================="
echo ""

echo "GUI VERSION (Recommended):"
echo "0. Launch GUI version with visual controls:"
echo "cargo run --bin gameoflife-gui"
echo ""

echo "TERMINAL VERSION:"
echo "1. Basic random pattern:"
echo "cargo run --bin gameoflife"
echo ""

echo "2. Glider pattern demo:"
echo "cargo run --bin gameoflife -- --pattern glider --width 50 --height 30"
echo ""

echo "3. Pulsar oscillator:"
echo "cargo run --bin gameoflife -- --pattern pulsar --width 40 --height 40 --speed 500"
echo ""

echo "4. Dense random pattern:"
echo "cargo run --bin gameoflife -- --pattern random --density 0.5 --speed 100"
echo ""

echo "5. Large grid with multiple patterns (press 1-6 for different patterns):"
echo "cargo run --bin gameoflife -- --width 100 --height 50 --speed 150"
echo ""

echo "Interactive controls while running:"
echo "- q: quit"
echo "- r: randomize"
echo "- c: clear"
echo "- SPACE: pause/unpause"
echo "- 1-6: load different patterns"
echo ""

read -p "Which demo would you like to run? (0-5): " choice

case $choice in
    0)
        cargo run --bin gameoflife-gui
        ;;
    1)
        cargo run --bin gameoflife
        ;;
    2)
        cargo run --bin gameoflife -- --pattern glider --width 50 --height 30
        ;;
    3)
        cargo run --bin gameoflife -- --pattern pulsar --width 40 --height 40 --speed 500
        ;;
    4)
        cargo run --bin gameoflife -- --pattern random --density 0.5 --speed 100
        ;;
    5)
        cargo run --bin gameoflife -- --width 100 --height 50 --speed 150
        ;;
    *)
        echo "Invalid choice. Running GUI version..."
        cargo run --bin gameoflife-gui
        ;;
esac