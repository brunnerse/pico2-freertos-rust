#![crate_type = "staticlib"]
#![no_std]


// TODO For simplicity; remove later 
#![allow(static_mut_refs)]


// FreeRTOS stuff
use freertos_rust as FR;
use freertos_rust::FreeRtosUtils;

// Allocation stuff
extern crate alloc; 

#[global_allocator]
static GLOBAL  : FR::FreeRtosAllocator = FR::FreeRtosAllocator;



// HAL stuff
use rp235x_hal::fugit::{MicrosDurationU32};
use rp235x_hal as hal; 

use embedded_hal::digital::{OutputPin};
use embedded_hal::delay::{DelayNs};


use hal::gpio::{DynPinId, FunctionSioOutput, Pin, PullDown};


const XTAL_FREQ_HZ: u32 = 12_000_000u32;



// For Serial writing
use core::fmt::Write;
use heapless::String;
 
// Use stdio_putchar function from pico_stdlib
extern "C" { 
/// cbindgen:no-export
fn stdio_putchar_raw(c: i32);
}

macro_rules! print {
    ($($arg:tt)*) => {


        let mut text : String<256> = String::new();
        write!(&mut text, $($arg)*).expect("write! (inside print! macro) failed");
        for &c in text.as_bytes() {
            unsafe { stdio_putchar_raw(c as i32); }
        } 
    };
}



static mut LED_PIN: Option<Pin<DynPinId, FunctionSioOutput, PullDown>> = None; 

static mut QUEUE_EXAMPLE : Option<FR::Queue<()>> = None;




#[no_mangle]
extern "C" fn rust_lib_main()  {

    let mut pac = hal::pac::Peripherals::take().unwrap();

 
   // Set up the watchdog driver - needed by the clock setup code
    let mut watchdog = hal::Watchdog::new(pac.WATCHDOG);

    /* 
        Note: The pico-sdk already configured the clocks, 
        but it is probably easiest to simply do it again here
     */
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

    // Delay to allow for the usb stdio connection to set up
    timer.delay_ms(2000);



   // The single-cycle I/O block controls our GPIO pins
    let sio = hal::Sio::new(pac.SIO);

    // Set the pins up according to their function on this particular board
    let pins = hal::gpio::Pins::new(
        pac.IO_BANK0,
        pac.PADS_BANK0,
        sio.gpio_bank0,
        &mut pac.RESETS,
    );



    let temp_led_pin = pins.gpio25.into_push_pull_output();
    unsafe {
        LED_PIN = Some(temp_led_pin.into_dyn_pin());
    }



    // Start two FreeRTOS tasks
    print!("Creating tasks...\r\n");
    let _task1 = FR::Task::new().name("blink")
        .priority(FR::TaskPriority(2))
        .start(task_blink).unwrap();

    let _task2 = FR::Task::new().name("recv")
        .priority(FR::TaskPriority(2))
        .start(task_recv_example).unwrap();

    // Create a Queue between the tasks
    let queue1 = FR::Queue::<()>::new(5).unwrap();
    unsafe {
        QUEUE_EXAMPLE = Some(queue1);
    }

    FreeRtosUtils::start_scheduler();
}


#[no_mangle]
extern "C" fn vApplicationTickHook() {

    let tick_count = FR::FreeRtosUtils::get_tick_count();
    print!("|Tick {tick_count}|\r\n");
}

#[no_mangle]
extern "C" fn vApplicationIdleHook() {
    // TODO do something
    print!(".");
}



fn task_recv_example(task : FR::Task) {

    let queue = unsafe { QUEUE_EXAMPLE.as_ref().unwrap() };

    let name = task.get_name().unwrap();

    loop {
        print!("[Task {name}]: Waiting on queue...\r\n"); 
        match queue.receive(FR::Duration::infinite()) {
            Ok(_) => {
                print!("[Task {name}]: Queue receive!\r\n");
            }
            Err(_) => { 
                print!("[Task {name}]: Queue receive failed!\r\n");
            }
        };
    }
}



fn task_blink(task : FR::Task) {

    let period = FR::Duration::ms(3000);
    let mut delay = FR::TaskDelay::new();

    let queue = unsafe { QUEUE_EXAMPLE.as_ref().unwrap() };

    let name = task.get_name().unwrap();

    loop {
        delay.delay_until(period);

        unsafe {LED_PIN.as_mut().unwrap().set_high();}

        print!("[Task {name}]: Sending over queue...\r\n");
        if let Err(_) =  queue.send((), FR::Duration::ticks(1) ) {
            print!("Failed to send to queue\r\n");
        }
        print!("[Task {name}]: Sent!...\r\n");


        FR::CurrentTask::delay(FR::Duration::ticks(1));
        unsafe {LED_PIN.as_mut().unwrap().set_low();}
    }

}


#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
        match info.location() {
                Some(loc) => { print!("Panic '{}' at file {} line {}", info.message(), loc.file(), loc.line()); },
                _ => { print!("Panic '{}' (location unknown)", info.message()); }
        }

    loop{}
}


