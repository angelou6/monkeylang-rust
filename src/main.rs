mod token;
mod lexer;
mod repl;

fn main() {
    println!("Welcome to Monkey Programming Language!\n");
    repl::start();
}
