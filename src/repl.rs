use std::{
    cell::RefCell,
    io::{Write, stdin, stdout},
    rc::Rc,
};

use crate::{
    evaluation::{evaluator, object::Enviroment},
    lexer::lexer::Lexer,
    parser::{ast::Node, parser::Parser},
};

pub fn start() {
    let env = Rc::new(RefCell::new(Enviroment::new()));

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

        let evaluated = evaluator::eval(Node::Program(program), &env);
        if let Some(e) = evaluated {
            println!("{}", e.inspect())
        }
    }
}
