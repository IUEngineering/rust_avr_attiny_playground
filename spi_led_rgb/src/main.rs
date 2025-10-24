#![no_std]
#![no_main]
#![feature(abi_avr_interrupt)] // Experimental, from avr_device.

use avr_device::asm::delay_cycles;
use avr_device::asm::nop;
use avr_device::attiny3217 as io;
use tlc5947::send_data;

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
        delay_cycles(2_000_000); // 2s
        // panic!("Unexpected SPI fault!"); // This is just some fun to text how a panic would work :)
    }
}






