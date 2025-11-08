use std::hash::DefaultHasher;
use std::sync::Arc;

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
    source_string: Arc<str>
}

impl Token {

    pub fn new(
        token_type: TokenType,
        start_pos: usize,
        end_pos: usize,
        source_string: Arc<str>
    ) -> Token {
        Token {
            token_type: token_type,
            start_pos: start_pos,
            end_pos: end_pos,
            source_string: source_string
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
        let origin_string: Arc<str> = Arc::from("hello, world");
        let token = Token {
            source_string: origin_string.clone(),
            token_type: Symbol,
            start_pos: 0,
            end_pos: 5
        };
        assert_eq!(token.text(), "hello")
    }

}