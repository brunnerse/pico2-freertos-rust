#![no_std]
#![no_main]



use rp235x_hal as hal; 

use hal::block::ImageDef;


use core::fmt::Write;
use heapless::String;

// USB Device support
use usb_device::{class_prelude::*, prelude::*};

// USB Communications Class Device support
use usbd_serial::SerialPort;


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


#[hal::entry]
fn main() -> ! {

    let mut pac = rp235x_hal::pac::Peripherals::take().unwrap();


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

    let timer = hal::Timer::new_timer0(pac.TIMER0, &mut pac.RESETS, &clocks);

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
        .max_packet_size_0(64)
        .unwrap()
        .device_class(2) // from: https://www.usb.org/defined-class-codes
        .build();



    //TODO setup_clocks as function
//    let clocks_mgr = setup_clocks(&peripherals);

//    let mut serial = setup_usb_serial(&peripherals);
    serial.write(b"Hello, world!\r\n").unwrap();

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
    let mut led_pin = pins.gpio13.into_push_pull_output();

//    spawner.must_spawn(print_periodically());

    loop {
//        embassy_time::Timer::after_millis(500).await;
//        led.toggle();
//        let time = embassy_time::Instant::now().as_millis();

        let time = 0;
        let mut text : String<32> = String::new();
        writeln!(&mut text, "t = {time} I am here!");
        serial.write(text.as_bytes());

//        embassy_time::Timer::after_millis(1000).await;
    }

}


/* 
fn setup_clocks(peripherals: &rp235x_hal::pac::Peripherals) -> hal::clocks::ClocksManager {
    // Set up the watchdog driver - needed by the clock setup code
    let mut watchdog = hal::Watchdog::new(peripherals.WATCHDOG);

    const XTAL_FREQ_HZ: u32 = 12_000_000u32;
    // Configure the clocks
    //
    // The default is to generate a 125 MHz system clock
    let clocks = hal::clocks::init_clocks_and_plls(
        XTAL_FREQ_HZ,
        peripherals.XOSC,
        peripherals.CLOCKS,
        peripherals.PLL_SYS,
        peripherals.PLL_USB,
        &mut peripherals.RESETS,
        &mut watchdog,
    )
    .ok()
    .unwrap();

    return clocks;
}

*/

/* 
fn setup_usb_serial(peripherals: &rp235x_hal::pac::Peripherals, clocks : hal::clocks::ClocksManager) -> SerialPort<'static> {
    // Set up the USB driver
    let usb_bus = UsbBusAllocator::new(hal::usb::UsbBus::new(
        peripherals.USB,
        peripherals.USB_DPRAM,
        clocks.usb_clock,
        true,
        &mut peripherals.RESETS,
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
        .max_packet_size_0(64)
        .unwrap()
        .device_class(2) // from: https://www.usb.org/defined-class-codes
        .build();

    return serial;
}

*/

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {

/* 
	match info.location() {
			Some(loc) => 
				log::error!("Panic '{}' at file {} line {}", info.message(), loc.file(), loc.line()),
			_ => log::error!("Panic '{}' (location unknown)", info.message())
	}
*/
    loop {};
}

