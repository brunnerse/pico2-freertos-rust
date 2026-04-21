#![no_std]
#![no_main]


// Still need to provide a default panic handler
use panic_halt as _;
use no_panic::no_panic;




use rp235x_hal::block::ImageDef;



 
// Tell the Boot ROM about our application
#[unsafe(link_section = ".start_block")]
#[used]
pub static IMAGE_DEF: ImageDef = rp235x_hal::block::ImageDef::secure_exe();
/// External high-speed crystal on the Raspberry Pi Pico 2 board is 12 MHz.
/// Adjust if your board has a different frequency


#[unsafe(link_section = ".bi_entries")]
#[used]
pub static PICOTOOL_ENTRIES: [rp235x_hal::binary_info::EntryAddr; 5] = [
    rp235x_hal::binary_info::rp_cargo_bin_name!(),
    rp235x_hal::binary_info::rp_cargo_version!(),
    rp235x_hal::binary_info::rp_program_description!(c"Rust for Pico2 Sandbox with RP-HAL"),
    rp235x_hal::binary_info::rp_cargo_homepage_url!(),
    rp235x_hal::binary_info::rp_program_build_attribute!(),
];

#[rp235x_hal::entry]
fn entry() -> ! {
    main();
}


#[no_panic]
fn main() -> ! {

    let mut peripherals = rp235x_hal::pac::Peripherals::take().unwrap();

   // The single-cycle I/O block controls our GPIO pins
    let sio = rp235x_hal::Sio::new(peripherals.SIO);

    // Set the pins up according to their function on this particular board
    let pins = rp235x_hal::gpio::Pins::new(
        peripherals.IO_BANK0,
        peripherals.PADS_BANK0,
        sio.gpio_bank0,
        &mut peripherals.RESETS,
    );

    panic!("shit");

    //For external LED connected on GPIO 16
//    let mut pwm = pwm::Pwm::new_output_a(peripherals.PWM_SLICE0, peripherals.PIN_16, Default::default());

//    assert!(pwm.set_duty_cycle(pwm.max_duty_cycle()  / 2).is_ok());

//    let mut led_pin = digital:::Output::new(peripherals.PIN_25, gpio::Level::High); 
    let mut _led_pin = pins.gpio13.into_push_pull_output();


    loop {
    }

}



