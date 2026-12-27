use std::{io, env};
use indicatif::{ProgressBar, ProgressStyle};

pub fn get_args() -> Vec<String> {
    return env::args().collect();
}

pub fn get_editor_input(placeholder: &str) -> io::Result<String> {
    return edit::edit(placeholder);
}

static PROGRESS_BAR: std::sync::OnceLock<ProgressBar> = std::sync::OnceLock::new();

pub fn update_progress(p: f32) {
    //bc1
    let bar = PROGRESS_BAR.get_or_init(
        || {
            let pb = ProgressBar::new(100);
            pb.set_style(ProgressStyle::with_template("{msg:.green.bold}").unwrap());
            pb.set_message("Lexing...");
            pb
        }
    );
    bar.set_message(format!("Lexing...{:.2}%", p));
    bar.set_position(p as u64);
    if p >= 100.0 {
        if let Some(bar) = PROGRESS_BAR.get() {
        bar.finish();
        }
    }
}
