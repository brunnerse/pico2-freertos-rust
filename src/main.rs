#![no_std]
#![no_main]


//TODO remove later again
#![allow(unused)] 
#![allow(static_mut_refs)]

use core::arch::asm;

extern crate alloc; 

use alloc::boxed::Box;


// FreeRTOS stuff
use freertos_rust as FR;
use freertos_rust::FreeRtosUtils;

use rp235x_hal::clocks::ClockSource;

#[global_allocator]
static GLOBAL  : FR::FreeRtosAllocator = FR::FreeRtosAllocator;


use rp235x_hal::fugit::{ExtU32, MicrosDurationU32};
use rp235x_hal::timer::{Alarm, CopyableTimer0};
use rp235x_hal as hal; 

use hal::pac::interrupt;

use hal::block::ImageDef;

use embedded_hal::digital::{OutputPin, StatefulOutputPin};
use embedded_hal::delay::{DelayNs};


use hal::gpio::{DynPinId, FunctionSioOutput, Pin, PullNone, PullUp, PullDown};

// For Serial writing
use core::fmt::Write;
use heapless::String;

// USB Device support
use usb_device::{class_prelude::*, prelude::*};
// USB Communications Class Device support
use usbd_serial::SerialPort;


const XTAL_FREQ_HZ: u32 = 12_000_000u32;

 
// Tell the Boot ROM about our application
#[unsafe(link_section = ".start_block")]
#[used]
pub static IMAGE_DEF: ImageDef = hal::block::ImageDef::secure_exe();
/// External high-speed crystal on the Raspberry Pi Pico 2 board is 12 MHz.
/// Adjust if your board has a different frequency


#[unsafe(link_section = ".bi_entries")]
#[used]
pub static PICOTOOL_ENTRIES: [hal::binary_info::EntryAddr; 5] = [
    hal::binary_info::rp_cargo_bin_name!(),
    hal::binary_info::rp_cargo_version!(),
    hal::binary_info::rp_program_description!(c"Rust for Pico2 Sandbox with RP-HAL"),
    hal::binary_info::rp_cargo_homepage_url!(),
    hal::binary_info::rp_program_build_attribute!(),
];



static mut LED_PIN: Option<Pin<DynPinId, FunctionSioOutput, PullDown>> = None; 


// Based on example https://github.com/rp-rs/rp-hal-boards/blob/main/boards/rp-pico/examples/pico_usb_serial_interrupt.rs
/// The USB Device Driver (shared with the interrupt).
static mut USB_DEVICE: Option<UsbDevice<hal::usb::UsbBus>> = None;

/// The USB Bus Driver (shared with the interrupt).
static mut USB_BUS: Option<UsbBusAllocator<hal::usb::UsbBus>> = None;

/// The USB Serial Device Driver (shared with the interrupt).
static mut USB_SERIAL: Option<SerialPort<hal::usb::UsbBus>> = None;

#[allow(static_mut_refs)]
fn serial_poll()
{
    match unsafe {USB_SERIAL.as_mut()} {
        None => {} 
        Some(serial) => {
            //let class_list = [SerialPort<hal::usb::UsbBus>,];
            //USB_DEVICE.as_ref().inspect(|u| u.poll(&mut [&mut serial]));
            unsafe {
                let _ = USB_DEVICE.as_mut().unwrap().poll(&mut [serial]);
            }
            serial.flush();  
            //let mut buf = [0u8; 64];
            //let _ = serial.read(&mut buf);
        }
    }
}

fn serial_write(buf: &[u8]) 
{
    match unsafe {USB_SERIAL.as_mut()} {
        None => {} 
        Some(serial) => { serial.write(buf);  }
    };
}


static mut QUEUE_EXAMPLE : Option<FR::Queue<()>> = None;

static mut ALARM : Option<hal::timer::Alarm0<hal::timer::CopyableTimer0>> = None;


/*
extern "C" {
    pub fn _reset_handler();
}
*/

static mut TIMER: Option<hal::Timer<CopyableTimer0>> = None;

#[unsafe(no_mangle)]
#[allow(non_snake_case)]
fn vPortSetupTimerInterrupt( ) {
    serial_write(b"Setting up timer...\r\n");

/* 
    riscv_timer_set_fullspeed(true);
    uint64_t ullCurrentTime = riscv_timer_get_mtime();
    uxTimerIncrementsForOneTick = ( size_t ) ( ( clock_get_hz( clk_sys ) ) / ( configTICK_RATE_HZ ) ); /* Assumes increment won't go over 32-bits. */

    pullMachineTimerCompareRegister = ( volatile uint64_t * ) &sio_hw->mtimecmp;

    ullNextTime = ullCurrentTime + uxTimerIncrementsForOneTick;
    *pullMachineTimerCompareRegister = ullNextTime;

    /* Prepare the time to use after the next tick interrupt. */
    ullNextTime += uxTimerIncrementsForOneTick;

    extern void freertos_risc_v_mtimer_interrupt_handler(void);
#if 1
    irq_set_exclusive_handler(SIO_IRQ_MTIMECMP, freertos_risc_v_mtimer_interrupt_handler);
    irq_set_enabled(SIO_IRQ_MTIMECMP, true);
    */
}

/* 
extern "C" fn timer_irq0_handler() {
    match unsafe {ALARM.as_mut()} {
        Some(alarm) =>  {
            alarm.clear_interrupt();
            let _ = alarm.schedule(MicrosDurationU32::millis(2000));
        }
        None => {}

    }

    serial_write(b"Inside timer irq0 handler\r\n");
}
*/

// Regular interrupt handler for Alarm0. The `interrupt` macro will perform some transformations to ensure
// that this interrupt entry ends up in the vector table.
#[allow(non_snake_case)]
#[unsafe(no_mangle)]
fn TIMER0_IRQ_0() {
    serial_write(b"Inside timer0 ISR!\r\n");
        /*let ledalarm = LED_AND_ALARM.borrow(cs).take();
        if let Some((mut led, mut alarm)) = ledalarm {
            // Clear the alarm interrupt or this interrupt service routine will keep firing
            alarm.clear_interrupt();
            // Schedule a new alarm after SLOW_BLINK_INTERVAL_US have passed (1 second)
            let _ = alarm.schedule(SLOW_BLINK_INTERVAL_US);
            // Blink the LED so we know we hit this interrupt
            led.toggle().unwrap();
            // Return LED_AND_ALARM into our static variable
            LED_AND_ALARM
                .borrow(cs)
                .replace_with(|_| Some((led, alarm)));
        }
    });
    */
}


//    extern void freertos_risc_v_mtimer_interrupt_handler(void);
//    irq_set_exclusive_handler(SIO_IRQ_MTIMECMP, freertos_risc_v_mtimer_interrupt_handler);

#[hal::entry]
fn main() -> ! {

    extern "C" {fn _reset_handler(); }
    unsafe {_reset_handler();}

    let mut pac = hal::pac::Peripherals::take().unwrap();
//    let mut pac = unsafe { hal::pac::Peripherals::steal() };


   // Set up the watchdog driver - needed by the clock setup code
    let mut watchdog = hal::Watchdog::new(pac.WATCHDOG);

    // Configure the clocks
    let clocks = hal::clocks::init_clocks_and_plls(
        XTAL_FREQ_HZ,
        pac.XOSC,
        pac.CLOCKS,
        pac.PLL_SYS,
        pac.PLL_USB,
        &mut pac.RESETS,
        &mut watchdog,
    )
    .unwrap();


    let mut timer = hal::Timer::new_timer0(pac.TIMER0, &mut pac.RESETS, &clocks);

    let mut copyTimer = timer.clone();

    //let mut alarm0 = copyTimer.alarm_0().unwrap();

    //alarm0.enable_interrupt();
    //alarm0.schedule(10_000_000.micros());
 
    // Set up the USB driver
    let usb_bus = UsbBusAllocator::new(hal::usb::UsbBus::new(
        pac.USB,
        pac.USB_DPRAM,
        clocks.usb_clock,
        true,
        &mut pac.RESETS,
    ));
    unsafe {
        USB_BUS = Some(usb_bus);
    }

    let usb_bus_ref = unsafe { USB_BUS.as_ref().unwrap()};

    // Set up the USB Communications Class Device driver
    let mut serial = SerialPort::new(usb_bus_ref);
    unsafe {
        USB_SERIAL = Some(serial);
    }

    // Create a USB device with a fake VID and PID
    let mut usb_dev = UsbDeviceBuilder::new(usb_bus_ref, UsbVidPid(0x16c0, 0x27dd))
        .strings(&[StringDescriptors::default()
            .manufacturer("Fake company")
            .product("Serial port")
            .serial_number("TEST")])
        .unwrap()
        .device_class(2) // from: https://www.usb.org/defined-class-codes
        .build();

    unsafe {
        USB_DEVICE = Some(usb_dev);
    }


   // The single-cycle I/O block controls our GPIO pins
    let sio = hal::Sio::new(pac.SIO);

    // Set the pins up according to their function on this particular board
    let pins = hal::gpio::Pins::new(
        pac.IO_BANK0,
        pac.PADS_BANK0,
        sio.gpio_bank0,
        &mut pac.RESETS,
    );



    // Test allocator
//    let mut b = Box::new(5);
    //let mut mtimer  = sio.m 

    // 
    let mut temp_led_pin = pins.gpio25.into_push_pull_output();
    unsafe {
        LED_PIN = Some(temp_led_pin.into_dyn_pin());
    }


    // Start two FreeRTOS tasks
    let task1 = FR::Task::new().name("example")
        .priority(FR::TaskPriority(2))
        .start(task_example).unwrap();
/* 
    let task2 = FR::Task::new().name("blink")
        .priority(FR::TaskPriority(3))
        .start(task_blink).unwrap();
*/

    // Create a Queue between the tasks
    let queue1 = FR::Queue::<()>::new(5).unwrap();
    unsafe {
        QUEUE_EXAMPLE = Some(queue1);
    }

/* 
    let sys_clk_freq = clocks.system_clock.get_freq();
    unsafe {
        extern "C" {fn clock_set_reported_hz(clock : i32, hz: u32); }
        clock_set_reported_hz(5, sys_clk_freq.to_Hz());

    }
    */


    /* 
    // Unmask the timer0 IRQ so that it will generate an interrupt
    unsafe {
        cortex_m::peripheral::NVIC::unmask(hal::pac::Interrupt::TIMER0_IRQ_0);
    }

    let mut alarm = timer.alarm_0().unwrap();
    alarm.enable_interrupt();
    alarm.schedule(MicrosDurationU32::secs(5));
    unsafe {
        ALARM = Some(alarm);
    }
    */


    //FreeRtosUtils::start_scheduler();



    let mut last_time_ms = 0;

    loop {
        let time_ms = timer.get_counter().duration_since_epoch().to_millis(); 
        let mut text : String<128> = String::new();

        if time_ms - last_time_ms > 1000 {
            last_time_ms = time_ms;
            write!(&mut text, "t = {time_ms}ms\r\n").unwrap();
            unsafe {let _ = USB_SERIAL.as_mut().unwrap().write(text.as_bytes());}
            text.clear();

            let state = FreeRtosUtils::scheduler_state();
            let tasks = FreeRtosUtils::get_number_of_tasks();
            write!(&mut text, "Scheduler state: {state:?}, number of tasks: {tasks}\r\n").unwrap();
            serial_write(text.as_bytes());

            // Toggle the LED
            vApplicationTickHook(); 

            if time_ms > 4000 && state == FR::FreeRtosSchedulerState::NotStarted {
                serial_write(b"Starting scheduler...\r\n");
                timer.delay_ms(200);
                unsafe{ asm!("ebreak\n");}
                FreeRtosUtils::start_scheduler();
                panic!("Should never get here");
            }
        }

        // Need to constantly poll and read, otherwise device is not recognized as USB serial
        serial_poll();

    }

}


#[unsafe(no_mangle)]
#[allow(non_snake_case)]
fn vApplicationTickHook() {

    // Toggle LED on each tick
    unsafe {
        match LED_PIN.as_mut() {
            Some(p) => {p.toggle();}
            None => {} 
        }
    }

    let tick_count = FR::FreeRtosUtils::get_tick_count();
    let tick_duration_ms = FR::FreeRtosUtils::get_tick_count_duration().to_ms();
//    println!("--- Tick {} ({} ms) --- ", tick_count, tick_count * tick_duration_ms); 
/* 
    let systemstate = FR::FreeRtosUtils::get_all_tasks(
        //Some( FR::FreeRtosUtils::get_number_of_tasks())); // leads to segfault
        Some(3));
    println!("{systemstate}\n--------\n");
*/
    serial_write(b"|");

}

#[unsafe(no_mangle)]
#[allow(non_snake_case)]
fn vApplicationIdleHook() {
    // Simply use idle hook for polling  -> USB is polled regularly
    serial_poll();
    serial_write(b".");
}


#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {

    let mut text : String<128> = String::new();
	match info.location() {
			Some(loc) => { write!(&mut text, "Panic '{}' at file {} line {}", info.message(), loc.file(), loc.line()); },
			_ => { write!(&mut text, "Panic '{}' (location unknown)", info.message()); }
	}
    serial_write(text.as_bytes());

    unsafe{ asm!("ebreak"); }
    loop {};
}


fn task_example(task : FR::Task) {

    let mut delay = FR::TaskDelay::new();
    let period_ms = 2000; 
    let period_ticks = FR::Duration::ms(period_ms);

    let queue = unsafe { QUEUE_EXAMPLE.as_ref().unwrap() };

    loop {
        //delay.delay_until(period_ticks); // This would be correct but doesn't work with posix
        //FR::CurrentTask::delay(period_ticks);

        let mut text : String<128> = String::new();
        write!(&mut text, "[{}] active \r\n", task.get_name().unwrap()).unwrap();
        serial_write(text.as_bytes());

        unsafe {LED_PIN.as_mut().unwrap().toggle();}

        queue.send((), FR::Duration::zero()).inspect_err(|e| serial_write(b"Failed to send to queue\r\n"));
    }
}

fn task_blink(task : FR::Task) {

/* 
    // Set up watchdog to reset after 10s
    watchdog.start(1000_u32.millis()); // TODO max duration??

    loop {
        watchdog.feed();
    }
*/
    let queue = unsafe { QUEUE_EXAMPLE.as_ref().unwrap() };
    loop {
        match queue.receive(FR::Duration::infinite()) {
            Ok(_) => {
                unsafe {LED_PIN.as_mut().unwrap().toggle();}
            }
            Err(e) => { serial_write(b"Queue receive failed!") }
        }
    }

}