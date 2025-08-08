# Pico2 ST7735S Display Driver

A Rust embedded project for the Raspberry Pi Pico 2 (RP2350) that interfaces with an ST7735S LCD display using Embassy async framework.

## Overview

This project demonstrates how to control an ST7735S TFT LCD display (160x80 pixels) connected to a Raspberry Pi Pico 2. The implementation uses the Embassy embedded async framework for efficient, non-blocking hardware control.

## Features

- **ST7735S LCD Driver**: Complete implementation of ST7735S display controller commands
- **RGB565 Color Support**: 16-bit color format with predefined color constants
- **Async/Await Programming**: Built with Embassy framework for efficient async operations
- **SPI Communication**: High-speed SPI interface for display data transfer
- **Hardware Abstraction**: Clean API for drawing pixels, rectangles, and patterns
- **Display Functions**:
  - Pixel-level drawing
  - Rectangle filling
  - Full screen fills
  - Test patterns
  - Backlight control

## Hardware Requirements

- **Raspberry Pi Pico 2** (RP2350 microcontroller)
- **ST7735S LCD Display** (160x80 resolution)
- **SPI Connections**:
  - MOSI: GPIO 11 (Pin 15)
  - SCK: GPIO 10 (Pin 14)
  - DC (Data/Command): GPIO 12 (Pin 16)
  - RST (Reset): GPIO 13 (Pin 17)
  - CS (Chip Select): GPIO 14 (Pin 19)
  - BLK (Backlight): GPIO 15 (Pin 20)

## Display Specifications

- **Resolution**: 160x80 pixels
- **Color Format**: RGB565 (16-bit)
- **Interface**: SPI
- **Controller**: ST7735S
- **Coordinate System**: (0,0) at top-left, with display offsets applied

## Project Structure

```
├── src/
│   └── main.rs          # Main application code and ST7735 driver
├── Cargo.toml          # Project dependencies and configuration
├── build.rs            # Build script for linker setup
├── memory.x            # Memory layout for RP2350
├── rp235x_riscv.x      # RISC-V specific linker script
└── README.md           # This file
```

## Dependencies

- **embassy-executor**: Async executor for embedded systems
- **embassy-rp**: RP2350-specific Embassy HAL
- **embassy-time**: Timer and delay utilities
- **cortex-m**: ARM Cortex-M runtime
- **embedded-graphics**: Graphics primitives support
- **defmt-rtt**: Debug logging over RTT

## Building and Flashing

1. **Install Rust and required targets**:
   ```bash
   rustup target add thumbv8m.main-none-eabihf
   ```

2. **Build the project**:
   ```bash
   cargo build --release
   ```

3. **Flash to Pico 2**:
   - Hold BOOTSEL button while connecting USB
   - Copy the generated UF2 file to the Pico drive
   - Or use `cargo run` with appropriate runner configuration

## Code Structure

### ST7735 Driver Implementation

The `ST7735` struct provides a complete interface for the display controller:

- **Initialization**: Hardware reset and display setup
- **Command Interface**: Low-level command and data transmission
- **Drawing Primitives**: Pixel, rectangle, and screen operations
- **Color Management**: RGB565 format with predefined constants

### Main Loop

The application demonstrates the display capabilities with:
1. Quadrant test pattern (red, green, blue, yellow squares)
2. Full-screen color cycling
3. LED status indication

## Display Coordinates

The display uses a coordinate system with hardware-specific offsets:
- **X Offset**: 1 pixel
- **Y Offset**: 26 pixels
- **Usable Area**: 160x80 pixels starting from offset position

## Color Constants

Predefined RGB565 colors:
```rust
const BLACK: u16 = 0x0000;
const BLUE: u16 = 0x001F;
const RED: u16 = 0xF800;
const GREEN: u16 = 0x07E0;
const CYAN: u16 = 0x07FF;
const MAGENTA: u16 = 0xF81F;
const YELLOW: u16 = 0xFFE0;
const WHITE: u16 = 0xFFFF;
```

## API Usage Examples

```rust
// Initialize display
let mut display = ST7735::new(spi, dc, rst, cs, blk);
display.init().await;

// Draw a red pixel at (10, 10)
display.draw_pixel(10, 10, RED).await;

// Fill a blue rectangle
display.fill_rect(20, 20, 50, 30, BLUE).await;

// Fill entire screen with green
display.fill_screen(GREEN).await;
```

## Performance

- **SPI Frequency**: 8 MHz for fast data transfer
- **Async Operations**: Non-blocking display updates
- **Memory Efficient**: Minimal RAM usage with streaming pixel data

## Development Notes

- Uses `no_std` environment suitable for microcontrollers
- Embassy framework provides efficient async/await support
- RTT debugging available for development
- Hardware-specific memory layout for RP2350

