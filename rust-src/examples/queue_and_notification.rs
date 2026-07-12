/*
* Rust FreeRTOS example:  
* Two threads with a FreeRTOS queue in between them 
*/


#![crate_type = "staticlib"]
#![no_std]




// FreeRTOS stuff
use freertos_rust as FR;
use freertos_rust::FreeRtosUtils;

// Allocation stuff
extern crate alloc; 

#[global_allocator]
static GLOBAL  : FR::FreeRtosAllocator = FR::FreeRtosAllocator;



// HAL stuff
use rp235x_hal as hal; 

use embedded_hal::delay::{DelayNs};




const XTAL_FREQ_HZ: u32 = 12_000_000u32;


// Use print! and println! macros from pico_sdk_utils, as well as the panic handler
#[macro_use]
pub mod pico_sdk_utils;




static mut QUEUE : Option<FR::Queue<u64>> = None;

static mut TASK_TO_NOTIFY : Option<FR::Task> = None;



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
    let _task1 = FR::Task::new().name("Sender")
        .priority(FR::TaskPriority(2))
        .start(task_send).unwrap();

    let _task2 = FR::Task::new().name("Receiver")
        .priority(FR::TaskPriority(3))
        .start(task_recv).unwrap();

    // NOTE: interesting effect of priority of task 3.
    // If higher than Sender (Task 1): Task 3 prints first that it got notified before Task 1 prints that it sent the notification 
    // If lower than Sender (Task 1): Task 1 prints that it sent the notification, then Task 3 prints that it received it 
    // If same as Sender (Task 1): Task 1 and 3 alternate, leading to their print output being mashed together 
    let task3 = FR::Task::new().name("Notified")
        .priority(FR::TaskPriority(1))
        .start(task_notify_recv).unwrap();

    unsafe {
        TASK_TO_NOTIFY = Some(task3);
    }


    // Create a Queue between the tasks
    let queue1 = FR::Queue::<u64>::new(5).unwrap();
    unsafe {
        QUEUE = Some(queue1);
    }



    FreeRtosUtils::start_scheduler();
}


#[no_mangle]
extern "C" fn vApplicationTickHook() {

    let tick_count = FR::FreeRtosUtils::get_tick_count();
    let current_ms = FR::Duration::ticks(tick_count).to_ms();

    println!("|Tick {tick_count} @ {current_ms} ms|");

    // get_all_tasks() leads to an error for risc-v for some reason (allocating fails)
    #[cfg(target_arch = "arm")]
    if tick_count == 1 {
        let tasks = FreeRtosUtils::get_all_tasks(None);

        println!("=======\r\nTasks:");
        for task in &tasks.tasks {
            println!("\tNo. {} [Task {}] P {}: '{:?}'", task.task_number, task.name, 
                task.current_priority.0, task.task_state); 
        }
    }
}


fn task_notify_recv(task : FR::Task) {

    const USE_TAKE_NOTIFICATION_FUNCTION : bool = false;

    let name = task.get_name().unwrap();

     
    loop {
        println!("[Task {name}]: Waiting for notification..."); 

        if USE_TAKE_NOTIFICATION_FUNCTION {
            // One way via take_notification():
            // The problem with this function is that we cannot find out if we actually got notified or just timed out 
            let notify_value = FR::CurrentTask::take_notification(true, FR::Duration::ms(1500));
            println!("[Task {name}]: Got notified with value {notify_value}"); 
        }
        else {
            // Better way:
            match task.wait_for_notification(u32::MAX, 0, FR::Duration::ticks(10)) {
                Ok(notify_value) => println!("[Task {name}]: Got notified with value {notify_value}"),
                Err(err) => println!("[Task {name}]: Failed to wait for notification (Err {err:?})")
            };
        }

    }
}



fn task_recv(task : FR::Task) {

    #[allow(static_mut_refs)]
    let queue = unsafe { QUEUE.as_ref().unwrap() };

    let name = task.get_name().unwrap();

    loop {
        print!("[Task {name}]: Waiting on queue...\r\n"); 
        match queue.receive(FR::Duration::infinite()) {
            Ok(val) => {
                print!("[Task {name}]: Queue receive value {val}!\r\n");
            }
            Err(_) => { 
                print!("[Task {name}]: Queue receive failed!\r\n");
            }
        };
        FR::CurrentTask::delay(FR::Duration::ms(2000));
    }
}



fn task_send(task : FR::Task) {

    let period = FR::Duration::ms(1000);
    let mut delay = FR::TaskDelay::new();

    #[allow(static_mut_refs)]
    let queue = unsafe { QUEUE.as_ref().unwrap() };

    #[allow(static_mut_refs)]
    let task_to_notify = unsafe {TASK_TO_NOTIFY.as_ref().unwrap() };


    let name = task.get_name().unwrap();

    let mut i : u8 = 0;

    loop {
        delay.delay_until(period);

        println!("[Task {name}]: Sending value {i} over queue...");

        match queue.send(i as u64, FR::Duration::ticks(1) ) {
            Ok(_) => println!("[Task {name}]: Sent!..."),
            Err(err) => println!("Failed to send to queue: {:?}", err)
        };


        if i < 20 {
            println!("[Task {name}]: Notifying [Task {}]...", task_to_notify.get_name().unwrap());

            task_to_notify.notify(FR::TaskNotification::SetValue(i as u32));

            println!("[Task {name}]: Sent notification with value {i}!...");
        }




        i = i.wrapping_add(1);
    }
}



