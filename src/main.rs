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
mod ast;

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
    // let mut st: HashSet<Arc<str>> = HashSet::new();
    // let s = "Hello";
    // st.insert(Arc::from("Hello"));
    // let Some(ex) = st.get(s) else {
    //     println!("Doesn't exist");
    //     return;
    // };
    // println!("{}", ex);

    let s = "4294967295891569090090909090909090909090913010230102301900192301923";
    let base = 1_000_000_000 as u64;
    let rbase = u32::MAX;
    let v = s
        .as_bytes()
        .rchunks(9)
        .map(|x| std::str::from_utf8(x).unwrap().parse().unwrap())
        .collect::<Vec<u32>>();
    println!("{:?}", v);
    let mut result = Vec::<u32>::new();
    for s in v.iter() {
        let mut rest: u64 = *s as u64;
        for d in result.iter_mut() {
            let s = *d as u64 * base + rest;
            rest = s / base;
            *d = (s % base) as u32;
        }
        result.push(rest as u32);
    }
    println!("{:?}", result);
    let mut chunks: Vec<u32> = Vec::new();
    for a in result.iter() {
        let mut rest: u32 = *a;
        for ch in chunks.iter_mut() {
            let head = *ch as u64 * base as u64 + rest as u64;
            *ch = (head % base) as u32;
            rest = (head / base) as u32;
        }
        chunks.push(rest);
    }
    println!("{:?}", chunks);
    println!("{}", chunks.iter().map(|x| x.to_string()).reduce(|prev, cur| {prev + cur.as_str()}).unwrap());
}