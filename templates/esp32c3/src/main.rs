#![no_std]
#![no_main]

extern crate alloc;

use esp_alloc as _;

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

#[esp_hal::main]
fn main() -> ! {
    esp_alloc::heap_allocator!(size: 72 * 1024);
    let _peripherals = esp_hal::init(esp_hal::Config::default());

    let backend = FramebufSurface::with_format(
        W,
        H,
        ColorFormat::RGB565Swapped,
        |_bytes: &[u8], _area: PhysicalRect| {
            // TODO: write `_bytes` to the LCD window described by `_area`.
        },
    );

    let mut app = App::builder(backend)
        .with_config(AppConfig::mcu_standard())
        .build();
    app.with_default_systems();

{% if dynamic-modules %}    app.add_resource(mirui::ecs::MonoClock::new(|| {
        esp_hal::time::Instant::now()
            .duration_since_epoch()
            .as_micros()
            .saturating_mul(1000)
    }));

    let module = mirvm::Module::from_mirx(PANEL_MIRX).expect("valid panel MIRX");
    let panel = app.load_module(&module).expect("load panel");
    app.install_module(&panel).expect("install panel");
    let root = app.spawn_root().id();
    app.compose(root, panel.mount("panel"));
{% else %}    app.with_theme(template_app::theme(true));
    let root = app.spawn_root().id();
    app.compose(root, template_app::build_ui());
{% endif %}    app.run();
    unreachable!();
}
