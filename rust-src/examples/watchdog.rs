/*
* Rust FreeRTOS example:  
* A watchdog which can trigger a system reset 
* The watchdog is periodically fed from a dedicated task
* By connecting pin GP2 to GND, we can make a higher-priority task
* starve the watchdog task, leading to a watchdog reset 
* Otherwise, the watchdog task will eventually suspend itself,
* so the watchdog feeding stops after some time.
*/


#![crate_type = "staticlib"]
#![no_std]



// For simplicity, remove warnings for static muts in the entire file
#![allow(static_mut_refs)]

// FreeRTOS stuff
use freertos_rust as FR;
use freertos_rust::FreeRtosUtils;

// Allocation stuff
extern crate alloc; 
use alloc::string::String;

#[global_allocator]
static GLOBAL  : FR::FreeRtosAllocator = FR::FreeRtosAllocator;



// HAL stuff
use rp235x_hal::fugit::{MicrosDurationU32, ExtU32};
use rp235x_hal as hal; 

use embedded_hal::digital::{StatefulOutputPin, InputPin};
use embedded_hal::delay::{DelayNs};


use hal::gpio::{DynPinId, FunctionSioOutput, Pin, PullDown, PullUp, FunctionSioInput};


const XTAL_FREQ_HZ: u32 = 12_000_000u32;


// Use print! and println! macros from pico_sdk_utils, as well as the panic handler
#[macro_use]
pub mod pico_sdk_utils;



static mut LED_PIN: Option<Pin<DynPinId, FunctionSioOutput, PullDown>> = None; 
static mut BLOCK_PIN: Option<Pin<DynPinId, FunctionSioInput, PullUp>> = None; 
static mut WATCHDOG : Option<hal::watchdog::Watchdog> = None;

const STOP_FEEDING_WATCHDOG_AFTER_MS : u32 = 20_000; 


#[no_mangle]
extern "C" fn rust_lib_main()  {


    let mut pac = hal::pac::Peripherals::take().unwrap();

 
    // Read reason register of watchdog
    let watchdog_reason_reg = pac.WATCHDOG.reason().read().bits();
    let reset_reason = match watchdog_reason_reg {
        0b01 =>  "TIMER",
        0b10 =>  "FORCE",
        0b00 =>  "HARDWARE",
        _ =>     "UNKNOWN" // should never occur
    };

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


    // Setup a pin that we can ground to force the watchdog to restart (when the pin toggles low)
    let led_pin = pins.gpio25.into_push_pull_output();
    let block_pin = pins.gpio2.into_pull_up_input();

    unsafe {
        LED_PIN = Some(led_pin.into_dyn_pin());
        BLOCK_PIN = Some(block_pin.into_dyn_pin());
        WATCHDOG = Some(watchdog);

    }


    // Start two FreeRTOS tasks
    // Print whether program was restarted by watchdog before
    println!("Reason for reset according to Watchdog REASON register: {}", reset_reason);
    println!("Creating tasks...");

    // Give the watchdog task the lowest priority so it is only called when task2 is not ready 
    let _task1 = FR::Task::new().name("watchdog")
        .priority(FR::TaskPriority(0))      
        .start(task_watchdog).unwrap();

    let _task2 = FR::Task::new().name("higher")
        .priority(FR::TaskPriority(2))
        .start(task_higher).unwrap();

    FreeRtosUtils::start_scheduler();
}


#[no_mangle]
extern "C" fn vApplicationTickHook() {

    let tick_count = FR::FreeRtosUtils::get_tick_count();
    let current_task = FR::Task::current();
    let current_task_name = match current_task {
        Ok(task) => task.get_name().unwrap(),
        Err(_) => String::from(" - ")
    };
    println!("|Tick {tick_count}| (most recent active task was [Task {current_task_name}])");
}

 

 
fn task_watchdog(_task : FR::Task)
{
    /* 
    * Watchdog functions: 
    * https://docs.rs/rp235x-hal/latest/rp235x_hal/watchdog/struct.Watchdog.html 
    */

    let period = FR::Duration::ms(500);
    #[allow(unused)]
    let mut delay = FR::TaskDelay::new();


    let watchdog = unsafe {WATCHDOG.as_mut().unwrap()};

    // Read scratch register and increment it
    let wd_scratch_content = watchdog.read_scratch(hal::watchdog::ScratchRegister::Scratch0); 

    println!("[WD] Scratch0 contains value {}, writing value {} ", 
        wd_scratch_content, wd_scratch_content + 1);

    watchdog.write_scratch(hal::watchdog::ScratchRegister::Scratch0, wd_scratch_content + 1); 


    // Set up watchdog to reset after several times the period 
    let watchdog_period : MicrosDurationU32 = (period.to_ms() * 7).millis(); 
    watchdog.start(watchdog_period);

    println!("[WD] Configured Watchdog with period {}", watchdog_period);

    loop {
        watchdog.feed();
        
        // Blink LED 
        unsafe {LED_PIN.as_mut().unwrap().toggle();}
        hal::arch::delay(10_000_000); /* Active wait a little bit until switching off again */
        unsafe {LED_PIN.as_mut().unwrap().toggle();}

        println!("[WD] Fed watchdog"); 


        /*
         * With using delay_until(), if the watchdog task is blocked for several ticks
         * it will execute several times subsequently when it is unblocked again
         * With delay(), in the same scenario the watchdog task should only execute once 
         */
        //delay.delay_until(period);
        FR::CurrentTask::delay(period);

        let current_ms =  FR::Duration::ticks(FR::FreeRtosUtils::get_tick_count()).to_ms();

        if current_ms > STOP_FEEDING_WATCHDOG_AFTER_MS {
            println!("[WD] Task suspending itself to stop feeding the watchdog"); 
            FR::CurrentTask::suspend(); 
        }
    }
}




fn task_higher(task : FR::Task) {

    // Check pin each tick, and if grounded then block other tasks -> Watchdog will eventually miss 

    let name = task.get_name().unwrap();

    let block_pin = unsafe {BLOCK_PIN.as_mut().unwrap()};

    loop {

        // Check block_pin once per tick
        FR::CurrentTask::delay(FR::Duration::ticks(1));

        if block_pin.is_low().expect("Unable to read block pin") {
            println!("[Task {name}] Blocking the lower-priority watchdog task...");

            // Actively wait until block pin is high again to prevent lower-priority tasks from executing
            while block_pin.is_low().unwrap() {
            }

            println!("[Task {name}] Stopping the blocking...");

        }
    }
}