#![crate_type = "staticlib"]
#![no_std]


// TODO For simplicity; remove later 
#![allow(static_mut_refs)]
//#![allow(unused)]


use core::arch::asm;

extern crate alloc; 

use alloc::boxed::Box;


// FreeRTOS stuff
use freertos_rust as FR;
use freertos_rust::FreeRtosUtils;


#[global_allocator]
static GLOBAL  : FR::FreeRtosAllocator = FR::FreeRtosAllocator;


use rp235x_hal::fugit::{MicrosDurationU32};
use rp235x_hal::timer::{Alarm};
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




static mut QUEUE_EXAMPLE : Option<FR::Queue<()>> = None;

static mut LED_PIN: Option<Pin<DynPinId, FunctionSioOutput, PullDown>> = None; 
static mut ALARM : Option<hal::timer::Alarm0<hal::timer::CopyableTimer0>> = None;


// This function calls the pico-sdk irq functions to set and enable the interrupt handler
fn set_irq_handler_and_enable(irq_num : u32, handler : extern "C" fn() -> ()) {
    extern "C" {
        fn irq_set_exclusive_handler(num : u32, handler : extern "C" fn() -> ());
        fn irq_set_enabled(irq_num : u32);
    }

    unsafe {
        irq_set_exclusive_handler(irq_num, handler);
        irq_set_enabled(irq_num);
    }
}


#[no_mangle]
extern "C" fn alarm0_irq_handler() {
    print!("<Inside alarm0 ISR!>\r\n");
    if let Some(alarm) = unsafe {ALARM.as_mut()} {
        alarm.clear_interrupt();
        let _ = alarm.schedule(MicrosDurationU32::millis(2000));
    }
}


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



    // Create alarm and configure it as a periodic interrupt
    set_irq_handler_and_enable(0, alarm0_irq_handler);

    let mut alarm0 = timer.alarm_0().expect("Failed to take timer alarm_0");
    alarm0.enable_interrupt();
    alarm0.schedule(MicrosDurationU32::secs(2)).expect("Failed to schedule alarm0");
    unsafe {
        ALARM = Some(alarm0);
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



    let state = FreeRtosUtils::scheduler_state();
    let num_tasks = FreeRtosUtils::get_number_of_tasks();
    print!("Scheduler state: {state:?}, {num_tasks} tasks\r\n\
Starting...\r\n\n");

    FreeRtosUtils::start_scheduler();
}


#[no_mangle]
extern "C" fn vApplicationTickHook() {

    let tick_count = FR::FreeRtosUtils::get_tick_count();
    print!("|Tick {tick_count}|\r\n");
}

#[no_mangle]
extern "C" fn vApplicationIdleHook() {
//    print!(".");
}

/* 
fn task_watchdog(task : FR::Task)
{
    // Set up watchdog to reset after 1s
    // TODO first check if system was reset due to watchdog and do a print accordingly
    /* 
    watchdog.start(1000_u32.millis()); // TODO max duration??

    loop {
        watchdog.feed();
        // TODO delay between feeds?
    }
    */
}
*/

fn task_recv_example(task : FR::Task) {

    // Test allocator
    print!("Testing FreeRTOS allocator...\r\n");
    let mut b = Box::new(5);
    *b += 1;
    print!("Successfully allocated var b = {b}\r\n");
    let b_ptr = Box::into_raw(b);
    print!("Freeing b at addr {:p}...\r\n", b_ptr);
    drop( unsafe{ Box::from_raw(b_ptr) });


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

    unsafe {asm!("ebreak")};
    loop{}
}


