#![no_std]
#![no_main]

// TODO use rp235x_hal instead of Embassy
use embassy_executor::Spawner; 

use embassy_rp::{gpio,pwm::{self, SetDutyCycle}, usb,peripherals};



embassy_rp::bind_interrupts!(struct Irqs {
    USBCTRL_IRQ => usb::InterruptHandler<peripherals::USB>;
});

#[embassy_executor::task]
async fn logger_task(usb: embassy_rp::Peri<'static, embassy_rp::peripherals::USB>) {
    let driver = embassy_rp::usb::Driver::new(usb, Irqs);

    embassy_usb_logger::run!(1024, log::LevelFilter::Info, driver);
}


// TODO Do another asnyc function which does something different
#[embassy_executor::task]
async fn print_periodically() {

    loop {
        let time = embassy_time::Instant::now().as_millis();
        log::info!("[t = {time}] I am here!");
        embassy_time::Timer::after_millis(1000).await;
    }
} 

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let peripherals = embassy_rp::init(Default::default());

    spawner.must_spawn(logger_task(peripherals.USB));

    //For external LED connected on GPIO 16
    let mut pwm = pwm::Pwm::new_output_a(peripherals.PWM_SLICE0, peripherals.PIN_16, Default::default());

    assert!(pwm.set_duty_cycle(pwm.max_duty_cycle()  / 2).is_ok());

    let mut led = gpio::Output::new(peripherals.PIN_25, gpio::Level::High); 

    spawner.must_spawn(print_periodically());

    #[allow(while_true)]
    while true {
        embassy_time::Timer::after_millis(500).await;
        // led.set_high();
        led.toggle();
    }

}

// TODO test no_panic
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {

	match info.location() {
			Some(loc) => 
				log::error!("Panic '{}' at file {} line {}", info.message(), loc.file(), loc.line()),
			_ => log::error!("Panic '{}' (location unknown)", info.message())
	}
    loop {};
}
