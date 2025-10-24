#![no_std]
#![no_main]
#![feature(abi_avr_interrupt)] // Experimental, from avr_device.

use avr_device::asm::delay_cycles;
use avr_device::asm::nop;
use avr_device::attiny3217 as io;

// TLC5947 is the led driver.
// PA1 = MOSI
// PA3 = SCK
// PA5 = Latch
const CHANNELS_PER_CHIP: usize = 16;

// Our panic handler. It hangs forever.
// In a real world use-case, this can be used to put the device into a
// fail-state mode (shutting off motors, power, ...)
#[cfg(not(doc))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    // disable interrupts - firmware has panicked so no ISRs should continue running
    // avr_device::interrupt::disable();

    // SAFETY: Because main() already has references to the peripherals this is an unsafe
    // operation - but because no other code can run after the panic handler was called,
    // we know it is okay.
    // Only use if you need IO:
    let io: avr_device::attiny3217::Peripherals = unsafe { avr_device::attiny3217::Peripherals::steal() };

    io.PORTC.dirset().write(|w| w.pc0().bit(true));

    // Blink Red LED connected to pin C0 
    loop {
        io.PORTC.outset().write(|w| w.pc0().set_bit());
        delay_cycles(1_000_000);
        io.PORTC.outclr().write(|w| w.pc0().set_bit());
        delay_cycles(1_000_000);    
    }
}

fn setup_spi0(spi: &io::SPI0, porta: &io::PORTA) {
    // Set PA1, PA3 and PA5 as outputs.
    porta.dirset().write(|w| { 
       w.pa1().bit(true)
        .pa3().bit(true)
        .pa5().bit(true) });

    // Enable and confgiure SPI to master
    spi.ctrla().write(|w| {
       w.master().bit(true)
        .enable().bit(true)    
    });

    // 
    spi.ctrlb().write(|w| {
       w.bufen().bit(true)
        .bufwr().bit(true)
        .ssd().bit(true)
        .mode()._0()
    });
}

fn send_data(spi: &io::SPI0, porta: &io::PORTA) {
    // Set latch pin LOW
    porta.outclr().write(|w| w.pa5().bit(true));

    let mut streamer = BitStreamer::new();
    
    for _n in 1..CHANNELS_PER_CHIP*2{
        let byte_to_send = streamer.next_byte();
    
        spi.data()
                .write(|w| unsafe { w.bits(byte_to_send) });
            while spi.intflags().read().txcif().bit_is_clear() {
                nop();
            }
    }
    
    // Pulse latch pin HIGH to output latched data onto LEDs
    porta.outset().write(|w| w.pa5().bit(true));
    // delay to ensure latch is registered
    delay_cycles(100);
    // Set latch pin LOW
    porta.outclr().write(|w| w.pa5().bit(true));
}


// 001 green
// 010 blue
// 100 red
// const PATTERN: u16 = 0b100_100_100_100_100;
// const PATTERN: u16 = 0b010_010_010_010_010;
const PATTERN: u16 = 0b001_001_001_001_001;
/// Length of the pattern in bits
const PAT_LEN: usize = 15;

/// Helper that turns the infinite bit‑stream into a byte iterator.
/// It keeps an internal shift‑register (`buf`) and a count of how many
/// valid bits are currently stored (`bits`). Each call to `next()`
/// returns the next full byte (or `None` if the caller stops early).
struct BitStreamer {
    /// Holds the bits that have been loaded but not yet emitted.
    buf: u32,
    /// Number of valid bits currently in `buf`.
    bits: usize,
}

impl BitStreamer {
    fn new() -> Self {
        Self { buf: 0, bits: 0 }
    }

    /// Pull the next 15‑bit pattern into the buffer.
    #[inline(always)]
    fn refill(&mut self) {
        // Shift the new pattern into the high side of the buffer.
        // `PATTERN` fits in 15 bits, so we left‑shift it by the current
        // number of bits and OR it in.
        self.buf <<= PAT_LEN;
        self.buf |= PATTERN as u32;
        self.bits += PAT_LEN;
    }

    /// Return the next full byte (8 bits) from the stream.
    fn next_byte(&mut self) -> u8 {
        // Ensure we have at least 8 bits ready.
        while self.bits < 8 {
            self.refill();
        }

        // Extract the most‑significant 8 bits.
        let shift = self.bits - 8;
        let byte = ((self.buf >> shift) & 0xFF) as u8;

        // Discard those bits.
        self.bits -= 8;
        self.buf &= (1 << self.bits) - 1; // keep only the remaining bits

        byte
    }
}


#[avr_device::entry]
fn main() -> ! {
    let io = avr_device::attiny3217::Peripherals::take().unwrap();

    let porta = &io.PORTA;
    let spi = &io.SPI0;

    setup_spi0(spi, porta);

    let mut on = true;

    loop {
        send_data(spi, porta);
        on = !on;
        delay_cycles(2_000_000); // ~2 s (adjust for your clock)
        // panic!("Unexpected SPI fault!"); // This is just some fun to text how a panic would work :)
    }
}






