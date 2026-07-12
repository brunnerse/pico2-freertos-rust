/*
* Rust FreeRTOS example:  
* Continuous Allocation and deletion of new tasks and other resources 
*/
#![crate_type = "staticlib"]
#![no_std]





use core::ffi::c_void;
use core::arch::asm;

// FreeRTOS stuff
use freertos_rust as FR;
use freertos_rust::FreeRtosUtils;

// Allocation stuff
extern crate alloc; 
use alloc::boxed::{Box};

#[global_allocator]
static GLOBAL  : FR::FreeRtosAllocator = FR::FreeRtosAllocator;



// HAL stuff
use rp235x_hal as hal; 

use embedded_hal::delay::{DelayNs};

const XTAL_FREQ_HZ: u32 = 12_000_000u32;






// Use print! and println! macros from pico_sdk_utils, as well as the panic handler
#[macro_use]
pub mod pico_sdk_utils;


/*
 * Script configuration
 */

const TASK_CREATION_RATE_TICKS : u32 = 1;
const TASK_DELETE_AFTER_TICKS : u32 = 2;
const TASK_STACK_SIZE : u16 = 1024;
const PREVENT_DELETED_TASK_CLEANUP : bool = false; 
const TASK_DROP_BOX_MANUALLY : bool = false;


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
    print!("Creating tasks...\r\n");
    let _task1 = FR::Task::new().name("PARENT")
        .priority(FR::TaskPriority(2))
        .start(task_alloc).unwrap();

    let _= FR::Task::new().name("PROPER_ALLOC")
        .priority(FR::TaskPriority(4))
        .start(task_proper_alloc).unwrap();



    FreeRtosUtils::start_scheduler();
}


#[no_mangle]
extern "C" fn vApplicationTickHook() {

    let tick_count = FR::FreeRtosUtils::get_tick_count();
    print!("|Tick {tick_count}|\r\n");

    let state = FreeRtosUtils::scheduler_state();
    let num_tasks = FreeRtosUtils::get_number_of_tasks();
    print!("\t Scheduler state: '{state:?}' -- {num_tasks} tasks\r\n");
}

#[no_mangle]
extern "C" fn vApplicationIdleHook() {

    // By never exiting the Idle hook, the Idle task is starved 
    // and the resources of deleted tasks will never be freed
    if PREVENT_DELETED_TASK_CLEANUP { 
        loop {}
    }
}



static mut TASK_INSTANCE_INDEX : u32 = 0;


struct TestAllocStruct {
    arr : [i32; 100]
}

impl Drop for TestAllocStruct {
    fn drop(&mut self) {
        let addr : *const i32 = &self.arr[0];
        println!("\tCalled drop for TestAllocStruct at {addr:?}"); 
    }
}


fn task_short_lived(task : FR::Task) {

    let stack_top_addr : *const c_void; 
    unsafe {
        #[cfg(target_arch = "riscv32")]
        asm!("mv {}, sp", out(reg)stack_top_addr);
         
        #[cfg(target_arch = "arm")]
        asm!("mov {}, sp", out(reg)stack_top_addr);
    }

    let boxed_struct = Box::new(TestAllocStruct {arr : [0; 100]});
    let boxed_struct_ptr : *const TestAllocStruct = boxed_struct.as_ref();


    let task_instance_index : u32;

    /* Prevent interruption by other tasks (and the scheduler tick) while incrementing 
       the global mut index and printing info */
    FR::Task::suspend_all();

    unsafe {
        task_instance_index = TASK_INSTANCE_INDEX;
        TASK_INSTANCE_INDEX += 1;
    }

    println!("[Task short_lived no. {task_instance_index}] Starting ..."); 
    // Print task stack and TCB address 
    let taskhandle_addr = task.raw_handle();
    println!("\tTCB at {taskhandle_addr:?}, Stack at  {:?} --> {:?}",
        unsafe {stack_top_addr.sub(1) }, unsafe {stack_top_addr.sub(TASK_STACK_SIZE as usize)}
    );
    println!("\tAllocated TestAllocStruct via box at {boxed_struct_ptr:?}");
    
    unsafe {
        FR::Task::resume_all();
    }



    FR::CurrentTask::delay(FR::Duration::ticks(TASK_DELETE_AFTER_TICKS));

    println!("[Task short_lived no. {task_instance_index}] Deleting itself..."); 

    // With a task structure like this, Boxes are not dropped automatically 
    // because they never go out of scope when freertos_delete_task() is called 
    if TASK_DROP_BOX_MANUALLY {
        drop(boxed_struct);
    }

    unsafe {
        // Need to re-declare the function as external because freertos_rust::shim is private
        extern "C" { fn freertos_rs_delete_task(task : FR::FreeRtosTaskHandle); }

        freertos_rs_delete_task(0 as *const c_void);  // Calling with argument NULL means delete the calling task 
    }
}



fn task_proper_alloc(task : FR::Task) {

    // By wrapping the entire task (except the delete() statement at the bottom)
    // in braces, we ensure that any allocated boxes will go out of scope and hence be dropped
    {
        let boxed_struct = Box::new(TestAllocStruct {arr : [0; 100]});
        let boxed_struct_ptr : *const TestAllocStruct = boxed_struct.as_ref();

        let name = task.get_name().unwrap(); 

        /* Prevent interruption by other tasks while incrementing the global mut index and printing info */
        FR::Task::suspend_all();
        {
            println!("[Task {name}] Starting ..."); 
            println!("\tBox at {boxed_struct_ptr:?}");
        }
        unsafe {
            FR::Task::resume_all();
        }

        FR::CurrentTask::delay(FR::Duration::ticks(TASK_DELETE_AFTER_TICKS));

        println!("[Task {name}] Deleting itself..."); 

    }
    // Boxes should become out of scope here and hence be dropped 

    unsafe {
        // Need to re-declare the function as external because freertos_rust::shim is private
        extern "C" { fn freertos_rs_delete_task(task : FR::FreeRtosTaskHandle); }

        freertos_rs_delete_task(0 as *const c_void);  // Calling with argument NULL means delete the calling task 
    }
}



fn task_alloc(_task : FR::Task) {

    // Test allocator
    print!("Testing FreeRTOS allocator...\r\n");
    let mut b = Box::new(5);
    *b += 1;
    print!("Successfully allocated var b = {b}\r\n");
    let b_ptr = Box::into_raw(b);
    print!("Freeing b at addr {:p}...\r\n", b_ptr);
    drop( unsafe{ Box::from_raw(b_ptr) });


    loop {

        // Eventually, allocation might fail due to insufficient memory or fragmentation
        match FR::Task::new().name("shortlived")
        .priority(FR::TaskPriority(1))
        .stack_size(TASK_STACK_SIZE)
        .start(task_short_lived)
        {
            Ok(_task) => println!("-- Successfully created another task -- "), 
            Err(e) => { 
                println!("-- Failed to create another task: {:?} --", e);
                // Suspending all tasks and then suspending itself will trigger an assertion in FreeRTOS 
                FR::Task::suspend_all();
                FR::CurrentTask::suspend();
            }
        };


        FR::CurrentTask::delay(FR::Duration::ticks(TASK_CREATION_RATE_TICKS));

    }
}



