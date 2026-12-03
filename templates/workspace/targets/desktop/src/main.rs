use mirui::prelude::*;
{% if desktop-backend == "sdl" %}use mirui::surface::sdl::SdlSurface;
{% else %}use mirui::render::wgpu::WgpuRendererFactory;
use mirui::surface::wgpu_surface::WgpuSurface;
{% endif %}{% if dynamic-modules %}use mirvm::{MirvmAppExt, ModuleResourcesPlugin};
use std::{cell::Cell, path::PathBuf, rc::Rc};

#[path = "../../../modules/panel.bind.rs"]
mod panel_bind;

const INITIAL_PANEL_MIRX: &[u8] = include_bytes!("../../../modules/panel.mirx");
{% else %}
use app as template_app;
{% endif %}
fn main() {
{% if desktop-backend == "sdl" %}    let backend = SdlSurface::new("{{project-name}}", 480, 320);
    let mut app = App::new(backend);
{% else %}    let backend = WgpuSurface::new("{{project-name}}", 480, 320).expect("WGPU initialization failed");
    let mut app = App::with_factory(backend, WgpuRendererFactory::new());
{% endif %}    app.with_default_widgets().with_default_systems();
{% if dynamic-modules %}
    let mirx_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../modules/panel.mirx");
    let loader_path = mirx_path.clone();
    let panel_reloaded = Rc::new(Cell::new(false));
    let reloaded = Rc::clone(&panel_reloaded);
    app.add_plugin(
        ModuleResourcesPlugin::new()
            .with_byte_loader(move |token| {
                if token == panel_bind::MODULE_NAME {
                    let bytes =
                        std::fs::read(&loader_path).unwrap_or_else(|_| INITIAL_PANEL_MIRX.to_vec());
                    Some(Ok::<Vec<u8>, std::convert::Infallible>(bytes))
                } else {
                    None
                }
            })
            .watch_file(panel_bind::MODULE_NAME, mirx_path)
            .on_sync(move |event| {
                if event.token == panel_bind::MODULE_NAME && event.is_reload && event.error.is_none() {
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
    let root = app.spawn_root().id();
    app.compose(root, template_app::build_ui());
    app.run();
{% endif %}}
