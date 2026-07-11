/*
* Rust FreeRTOS example:  
* TODO 
*/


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


// Use print! and println! macros from pico_sdk_utils, as well as the panic handler
#[macro_use]
pub mod pico_sdk_utils;




static mut QUEUE : Option<FR::Queue<u64>> = None;

static TASK_TO_NOTIFY : Option<FR::Task> = None;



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



    // Start two FreeRTOS tasks
    // Third task that also receives something via notification but has a lower priority 
    // -> Only acknowledges receive once the sending task yields 


    print!("Creating tasks...\r\n");
    let _task1 = FR::Task::new().name("send")
        .priority(FR::TaskPriority(1))
        .start(task_send).unwrap();

    let _task2 = FR::Task::new().name("recv")
        .priority(FR::TaskPriority(2))
        .start(task_recv).unwrap();

    let task3 = FR::Task::new().name("notify_recv")
        .priority(FR::TaskPriority(1))
        .start(task_notify_recv).unwrap();

    unsafe {
        TASK_TO_NOTIFY = Some(task3);
    }




    // Create a Queue between the tasks
    let queue1 = FR::Queue::<()>::new(5).unwrap();
    unsafe {
        QUEUE = Some(queue1);
    }

    // TODO print tasks and their priorities

    FreeRtosUtils::start_scheduler();
}


#[no_mangle]
extern "C" fn vApplicationTickHook() {

    let tick_count = FR::FreeRtosUtils::get_tick_count();
    print!("|Tick {tick_count}|\r\n");
}

#[no_mangle]
extern "C" fn vApplicationIdleHook() {

    let current_name = FR::CurrentTask::get_name().unwrap();
    println!("[Task {current_name}] active");
    // TODO only print for a first time in a tick
}


fn task_notify_recv(task : FR::Task) {

    let name = task.get_name().unwrap();

    // TODO get priority
//    let priority = FR::

    loop {
        println!("[Task {name}]: Waiting for notification..."); 

        let notify_value = FR::CurrentTask::take_notification(true, FR::Duration::infinite);
        // Or different way:
        //task.wait_for_notification()

        println!("[Task {name}]: Got notified with value ${notified_value}"); 
/*
        match queue.receive(FR::Duration::infinite()) {
            Ok(_) => {
                print!("[Task {name}]: Queue receive!\r\n");
            }
            Err(_) => { 
                print!("[Task {name}]: Queue receive failed!\r\n");
            }
        };
*/
    }
}




fn task_recv(task : FR::Task) {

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



fn task_send(task : FR::Task) {

    let period = FR::Duration::ms(3000);
    let mut delay = FR::TaskDelay::new();

    let queue = unsafe { QUEUE_EXAMPLE.as_ref().unwrap() };
    let task_to_notify = unsafe {TASK_TO_NOTIFY.as_ref().unwrap(); }

    let name = task.get_name().unwrap();

    loop {
        delay.delay_until(period);

        print!("[Task {name}]: Sending over queue...\r\n");
        if let Err(_) =  queue.send((), FR::Duration::ticks(1) ) {
            print!("Failed to send to queue\r\n");
        }
        print!("[Task {name}]: Sent!...\r\n");


        println!("[Task {name}]: Notifying task {}...");

        task_to_notify.notify();

        if let Err(_) =  queue.send((), FR::Duration::ticks(1) ) {
            println!("Failed to notify");
        }
        println!("[Task {name}]: Sent!...\r\n");


        FR::CurrentTask::delay(FR::Duration::ticks(1));
    }

}



