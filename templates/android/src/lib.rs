#![cfg(target_os = "android")]

use mirui::prelude::*;
use winit::platform::android::activity::AndroidApp;

#[path = "ui.rs"]
mod template_app;

#[unsafe(no_mangle)]
pub fn android_main(android_app: AndroidApp) {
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
    .run_android(android_app);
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
    .run_android(android_app);
{% endif %}}
