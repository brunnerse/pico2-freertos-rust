#![crate_type = "staticlib"]

#![no_std]

//TODO remove later again
#![allow(unused)] 
#![allow(static_mut_refs)]

use core::arch::asm;

extern crate alloc; 

use alloc::boxed::Box;


// FreeRTOS stuff
use freertos_rust as FR;
use freertos_rust::FreeRtosUtils;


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

const XTAL_FREQ_HZ: u32 = 12_000_000u32;

 

static mut LED_PIN: Option<Pin<DynPinId, FunctionSioOutput, PullDown>> = None; 



static mut QUEUE_EXAMPLE : Option<FR::Queue<()>> = None;

//static mut ALARM : Option<hal::timer::Alarm0<hal::timer::CopyableTimer0>> = None;

static mut TIMER: Option<hal::Timer<CopyableTimer0>> = None;


extern "C" { fn stdio_putchar_raw(c: i32); }

macro_rules! print {
    ($($arg:tt)*) => {
        let mut text : String<128> = String::new();
        write!(&mut text, $($arg)*).expect("write! inside print! failed");
        for &c in text.as_bytes() {
            unsafe { stdio_putchar_raw(c as i32); }
        } 
    };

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

    print!("Inside timer irq0 handler\r\n");
}
*/

// Regular interrupt handler for Alarm0. The `interrupt` macro will perform some transformations to ensure
// that this interrupt entry ends up in the vector table.
#[allow(non_snake_case)]
#[unsafe(no_mangle)]
fn TIMER0_IRQ_0() {
    print!("Inside timer0 ISR!\r\n");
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


#[no_mangle]
extern "C" fn rust_main()  {

    let mut pac = hal::pac::Peripherals::take().unwrap();


   // Set up the watchdog driver - needed by the clock setup code
    let mut watchdog = hal::Watchdog::new(pac.WATCHDOG);

    // Configure the clocks
    /* 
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
    */


    //let mut alarm0 = copyTimer.alarm_0().unwrap();

    //alarm0.enable_interrupt();
    //alarm0.schedule(10_000_000.micros());
 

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

    //let time_ms = timer.get_counter().duration_since_epoch().to_millis(); 

    // 
    let mut temp_led_pin = pins.gpio25.into_push_pull_output();
    unsafe {
        LED_PIN = Some(temp_led_pin.into_dyn_pin());
    }



    // Start two FreeRTOS tasks
    let task1 = FR::Task::new().name("example")
        .priority(FR::TaskPriority(2))
        .start(task_blink).unwrap();

    let task2 = FR::Task::new().name("blink")
        .priority(FR::TaskPriority(3))
        .start(task_recv_example).unwrap();

    // Create a Queue between the tasks
    let queue1 = FR::Queue::<()>::new(5).unwrap();
    unsafe {
        QUEUE_EXAMPLE = Some(queue1);
    }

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

    let state = FreeRtosUtils::scheduler_state();
    let tasks = FreeRtosUtils::get_number_of_tasks();
    print!("Scheduler state: {state:?}, number of tasks: {tasks}\r\n");

    print!("Starting scheduler...");
    FreeRtosUtils::start_scheduler();
    panic!("start_scheduler() failed");





}


#[unsafe(no_mangle)]
#[allow(non_snake_case)]
extern "C" fn vApplicationTickHook() {
    // Toggle LED on each tick
    unsafe {
        match LED_PIN.as_mut() {
            Some(p) => {p.toggle();}
            None => {} 
        }
    }


    let tick_count = FR::FreeRtosUtils::get_tick_count();
    print!("|Tick {tick_count}|\r\n");

    let state = FreeRtosUtils::scheduler_state();
    let tasks = FreeRtosUtils::get_number_of_tasks();

    print!("Scheduler state: {state:?}, number of tasks: {tasks}\r\n");


}

#[unsafe(no_mangle)]
#[allow(non_snake_case)]
extern "C" fn vApplicationIdleHook() {
//    print!(".");
}


#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {

    /* 
	match info.location() {
			Some(loc) => { print!("Panic '{}' at file {} line {}", info.message(), loc.file(), loc.line()); },
			_ => { print!("Panic '{}' (location unknown)", info.message()); }
	}
    */

    unsafe{ asm!("ebreak"); }
    loop {};
}


fn task_watchdog(task : FR::Task)
{
    // Set up watchdog to reset after 1s
    /* 
    watchdog.start(1000_u32.millis()); // TODO max duration??

    loop {
        watchdog.feed();
        // TODO delay between feeds?
    }
    */
}

fn task_recv_example(task : FR::Task) {

    let mut delay = FR::TaskDelay::new();
    let period_ms = 2000; 
    let period_ticks = FR::Duration::ms(period_ms);

    let queue = unsafe { QUEUE_EXAMPLE.as_ref().unwrap() };

    loop {
        match queue.receive(FR::Duration::infinite()) {
            Ok(_) => {
            }
            Err(e) => {  }
               // print!("Queue receive failed!") }
        }
        //print!("[{}] active \r\n", task.get_name().unwrap()).unwrap();

        unsafe {LED_PIN.as_mut().unwrap().toggle();}

    }
}

fn task_blink(task : FR::Task) {

    let queue = unsafe { QUEUE_EXAMPLE.as_ref().unwrap() };
    loop {

        unsafe {LED_PIN.as_mut().unwrap().toggle();}

//        queue.send((), FR::Duration::zero()).inspect_err(|e| print!(b"Failed to send to queue\r\n"));

        unsafe {
            extern "C" {fn sleep_ms(ms : i32);}

            sleep_ms(1000); 
        }
        // TODO use freertos delay
        //delay.delay_until(period_ticks); // This would be correct but doesn't work with posix
        //FR::CurrentTask::delay(period_ticks);
    }

}