#![cfg(target_os = "ios")]

use mirui::prelude::*;

#[path = "ui.rs"]
mod template_app;

#[unsafe(no_mangle)]
pub extern "C" fn mirui_start() -> ! {
{% if backend == "sw" %}    use mirui::surface::wgpu_upload::{SoftwareUploadConfig, software_mobile_host};

    software_mobile_host("{{project-name}}", SoftwareUploadConfig::default(), |surface| {
        let mut app = App::builder(surface)
            .with_fonts(template_app::fonts())
            .build();
        app.with_theme(template_app::theme(true));
        app.with_default_systems();
        let root = app.spawn_root().id();
        app.compose(root, template_app::build_ui());
        app
    })
    .run_ios()
{% else %}    use mirui::render::wgpu::WgpuRendererFactory;
    use mirui::surface::wgpu_surface::wgpu_mobile_host;

    wgpu_mobile_host("{{project-name}}", |surface| {
        let mut app = App::builder(surface)
            .with_factory(WgpuRendererFactory::new())
            .with_fonts(template_app::fonts())
            .build();
        app.with_theme(template_app::theme(true));
        app.with_default_systems();
        let root = app.spawn_root().id();
        app.compose(root, template_app::build_ui());
        app
    })
    .run_ios()
{% endif %}}
