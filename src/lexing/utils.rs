use std::fmt::format;
use crate::lexing::lexer::Lexer;
use crate::lexing::token::{Token, TokenType};

pub struct Utils {}

impl Utils {

    pub fn strings(&mut self, tokens: Vec<Token>) -> Vec<String> {
        tokens.iter().map(|token| {
            token.as_string()
        }).collect()
    }
}