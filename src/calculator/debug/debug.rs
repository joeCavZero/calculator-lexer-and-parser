use std::io::Write;

use colored::Colorize;
use supports_color::Stream;

use crate::calculator::Position;

pub fn error() -> String {
    let text = "[error]".to_string();
    if let Some(color_level) = supports_color::on(Stream::Stdout) {
        if color_level.has_16m || color_level.has_256 {
            text
                .bold()
                .bright_red()
                .to_string()
        } else {
            text
        }
    } else {
        text
    }
}

pub fn position(position: Position) -> String {
    let text = format!("[column: {}]", position.column);
    if let Some(color_level) = supports_color::on(Stream::Stdout) {
        if color_level.has_16m || color_level.has_256 {
            text
                .bold()
                .bright_yellow()
                .to_string()
        } else {
            text
        }
    } else {
        text
    }
}

pub fn repl() -> String {
    let text = ">> ".to_string();
    if let Some(color_level) = supports_color::on(Stream::Stdout) {
        if color_level.has_16m || color_level.has_256 {
            text
                .bold()
                .bright_cyan()
                .to_string()
        } else {
            text
        }
    } else {
        text
    }
}

pub fn exit_error(message: String) {
    println!("{} {}", error(), message);
    std::io::stdout().flush().expect("Failed to flush stdout");
    std::process::exit(1);
}

pub fn exit_positinal_error(message: String, pos: Position) -> ! {
    println!(
        "{} {} {}",
        error(),
        message,
        position(pos),
    );
    std::io::stdout().flush().expect("Failed to flush stdout");
    std::process::exit(1);
}