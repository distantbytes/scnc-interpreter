use std::{io, env};
pub fn get_args() -> Vec<String> {
    return env::args().collect();
}
pub fn get_editor_input(placeholder: &str) -> io::Result<String> {
    return edit::edit(placeholder);
}
