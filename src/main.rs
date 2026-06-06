#![no_std]
#![no_main]


use core::arch::asm;

use rp235x_hal::fugit::ExtU32;
use rp235x_hal as hal; 

use hal::block::ImageDef;

use embedded_hal::digital::{OutputPin, StatefulOutputPin};
use embedded_hal::delay::{DelayNs};

/*
// For Serial writing
use core::fmt::Write;
use heapless::String;

// USB Device support
use usb_device::{class_prelude::*, prelude::*};
// USB Communications Class Device support
use usbd_serial::SerialPort;
*/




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



// FreeRTOS stuff
use freertos_rust as FR;
#[global_allocator]
static GLOBAL  : FR::FreeRtosAllocator = FR::FreeRtosAllocator;


//static mut led_pin : Option<hal::gpio::Pin<Gpio25, FunctionSio<SioOutput>, PullDown>> = None;
//static mut led_pin : Option<dyn StatefulOutputPin<hal::gpio::Error>> = None;
//static mut led_pin : Option<dyn OutputPin<Error=core::convert::Infallible>> = None;

struct PinManager {
}

impl PinManager {
    fn new(pins : hal::gpio::Pins) -> PinManager {
        let mut p : PinManager = PinManager{};
        p
    }

    fn toggleLED(&self) {

    }

}


#[hal::entry]
fn main() -> ! {

    let mut pac = hal::pac::Peripherals::take().unwrap();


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

    watchdog.start(0_200.millis());

    let mut timer = hal::Timer::new_timer0(pac.TIMER0, &mut pac.RESETS, &clocks);
/* 
    // Set up the USB driver
    let usb_bus = UsbBusAllocator::new(hal::usb::UsbBus::new(
        pac.USB,
        pac.USB_DPRAM,
        clocks.usb_clock,
        true,
        &mut pac.RESETS,
    ));

    // Set up the USB Communications Class Device driver
    let mut serial = SerialPort::new(&usb_bus);

    // Create a USB device with a fake VID and PID
    let mut usb_dev = UsbDeviceBuilder::new(&usb_bus, UsbVidPid(0x16c0, 0x27dd))
        .strings(&[StringDescriptors::default()
            .manufacturer("Fake company")
            .product("Serial port")
            .serial_number("TEST")])
        .unwrap()
        .device_class(2) // from: https://www.usb.org/defined-class-codes
        .build();


    //TODO setup_clocks as function
//    let clocks_mgr = setup_clocks(&peripherals);

//    let mut serial = setup_usb_serial(&peripherals);
    serial.write(b"Hello, world!\r\n").unwrap();
*/

   // The single-cycle I/O block controls our GPIO pins
    let sio = hal::Sio::new(pac.SIO);

    // Set the pins up according to their function on this particular board
    let pins = hal::gpio::Pins::new(
        pac.IO_BANK0,
        pac.PADS_BANK0,
        sio.gpio_bank0,
        &mut pac.RESETS,
    );

    //For external LED connected on GPIO 16
//    let mut pwm = pwm::Pwm::new_output_a(peripherals.PWM_SLICE0, peripherals.PIN_16, Default::default());

//    assert!(pwm.set_duty_cycle(pwm.max_duty_cycle()  / 2).is_ok());

//    let mut led_pin = digital:::Output::new(peripherals.PIN_25, gpio::Level::High); 
    let mut pin = pins.gpio25.into_push_pull_output();
    pin.toggle();
    pin.set_high();
/*     unsafe {
        led_pin = Some(pins.gpio25.into_push_pull_output());
        led_pin.unwrap().set_high();
    }
*/

    FR::FreeRtosUtils::scheduler_state();
    FR::FreeRtosUtils::get_number_of_tasks();

    loop {
        let time = timer.get_counter(); // TODO convert to millis
/*
        let mut text : String<32> = String::new();
        writeln!(&mut text, "t = {time} I am here!").unwrap();
        serial.write(text.as_bytes()).unwrap();
*/
        timer.delay_ms(1000);
        pin.toggle();
    }

}


#[unsafe(no_mangle)]
fn vApplicationTickHook() {
    let tick_count = FR::FreeRtosUtils::get_tick_count();
    let tick_duration_ms = FR::FreeRtosUtils::get_tick_count_duration().to_ms();
//    println!("--- Tick {} ({} ms) --- ", tick_count, tick_count * tick_duration_ms); 
/* 
    let systemstate = FR::FreeRtosUtils::get_all_tasks(
        //Some( FR::FreeRtosUtils::get_number_of_tasks())); // leads to segfault
        Some(3));
    println!("{systemstate}\n--------\n");
*/

    // Toggle LED at Tick


}
#[unsafe(no_mangle)]
fn vApplicationIdleHook() {
}


#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {

/* 
	match info.location() {
			Some(loc) => 
				log::error!("Panic '{}' at file {} line {}", info.message(), loc.file(), loc.line()),
			_ => log::error!("Panic '{}' (location unknown)", info.message())
	}
*/
    unsafe{ asm!("ebreak"); }
    loop {};
}



fn task_blink(task : FR::Task) {

/* 
    // Set up watchdog to reset after 10s
    watchdog.start(1000_u32.millis()); // TODO max duration??

    loop {
        led_pin.toggle();
        timer.delay_ms(500);

        // 
//        watchdog.feed();


    }
*/
    loop {}

}