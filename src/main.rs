use std::io;
use std::sync::Arc;
use crate::lexing::lexer::Lexer;

mod lexing;

fn main() {
    loop {
        let mut string = String::new();
        io::stdin().read_line(&mut string).unwrap();
        let lexer = Lexer::new(Arc::from(&string[0..]));
        println!("{:?}", lexer.map(|x| {x.text().to_string()}).collect::<Vec<String>>());
    }
}