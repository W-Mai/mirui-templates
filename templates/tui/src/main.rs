use std::io;
use std::time::{Duration, Instant};

use mirui::app::StepOutcome;
use mirui::prelude::*;
use mirui::surface::{CrosstermSurface, TuiColor, TuiGraphics, TuiSurfaceBuilder};

mod ui;

fn main() -> io::Result<()> {
    let surface = CrosstermSurface::builder()
        .color(TuiColor::Auto)
        .graphics(TuiGraphics::HalfBlock)
        .kitty_keyboard(true)
        .mouse(true)
        .ctrl_c_quits(true)
        .open()?;

    let mut app = App::builder(surface).theme(ui::theme()).max_fps(60).build();
    ui::setup(&mut app);

    let frame_period = Duration::from_millis(16);
    let mut next_frame = Instant::now();
    app.render()
        .map_err(|error| io::Error::other(format!("{error:?}")))?;
    loop {
        match app.try_step() {
            Ok(StepOutcome::Quit) => break,
            Ok(StepOutcome::Presented) => {
                let now = Instant::now();
                next_frame = if now >= next_frame {
                    now + frame_period
                } else {
                    next_frame + frame_period
                };
                if let Some(wait) = next_frame.checked_duration_since(Instant::now()) {
                    std::thread::sleep(wait);
                }
            }
            Ok(StepOutcome::Idle) => {
                next_frame = Instant::now();
            }
            Err(error) => {
                eprintln!("TUI render error: {error:?}");
                break;
            }
        }
    }
    Ok(())
}
