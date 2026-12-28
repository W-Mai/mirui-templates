#![no_std]
#![no_main]

extern crate alloc;

use esp_alloc as _;
use esp_hal::clock::CpuClock;

use mirui::prelude::*;
use mirui::render::texture::ColorFormat;
use mirui::surface::framebuf::FramebufSurface;

{% if dynamic-modules %}use mirvm::MirvmAppExt;

const PANEL_MIRX: &[u8] = include_bytes!("../modules/panel.mirx");
{% else %}#[path = "ui.rs"]
mod template_app;
{% endif %}
esp_bootloader_esp_idf::esp_app_desc!();

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    esp_println::println!("[PANIC] {}", info);
    loop {
        core::hint::spin_loop();
    }
}

const W: u16 = 160;
const H: u16 = 80;
const FB_BYTES: usize = (W as usize) * (H as usize) * 2;

#[repr(C, align(32))]
struct AlignedFramebuffer([u8; FB_BYTES]);

static mut FRAMEBUFFER: AlignedFramebuffer = AlignedFramebuffer([0u8; FB_BYTES]);

fn clock_ns() -> u64 {
    esp_hal::time::Instant::now()
        .duration_since_epoch()
        .as_micros()
        .saturating_mul(1000)
}

#[esp_hal::main]
fn main() -> ! {
    esp_alloc::heap_allocator!(size: 72 * 1024);
    let _peripherals = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));

    // SAFETY: `main` runs once on this single-core MCU and exclusively owns `FRAMEBUFFER`.
    let fb: &'static mut [u8] = unsafe { (*core::ptr::addr_of_mut!(FRAMEBUFFER)).0.as_mut_slice() };
    let backend = FramebufSurface::from_buffer(
        fb,
        W,
        H,
        ColorFormat::RGB565Swapped,
        |_bytes: &[u8], _area: PhysicalRect| {
            // TODO: write `_bytes` to the LCD window described by `_area`.
        },
    )
    .build()
    .expect("valid framebuffer");

{% if dynamic-modules %}    let mut app = App::builder(backend)
        .config(AppConfig::mcu_standard())
        .sw_quality(SwQuality::CRISP)
        .text_engine(TextEngine::SIMPLE)
        .clock(clock_ns)
        .build();

    let module = mirvm::Module::from_mirx(PANEL_MIRX).expect("valid panel MIRX");
    let panel = app.load_module(&module).expect("load panel");
    app.install_module(&panel).expect("install panel");
    let root = app.spawn_root().id();
    app.compose(root, panel.mount("panel"));
{% else %}    let mut app = App::builder(backend)
        .config(AppConfig::mcu_standard())
        .sw_quality(SwQuality::CRISP)
        .text_engine(TextEngine::SIMPLE)
        .clock(clock_ns)
        .theme(template_app::theme(true))
        .build();

    let root = app.spawn_root().id();
    app.compose(root, template_app::build_ui());
{% endif %}    app.run();
    unreachable!();
}
