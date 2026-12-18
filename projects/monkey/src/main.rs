use monkey::Parser;
use std::io::{self, BufRead, Write};

const PROMPT: &str = ">> ";

pub fn start() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    loop {
        print!("{PROMPT}");
        io::stdout().flush().expect("failed to flush stdout");

        let Some(Ok(line)) = lines.next() else {
            break; // EOF (Ctrl-D) or read error
        };

        let mut parser = Parser::new(&line);
        let program = parser.parse_program();

        if !parser.errors().is_empty() {
            print_parser_errors(parser.errors());
            continue;
        }

        println!("{program}");
    }
}

fn print_parser_errors(errors: &[String]) {
    println!("parser errors:");
    for error in errors {
        println!("\t{error}");
    }
}
fn main() {
    println!("Monkey REPL. Ctrl-D to exit.");
    start();
}
