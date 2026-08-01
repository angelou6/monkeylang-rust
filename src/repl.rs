use std::io::{Write, stdin, stdout};

use crate::{lexer::lexer::Lexer, parser::parser::Parser};

pub fn start() {
    loop {
        let mut input = String::new();

        print!(">> ");
        stdout().flush().unwrap();
        stdin().read_line(&mut input).expect("Failed to read");

        let line = input.trim();

        let l = Lexer::new(line);
        let mut p = Parser::new(l);

        let program = p.parse_program().expect("Program is None");
        if !p.errors.is_empty() {
            println!("Errors:");
            println!("\t{}", p.errors.join(", "))
        }

        println!("{}", program.string())
    }
}
