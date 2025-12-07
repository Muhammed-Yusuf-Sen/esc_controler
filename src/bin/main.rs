#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use esp_hal::clock::CpuClock;
use esp_hal::timer::timg::TimerGroup;
use esp_println::println;

use esp_hal::gpio::Io;
use esp_hal::mcpwm::{
    operator::PwmPinConfig,
    timer::PwmWorkingMode,
    McPwm, PeripheralClockConfig,
};

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

extern crate alloc;

esp_bootloader_esp_idf::esp_app_desc!();

#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: 98768);

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0);

    let _ = spawner;


    let io = Io::new(peripherals.IO_MUX);

    let pin = peripherals.GPIO21;


    let clock_cfg = PeripheralClockConfig::with_frequency(
        esp_hal::time::Rate::from_mhz(40),
    )
    .unwrap();


    let mut mcpwm = McPwm::new(peripherals.MCPWM0, clock_cfg);


    mcpwm.operator0.set_timer(&mcpwm.timer0);


    let mut pwm_pin = mcpwm
        .operator0
        .with_pin_a(pin, PwmPinConfig::UP_ACTIVE_HIGH);

    let timer_clock_cfg = clock_cfg
        .timer_clock_with_frequency(
            99,
            PwmWorkingMode::Increase,
            esp_hal::time::Rate::from_khz(20),
        )
        .unwrap();

    mcpwm.timer0.start(timer_clock_cfg);

    pwm_pin.set_timestamp(70);

    loop {
        println!("ESC PWM running...");
        Timer::after(Duration::from_secs(1)).await;
    }
}
