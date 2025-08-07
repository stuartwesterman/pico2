#![no_std]
#![no_main]

// use core::sync::atomic::{AtomicBool, Ordering};
use embassy_executor::Spawner;
use embassy_rp::block::ImageDef;

use embassy_rp::peripherals;
use embassy_rp::spi::{self, Async, Blocking, Config, Spi};
//use embassy_rp::peripherals::I2C1;
use embassy_rp::{self as hal};
use embassy_time::{Duration, Timer};
use {defmt_rtt as _, panic_probe as _};

//use embassy_rp::bind_interrupts;
//use embassy_rp::gpio::{Input, Pull};
use embassy_rp::gpio::{Level, Output};

// display geometry
const DISPLAY_WIDTH: u16 = 160;
const DISPLAY_HEIGHT: u16 = 80;
// Offset values based on your observations
const X_OFFSET: u16 = 1; // Start from column 1
const Y_OFFSET: u16 = 26; // Start from row 26 (typical for these displays)

// ST7735S Commands
const ST7735_NOP: u8 = 0x00;
const ST7735_SWRESET: u8 = 0x01;
const ST7735_SLPOUT: u8 = 0x11;
const ST7735_NORON: u8 = 0x13;
const ST7735_INVOFF: u8 = 0x20;
const ST7735_DISPON: u8 = 0x29;
const ST7735_CASET: u8 = 0x2A;
const ST7735_RASET: u8 = 0x2B;
const ST7735_RAMWR: u8 = 0x2C;
const ST7735_MADCTL: u8 = 0x36;
const ST7735_COLMOD: u8 = 0x3A;

// Color definitions (RGB565 format)
const BLACK: u16 = 0x0000;
const BLUE: u16 = 0x001F;
const RED: u16 = 0xF800;
const GREEN: u16 = 0x07E0;
const CYAN: u16 = 0x07FF;
const MAGENTA: u16 = 0xF81F;
const YELLOW: u16 = 0xFFE0;
const WHITE: u16 = 0xFFFF;

/// Tell boot ROM about our applicaiton
#[unsafe(link_section = ".start_block")]
#[used]
pub static IMAGE_DEF: ImageDef = hal::block::ImageDef::secure_exe();

struct ST7735<'d> {
    spi: Spi<'d, peripherals::SPI1, spi::Blocking>,
    dc: Output<'d>,
    rst: Output<'d>,
    cs: Output<'d>,
    blk: Output<'d>,
}

impl<'d> ST7735<'d> {
    pub fn new(
        spi: Spi<'d, peripherals::SPI1, spi::Blocking>,
        dc: Output<'d>,
        rst: Output<'d>,
        cs: Output<'d>,
        blk: Output<'d>,
    ) -> Self {
        Self {
            spi,
            dc,
            rst,
            cs,
            blk,
        }
    }

    async fn write_command(&mut self, command: u8) {
        // DC pin low for command
        self.dc.set_low();
        // CS pin low to select the device
        self.cs.set_low();

        // Send command byte
        let buf = [command];
        self.spi.blocking_write(&buf).unwrap();

        // CS pin high to deselect
        self.cs.set_high();
    }

    async fn write_data(&mut self, data: &[u8]) {
        // DC pin high for data
        self.dc.set_high();
        // CS pin low to select the device
        self.cs.set_low();

        // Send data bytes
        self.spi.blocking_write(data).unwrap();

        // CS pin high to deselect
        self.cs.set_high();
    }

    pub async fn init(&mut self) {
        // Hardware reset
        // Reset sequence
        self.rst.set_high();
        Timer::after(Duration::from_millis(10)).await;
        self.rst.set_low();
        Timer::after(Duration::from_millis(50)).await;
        self.rst.set_high();
        Timer::after(Duration::from_millis(120)).await;

        // Standard init commands
        self.write_command(ST7735_SWRESET).await;
        Timer::after(Duration::from_millis(120)).await;

        self.write_command(ST7735_SLPOUT).await;
        Timer::after(Duration::from_millis(120)).await;

        // Set color mode to 16-bit per pixel (RGB565)
        self.write_command(ST7735_COLMOD).await;
        self.write_data(&[0x05]).await;

        // Try MADCTL value 0x60 as it seemed closest
        self.write_command(ST7735_MADCTL).await;
        self.write_data(&[0x60]).await;

        // Display on
        self.write_command(ST7735_NORON).await;
        self.write_command(ST7735_DISPON).await;
        Timer::after(Duration::from_millis(100)).await;

        // Turn backlight on
        self.blk.set_high();
        // Backlight on
        self.blk.set_high();
        Timer::after(Duration::from_millis(100)).await;
        self.blk.set_low();
        Timer::after(Duration::from_millis(100)).await;
        self.blk.set_high();
        Timer::after(Duration::from_millis(100)).await;
        self.blk.set_low();
        Timer::after(Duration::from_millis(100)).await;
        self.blk.set_high();
        Timer::after(Duration::from_millis(100)).await;
        self.blk.set_low();
        Timer::after(Duration::from_millis(100)).await;
        self.blk.set_high();
        Timer::after(Duration::from_millis(100)).await;
        self.blk.set_low();
        Timer::after(Duration::from_millis(100)).await;
        self.blk.set_high();
        Timer::after(Duration::from_millis(100)).await;
        self.blk.set_low();
        Timer::after(Duration::from_millis(100)).await;

        // Turn on backlight
        self.blk.set_high();
    }

    pub async fn set_address_window(&mut self, x: u16, y: u16, x1: u16, y1: u16) {
        // Apply the offsets
        let x_start = x + X_OFFSET;
        let x_end = x1 + X_OFFSET;
        let y_start = y + Y_OFFSET;
        let y_end = y1 + Y_OFFSET;

        // Set column address
        self.write_command(ST7735_CASET).await;
        self.write_data(&[
            (x_start >> 8) as u8,
            (x_start & 0xFF) as u8,
            (x_end >> 8) as u8,
            (x_end & 0xFF) as u8,
        ])
        .await;

        // Set row address
        self.write_command(ST7735_RASET).await;
        self.write_data(&[
            (y_start >> 8) as u8,
            (y_start & 0xFF) as u8,
            (y_end >> 8) as u8,
            (y_end & 0xFF) as u8,
        ])
        .await;

        // Write to RAM
        self.write_command(ST7735_RAMWR).await;
    }

    pub async fn draw_pixel(&mut self, x: u16, y: u16, color: u16) {
        if x >= DISPLAY_WIDTH || y >= DISPLAY_HEIGHT {
            return;
        }

        self.set_address_window(x, y, x, y).await;

        // Send color data (RGB565)
        let color_data = [(color >> 8) as u8, (color & 0xFF) as u8];
        self.write_data(&color_data).await;
    }

    pub async fn fill_rect(&mut self, x: u16, y: u16, w: u16, h: u16, color: u16) {
        if x >= DISPLAY_WIDTH || y >= DISPLAY_HEIGHT {
            return;
        }

        let x1 = core::cmp::min(x + w - 1, DISPLAY_WIDTH - 1);
        let y1 = core::cmp::min(y + h - 1, DISPLAY_HEIGHT - 1);

        // Debug output
        //defmt::info!(
        //"Fill rect: ({}, {}) to ({}, {}) with color 0x{:04x}",
        //x,
        //y,
        //x1,
        //y1,
        //color
        //);

        self.set_address_window(x, y, x1, y1).await;

        // DC pin high for data
        self.dc.set_high();
        // CS pin low to select the device
        self.cs.set_low();

        // Send color data for each pixel
        let color_high = (color >> 8) as u8;
        let color_low = (color & 0xFF) as u8;

        // Calculate total number of pixels
        let num_pixels = (x1 - x + 1) as usize * (y1 - y + 1) as usize;

        // Make sure we're actually writing the correct color data
        let color_bytes = [color_high, color_low];
        //defmt::info!(
        //"Writing color bytes: [{:02x}, {:02x}]",
        //color_high,
        //color_low
        //);

        // Send color data for each pixel
        for _ in 0..num_pixels {
            // Use the color_bytes array to ensure we're using the color
            self.spi.blocking_write(&color_bytes).unwrap();
        }

        // CS pin high to deselect
        self.cs.set_high();
    }

    pub async fn fill_screen(&mut self, color: u16) {
        self.fill_rect(0, 0, DISPLAY_WIDTH, DISPLAY_HEIGHT, color)
            .await;
    }

    // Simple color test without window setting
    pub async fn simple_color_test(&mut self, color: u16) {
        // Set column/row to full display with the correct dimensions
        self.write_command(ST7735_CASET).await;
        self.write_data(&[0x00, 0x00, 0x00, 0x4F]).await; // 0 to 79

        self.write_command(ST7735_RASET).await;
        self.write_data(&[0x00, 0x00, 0x00, 0x9F]).await; // 0 to 159

        // Start RAM write
        self.write_command(ST7735_RAMWR).await;

        // DC to data mode
        self.dc.set_high();
        // Select chip
        self.cs.set_low();

        let color_high = (color >> 8) as u8;
        let color_low = (color & 0xFF) as u8;
        let color_bytes = [color_high, color_low];

        // Fill entire display with color - use the correct number of pixels
        for _ in 0..(80 * 160) {
            self.spi.blocking_write(&color_bytes).unwrap();
        }

        // Deselect chip
        self.cs.set_high();
    }

    pub async fn test_pattern(&mut self) {
        // Top-left quadrant: Red
        self.fill_rect(0, 0, DISPLAY_WIDTH / 2, DISPLAY_HEIGHT / 2, 0xF800)
            .await;

        // Top-right quadrant: Green
        self.fill_rect(
            DISPLAY_WIDTH / 2,
            0,
            DISPLAY_WIDTH / 2,
            DISPLAY_HEIGHT / 2,
            0x07E0,
        )
        .await;

        // Bottom-left quadrant: Blue
        self.fill_rect(
            0,
            DISPLAY_HEIGHT / 2,
            DISPLAY_WIDTH / 2,
            DISPLAY_HEIGHT / 2,
            0x001F,
        )
        .await;

        // Bottom-right quadrant: Yellow
        self.fill_rect(
            DISPLAY_WIDTH / 2,
            DISPLAY_HEIGHT / 2,
            DISPLAY_WIDTH / 2,
            DISPLAY_HEIGHT / 2,
            0xFFE0,
        )
        .await;
    }
}

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_rp::init(Default::default());

    // Configure SPI
    let mut config = Config::default();
    config.frequency = 8_000_000; // 8 MHz
    config.phase = spi::Phase::CaptureOnFirstTransition;
    config.polarity = spi::Polarity::IdleLow;
    let spi = Spi::new_blocking_txonly(p.SPI1, p.PIN_10, p.PIN_11, config);

    // Configure control pins with the CORRECT pin assignments
    let dc = Output::new(p.PIN_12, Level::Low); // Data/Command on GP12
    let rst = Output::new(p.PIN_13, Level::High); // Reset on GP13
    let cs = Output::new(p.PIN_14, Level::High); // Chip Select
    let blk = Output::new(p.PIN_15, Level::Low); // Backlight

    // Set up display
    let mut display = ST7735::new(spi, dc, rst, cs, blk);
    display.init().await;

    // LED for visual reference
    let mut led = Output::new(p.PIN_25, Level::Low);

    // Define some colors (RGB565 format)
    let red = 0xF800;
    let green = 0x07E0;
    let blue = 0x001F;
    let yellow = 0xFFE0;

    loop {
        led.set_high();
        Timer::after_millis(250).await;

        // Try quadrant test pattern
        display.test_pattern().await;
        Timer::after_millis(2000).await;

        // Full screen colors
        display.fill_screen(0xF800).await; // Red
        Timer::after_millis(1000).await;

        led.set_low();
        Timer::after_millis(250).await;

        display.fill_screen(0x07E0).await; // Green
        Timer::after_millis(1000).await;
    }
}
