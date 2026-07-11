#![crate_type = "staticlib"]
#![no_std]


// TODO For simplicity; remove later 
#![allow(static_mut_refs)]


// FreeRTOS stuff
use freertos_rust as FR;
use freertos_rust::FreeRtosUtils;

// Allocation stuff
extern crate alloc; 
use alloc::boxed::Box;

#[global_allocator]
static GLOBAL  : FR::FreeRtosAllocator = FR::FreeRtosAllocator;



// HAL stuff
use rp235x_hal::fugit::{MicrosDurationU32};
use rp235x_hal as hal; 

use embedded_hal::delay::{DelayNs};




const XTAL_FREQ_HZ: u32 = 12_000_000u32;


// Use print! and println! macros from pico_sdk_utils, as well as the panic handler
#[macro_use]
pub mod pico_sdk_utils;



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






    // Start two FreeRTOS tasks
    print!("Creating tasks...\r\n");
    let _task1 = FR::Task::new().name("alloc")
        .priority(FR::TaskPriority(1))
        .start(task_alloc).unwrap();


    FreeRtosUtils::start_scheduler();
}


#[no_mangle]
extern "C" fn vApplicationTickHook() {

    let tick_count = FR::FreeRtosUtils::get_tick_count();
    print!("|Tick {tick_count}|\r\n");

    // TODO spawn and kill new tasks somewhere, print here
    let state = FreeRtosUtils::scheduler_state();
    let num_tasks = FreeRtosUtils::get_number_of_tasks();
    print!("Scheduler state: {state:?}, {num_tasks} tasks\r\n\
Starting...\r\n\n");


}


fn task_short_lived(task : Fr::Task) {

    // TODO print task stack and TCB address 

    // TODO Allocate something, then free it before the task deletes itself

    FR::CurrentTask::delay(2);

    // Delete itself

    let current_task = task.raw_handle();

    unsafe {
        freertos_rs_delete_task(current_task);
    }
}

fn task_alloc(task : FR::Task) {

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
        // TODO start new task_short_lived instances

        // We start more than they can delete themselves -> Eventually, allocation will fail

    }
}





