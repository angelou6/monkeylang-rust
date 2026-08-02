mod evaluation;
mod lexer;
mod parser;
mod repl;

fn main() {
    println!("Welcome to Monkey Programming Language!\n");
    repl::start();
}
