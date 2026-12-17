use mirui::prelude::*;
{% if desktop-backend == "sdl" %}use mirui::surface::sdl::SdlSurface;
{% else %}use mirui::render::wgpu::WgpuRendererFactory;
use mirui::surface::wgpu_surface::WgpuSurface;
{% endif %}{% if dynamic-modules %}use mirvm::{MirvmAppExt, ModuleResourcesPlugin};
use std::{cell::Cell, path::PathBuf, rc::Rc};

#[path = "../../../modules/panel.bind.rs"]
#[rustfmt::skip]
mod panel_bind;

const INITIAL_PANEL_MIRX: &[u8] = include_bytes!("../../../modules/panel.mirx");
{% else %}
use app as template_app;
{% endif %}
fn main() {
{% if desktop-backend == "sdl" %}    let backend = SdlSurface::new("{{project-name}}", 480, 320);
{% if dynamic-modules %}    let mut app = App::new(backend);
{% else %}    let mut app = App::builder(backend)
        .with_fonts(template_app::fonts())
        .build();
{% endif %}{% else %}    let backend = WgpuSurface::new("{{project-name}}", 480, 320).expect("WGPU initialization failed");
{% if dynamic-modules %}    let mut app = App::builder(backend)
        .with_factory(WgpuRendererFactory::new())
        .build();
{% else %}    let mut app = App::builder(backend)
        .with_factory(WgpuRendererFactory::new())
        .with_fonts(template_app::fonts())
        .build();
{% endif %}{% endif %}    app.with_default_systems();
{% if dynamic-modules %}
    let mirx_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../modules/panel.mirx");
    let panel_reloaded = Rc::new(Cell::new(false));
    let reloaded = Rc::clone(&panel_reloaded);
    app.add_plugin(
        ModuleResourcesPlugin::new()
            .with_watched_file_fallback(panel_bind::MODULE_NAME, mirx_path, INITIAL_PANEL_MIRX)
            .on_sync(move |event| {
                if event.token == panel_bind::MODULE_NAME
                    && event.is_reload
                    && event.error.is_none()
                {
                    reloaded.set(true);
                }
            }),
    );

    let root = app.spawn_root().id();
    app.install_module(panel_bind::MODULE_NAME)
        .expect("install panel");
    app.compose(root, panel_bind::panel());
    while !app.tick() {
        if panel_reloaded.replace(false) {
            if let Err(error) = app.install_module(panel_bind::MODULE_NAME) {
                eprintln!("Could not install reloaded panel: {error:?}");
            }
        }
    }
{% else %}
    app.with_theme(template_app::theme(true));
    let root = app.spawn_root().id();
    app.compose(root, template_app::build_ui());
    app.run();
{% endif %}}
