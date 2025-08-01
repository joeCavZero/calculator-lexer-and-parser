use std::io::Write;

use crate::calculator::{self, debug, Position};

pub fn start_cli() {
    loop {
        let mut input = String::new();
        print!("{}", debug::repl());
        std::io::stdout().flush().expect("Failed to flush stdout");
        std::io::stdin().read_line(&mut input).expect("Failed to read line");
        let input = input.trim();

        if input == "exit" {
            break;
        }

        match process_command(input) {
            Ok(result) => println!("{}", result),
            Err((err, pos)) => debug::exit_positinal_error(err, pos),
        }
    }
}

fn process_command(command: &str) -> Result<f64, (String, Position)> {
    let ptokens = match calculator::lex(command) {
        Ok(ptkns) => ptkns,
        Err(err) => return Err(err),
    };
    let mut ptokens_iter = ptokens.into_iter();
    let ast = match calculator::Expression::parse_expression(&mut ptokens_iter, 0) {
        Ok(expr) => expr,
        Err(err) => return Err(err),
    };
    Ok(ast.evaluate())
}