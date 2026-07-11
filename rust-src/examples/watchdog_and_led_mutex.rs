#![crate_type = "staticlib"]
#![no_std]


// TODO For simplicity; remove later 
#![allow(static_mut_refs)]
#![allow(unused)] //TODO Remove later

// FreeRTOS stuff
use freertos_rust as FR;
use freertos_rust::FreeRtosUtils;

// Allocation stuff
extern crate alloc; 
use alloc::boxed::Box;
use alloc::string::String;

#[global_allocator]
static GLOBAL  : FR::FreeRtosAllocator = FR::FreeRtosAllocator;



// HAL stuff
use rp235x_hal::fugit::{MicrosDurationU32, ExtU32};
use rp235x_hal::timer::{Alarm};
use rp235x_hal as hal; 

use embedded_hal::digital::{OutputPin, StatefulOutputPin};
use embedded_hal::delay::{DelayNs};


use hal::gpio::{DynPinId, FunctionSioOutput, Pin, PullDown};


const XTAL_FREQ_HZ: u32 = 12_000_000u32;


// Use print! and println! macros from pico_sdk_utils, as well as the panic handler
#[macro_use]
pub mod pico_sdk_utils;





fn has_watchdog_triggered_reset(watchdog : &hal::pac::WATCHDOG) -> u32 {
    // TODO so far it is always 1 ??  Cannot find out the reason
    let reason = watchdog.reason().read().bits();

    return reason; 
}


static mut LED_PIN: Option<Pin<DynPinId, FunctionSioOutput, PullDown>> = None; 
static mut ALARM : Option<hal::timer::Alarm0<hal::timer::CopyableTimer0>> = None;
static mut WATCHDOG : Option<hal::watchdog::Watchdog> = None;

const STOP_FEEDING_WATCHDOG_AFTER_MS : u32 = 20_000; 


#[no_mangle]
extern "C" fn rust_lib_main()  {


    let mut pac = hal::pac::Peripherals::take().unwrap();


 
    // Set up the watchdog driver - needed by the clock setup code
    let mut has_wd_triggered = has_watchdog_triggered_reset(&pac.WATCHDOG);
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
        WATCHDOG = Some(watchdog);
    }

    let block_pin = pins.gpio2.into_pull_up_input();



    // TODO setup a pin that we can ground to force the watchdog to restart (when the pin toggles low)
    // TODO two pins: One for immediate restart, one to stop the watchdog feeding 

    // Start two FreeRTOS tasks
    // Print whether program was restarted by watchdog before
    println!("Has Watchdog triggered reset: reason is {}", has_wd_triggered );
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
    println!("|Tick {tick_count}| (Current Task: {current_task_name}");
    //TODO print name of previous and current active task
}

 

mod WatchdogTask {

    use freertos_rust as FR;

    const STOP_FEEDING_WATCHDOG_AFTER_MS : u32 = 20_000; 

    static mut watchdog : Option<rp235x_hal::watchdog::Watchdog> = None;


    fn task_watchdog(task : FR::Task)
    {

    }
    
}
 
fn task_watchdog(task : FR::Task)
{
    /* 
    * Watchdog functions: 
    * https://docs.rs/rp235x-hal/latest/rp235x_hal/watchdog/struct.Watchdog.html 
    */

    let period = FR::Duration::ms(500);
    let mut delay = FR::TaskDelay::new();
    let name = task.get_name().unwrap();


    // TODO first check if system was reset due to watchdog and do a print accordingly

    // Set up watchdog to reset after 1s
    let watchdog = unsafe {WATCHDOG.as_mut().unwrap()};
    let watchdog_period : MicrosDurationU32 = 1000_u32.millis();

    watchdog.start(1000_u32.millis()); // TODO max duration of watchdog??

    println!("[WD] Configured Watchdog with period {}ms", watchdog_period);

    loop {
        watchdog.feed();
        println!("[WD] Fed watchdog"); // TODO also print time remaining?

        delay.delay_until(period);

        let current_ms =  FR::Duration::ticks(FR::FreeRtosUtils::get_tick_count()).to_ms();

        if current_ms > STOP_FEEDING_WATCHDOG_AFTER_MS {
            println!("[WD] Task suspending itself to stop feeding the watchdog"); 
            FR::CurrentTask::suspend(); 
        }

        if false { /* TODO if a certain pin is low */
            println!("[WD] Forcing immediate reset..."); 
            // TODO force watchdog reset
        }
    }
}




fn task_higher(task : FR::Task) {

    let period = FR::Duration::ms(1000);
    let mut delay = FR::TaskDelay::new();

    // TODO check button, and if pressed then do not block task -> Watchdog will eventually miss 

    loop {
        delay.delay_until(period);

        // TODO blink LED_PIN when we 
        // TODO to blink LED_PIN from several sources: put in separate module, protect via Mutex

        unsafe {LED_PIN.as_mut().unwrap().toggle();}
    }
}