use std::collections::HashSet;
use std::hash::DefaultHasher;
use std::ptr::hash;
use std::sync::{Arc, Mutex};
use lazy_static::lazy_static;
use once_cell::unsync::Lazy;

lazy_static! {
    static ref INDENT: Mutex<HashSet<Arc<str>>> = Mutex::new(HashSet::new());
}

fn indent(string: &str) -> Arc<str> {
    let mut hashset = INDENT.lock().unwrap();
    if let Some(result) = hashset.get(string) {
        result.clone()
    } else {
        let result_ = Arc::<str>::from(string);
        hashset.insert(result_.clone());
        result_.clone()
    }
}

#[derive(Debug, PartialOrd, PartialEq, Clone)]
pub enum TokenType {
    Symbol,
    OpenBracket,
    CloseBracket,
    String,
    Integer,
    Float,
    Quote
}

#[derive(Debug, PartialOrd, PartialEq)]
pub struct Token {
    pub(crate) token_type: TokenType,
    start_pos: usize,
    end_pos: usize,
    source_string: Arc<str>,
    indent: Arc<str>
}

impl Token {

    pub fn new(
        token_type: TokenType,
        start_pos: usize,
        end_pos: usize,
        source_string: Arc<str>
    ) -> Token {
        let text = &source_string[start_pos..end_pos];
        Token {
            token_type: token_type,
            start_pos: start_pos,
            end_pos: end_pos,
            source_string: source_string.clone(),
            indent: indent(text)
        }
    }

    pub fn text(&self) -> &str {
        &self.source_string[self.start_pos..self.end_pos]
    }

    pub fn as_string(&self) -> String {
        if false {
            match self.token_type {
                TokenType::Float => String::from(format!("float[{}]", self.text())),
                TokenType::Quote => String::from("quote"),
                TokenType::Integer => String::from(format!("int[{}]", self.text())),
                TokenType::Symbol => String::from(format!("symbol[{}]", self.text())),
                TokenType::OpenBracket => String::from("("),
                TokenType::CloseBracket => String::from(")"),
                TokenType::String => String::from(format!("str[{}]", self.text()))
            }
        }
        else {
            String::from(self.text())
        }
    }

    pub fn is_quote(&self) -> bool {
        self.token_type == TokenType::Quote
    }
}

#[cfg(test)]
mod token_tests {
    use std::sync::Arc;
    use crate::lexing::token::Token;
    use crate::lexing::token::TokenType::Symbol;

    #[test]
    fn token_string() {
    }

}