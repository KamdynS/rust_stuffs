use monkey::{Lexer, Parser};
use std::io::{self, BufRead, Write};

fn main() {
    let stdin = io::stdin();
    loop {
        print!(">> ");
        io::stdout().flush().unwrap();
        let mut line = String::new();
        if stdin.lock().read_line(&mut line).unwrap() == 0 {
            break;
        }
        for tok in Lexer::new(&line) {
            let parser = Parser::new(&line);
            println!("{tok:?}");
        }
    }
}
