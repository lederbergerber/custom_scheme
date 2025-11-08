use std::collections::HashSet;
use std::io;
use std::sync::Arc;
use crate::lexing::lexer::Lexer;
use crate::lexing::lexer::LexerState::Error;
use crate::lexing::token::Token;
use crate::syntax::utils::Utils;
use crate::text::text::Text;

mod lexing;
mod syntax;
mod text;

fn main() {
    // loop {
    //     let mut string = String::new();
    //     io::stdin().read_line(&mut string).unwrap();
    //     let mut lexer = Lexer::new(Arc::from(&string[0..]));
    //     println!("{:?}", Utils{}.strings(lexer.by_ref().collect::<Vec<Token>>()));
    //     match lexer.state {
    //         Error(err) => println!("ERROR: {}", err),
    //         _ => continue
    //     }
    // }
    // loop {
    //     let mut string = String::new();
    //     io::stdin().read_line(&mut string).unwrap();
    //     let string = Utils{}.get_all(string);
    //     println!("{:?}", string);
    // }
    let mut st: HashSet<Arc<str>> = HashSet::new();
    let s = "Hello";
    st.insert(Arc::from("Hello"));
    let Some(ex) = st.get(s) else {
        println!("Doesn't exist");
        return;
    };
    println!("{}", ex);
}