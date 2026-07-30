mod ast;
mod lexer;
mod parser;
mod repl;
mod token;

fn main() {
    println!("Welcome to Monkey Programming Language!\n");
    repl::start();
}
