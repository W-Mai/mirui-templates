#![cfg(target_os = "ios")]

use mirui::prelude::*;

#[path = "ui.rs"]
mod template_app;

#[unsafe(no_mangle)]
pub extern "C" fn mirui_start() -> ! {
{% if backend == "sw" %}    use mirui::surface::wgpu_upload::software_mobile_host;

    software_mobile_host("{{project-name}}", |surface| {
        // Use `.projective()` instead of `.affine()` if you add `WidgetTransform3D`.
        let mut app = App::builder(surface)
            .affine()
            .fonts(template_app::fonts())
            .theme(template_app::theme(true))
            .build();
        let root = app.spawn_root().id();
        app.compose(root, template_app::build_ui());
        app
    })
    .run_ios()
{% else %}    use mirui::surface::wgpu_surface::wgpu_mobile_host;

    wgpu_mobile_host("{{project-name}}", |surface| {
        let mut app = App::builder(surface)
            .fonts(template_app::fonts())
            .theme(template_app::theme(true))
            .build();
        let root = app.spawn_root().id();
        app.compose(root, template_app::build_ui());
        app
    })
    .run_ios()
{% endif %}}
