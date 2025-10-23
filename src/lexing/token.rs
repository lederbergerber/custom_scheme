use std::sync::Arc;

#[derive(Debug, PartialOrd, PartialEq, Clone)]
pub enum TokenType {
    Atom,
    OpenBracket,
    CloseBracket
}

#[derive(Debug, PartialOrd, PartialEq)]
pub struct Token {
    token_type: TokenType,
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
}

#[cfg(test)]
mod token_tests {
    use std::sync::Arc;
    use crate::lexing::token::Token;
    use crate::lexing::token::TokenType::Atom;

    #[test]
    fn token_string() {
        let origin_string: Arc<str> = Arc::from("hello, world");
        let token = Token {
            source_string: origin_string.clone(),
            token_type: Atom,
            start_pos: 0,
            end_pos: 5
        };
        assert_eq!(token.text(), "hello")
    }
}