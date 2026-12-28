{% if dynamic-modules %}{% if desktop-backend != "softbuffer" %}use mirui::app::StepOutcome;
{% endif %}{% endif %}use mirui::prelude::*;
{% if desktop-backend == "sdl" %}use mirui::surface::sdl::SdlSurface;
{% elsif desktop-backend == "softbuffer" %}use mirui::surface::softbuffer::SoftbufferHost;
{% else %}use mirui::surface::wgpu_surface::WgpuSurface;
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
{% if desktop-backend == "softbuffer" %}{% if dynamic-modules %}    let mirx_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../modules/panel.mirx");
    let panel_reloaded = Rc::new(Cell::new(false));
    let reloaded_hook = Rc::clone(&panel_reloaded);
    SoftbufferHost::new("{{project-name}}", 480, 320)
        .run_with_hooks(
            move |surface, _waker| {
                let reloaded = Rc::clone(&panel_reloaded);
                let mut app = App::builder(surface).build();
                app.add_plugin(
                    ModuleResourcesPlugin::new()
                        .with_watched_file_fallback(
                            panel_bind::MODULE_NAME,
                            mirx_path,
                            INITIAL_PANEL_MIRX,
                        )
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
                app
            },
            move |app, _tick| {
                if reloaded_hook.replace(false) {
                    if let Err(error) = app.install_module(panel_bind::MODULE_NAME) {
                        eprintln!("Could not install reloaded panel: {error:?}");
                    }
                }
                true
            },
        )
        .expect("softbuffer host failed");
{% else %}    SoftbufferHost::new("{{project-name}}", 480, 320)
        .run(|surface| {
            let mut app = App::builder(surface)
                .fonts(template_app::fonts())
                .theme(template_app::theme(true))
                .build();
            let root = app.spawn_root().id();
            app.compose(root, template_app::build_ui());
            app
        })
        .expect("softbuffer host failed");
{% endif %}{% else %}{% if desktop-backend == "sdl" %}    let backend = SdlSurface::new("{{project-name}}", 480, 320).expect("SDL initialization failed");
{% else %}    let backend = WgpuSurface::new("{{project-name}}", 480, 320).expect("WGPU initialization failed");
{% endif %}{% if dynamic-modules %}    let mut app = App::builder(backend).build();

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
    loop {
        match app.try_step() {
            Ok(StepOutcome::Quit) => break,
            Ok(StepOutcome::Presented) => {}
            Ok(StepOutcome::Idle) => {
                std::thread::sleep(std::time::Duration::from_millis(8));
            }
            Err(error) => {
                eprintln!("Frame render error: {error:?}");
                std::thread::sleep(std::time::Duration::from_millis(16));
            }
        }
        if panel_reloaded.replace(false) {
            if let Err(error) = app.install_module(panel_bind::MODULE_NAME) {
                eprintln!("Could not install reloaded panel: {error:?}");
            }
        }
    }
{% else %}    let mut app = App::builder(backend)
        .fonts(template_app::fonts())
        .theme(template_app::theme(true))
        .build();
    let root = app.spawn_root().id();
    app.compose(root, template_app::build_ui());
    app.run();
{% endif %}{% endif %}}
