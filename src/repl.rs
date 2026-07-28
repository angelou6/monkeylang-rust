use std::io::{Write, stdin, stdout};

use crate::{lexer::Lexer, token::TokenType};

pub fn start() {
    loop {
        let mut input = String::new();

        print!(">> ");
        stdout().flush().unwrap();
        stdin().read_line(&mut input).expect("Failed to read");

        let line = input.trim();

        let mut l = Lexer::new(line.to_string());
        let mut token = l.next_token();
        while token.token_type != TokenType::EOF {
            println!("{token}");
            token = l.next_token();
        }
    }
}
