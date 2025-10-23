use std::sync::Arc;
use crate::lexing::lexer::LexerState::{Skipping};
use crate::lexing::token::{Token};
use crate::lexing::token::TokenType::{Atom, CloseBracket, OpenBracket};

#[derive(Debug, PartialOrd, PartialEq, Clone)]
pub enum LexerState {
    Skipping,
    AtomParsing(usize /*start_position*/),
    OpenBracketParsing,
    CloseBracketParsing,
    Finished,
    Error(String)
}

pub struct Lexer {
    text: Arc<str>,
    current_position: usize,
    state: LexerState
}


impl Lexer {
    pub fn new(string: Arc<str>) -> Lexer {
        Lexer {
            text: string,
            current_position: 0,
            state: LexerState::Skipping
        }
    }

    pub fn next_char(&mut self) -> char {
        self.text[self.current_position..].chars().next().unwrap()
    }

    pub fn skip(&mut self) -> Option<Token> {
        if self.current_position >= self.text.len() {
            self.state = LexerState::Finished;
            return Option::None;
        }
        let ch = self.next_char();
        match ch {
            ' ' | '\r' | '\n' => {
                self.current_position += 1;
            }
            '(' => {
                self.state = LexerState::OpenBracketParsing;
            }
            ')' => {
                self.state = LexerState::CloseBracketParsing;
            }
            _ => {
                self.state = LexerState::AtomParsing(self.current_position);
            }
        }
        None
    }

    pub fn open_bracket(&mut self) -> Option<Token> {
        self.state = LexerState::Skipping;
        let result = Some(Token::new(
            OpenBracket,
            self.current_position,
            self.current_position+1,
            self.text.clone()
        ));
        self.current_position += 1;
        result
    }

    pub fn close_bracket(&mut self) -> Option<Token> {
        self.state = LexerState::Skipping;
        let result = Some(Token::new(
            CloseBracket,
            self.current_position,
            self.current_position+1,
            self.text.clone()
        ));
        self.current_position += 1;
        result
    }

    pub fn atom(&mut self, start_position: usize) -> Option<Token> {
        if self.current_position >= self.text.len() {
            self.state = LexerState::Skipping;
            return Option::Some(Token::new(
                Atom,
                start_position,
                self.current_position,
                self.text.clone()
            ));
        }
        let ch = self.next_char();
        match ch {
            ' ' | '\r' | '\n' | '(' | ')' => {
                self.state = LexerState::Skipping;
                Option::Some(Token::new(
                    Atom,
                    start_position,
                    self.current_position,
                    self.text.clone()
                ))
            },
            _ => {
                self.current_position += 1;
                Option::None
            }
        }
    }

    pub fn handle_next(&mut self) -> Option<Token> {
        let state = &self.state;
        match state {
            LexerState::AtomParsing(start) => self.atom(*start),
            LexerState::Skipping => self.skip(),
            LexerState::OpenBracketParsing => self.open_bracket(),
            LexerState::CloseBracketParsing => self.close_bracket(),
            LexerState::Error(_) => Option::None,
            LexerState::Finished => Option::None
        }
    }
    pub fn next_token(&mut self) -> Option<Token> {
        while self.state == Skipping {
            self.handle_next();
        }
        loop {
            let next_token = self.handle_next();
            match &self.state {
                LexerState::Finished | LexerState::Error(_) | LexerState::Skipping => return next_token,
                _ => continue
            }
        }
    }
}

impl Iterator for Lexer {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        self.next_token()
    }
}

#[cfg(test)]
mod lexer_tests {
    use std::sync::Arc;
    use crate::lexing::lexer::Lexer;
    use crate::lexing::token::Token;
    use crate::lexing::token::TokenType::{Atom, CloseBracket, OpenBracket};

    #[test]
    fn empty_string() {
        let text: Arc<str> = Arc::from("    ");
        let mut lexer = Lexer::new(text);
        let expected: Vec<Token> = vec![];
        let received = lexer.collect::<Vec<Token>>();
        assert_eq!(expected, received);
    }

    #[test]
    fn brackets() {
        let text: Arc<str> = Arc::from(")(())");
        let mut lexer = Lexer::new(text.clone());
        let expected: Vec<Token> = vec![
            Token::new(
                CloseBracket,
                0,
                1,
                text.clone()
            ),
            Token::new(
                OpenBracket,
                1,
                2,
                text.clone()
            ),
            Token::new(
                OpenBracket,
                2,
                3,
                text.clone()
            ),
            Token::new(
                CloseBracket,
                3,
                4,
                text.clone()
            ),
            Token::new(
                CloseBracket,
                4,
                5,
                text.clone()
            )
        ];

        let received = lexer.collect::<Vec<Token>>();
        assert_eq!(expected, received);
    }

    #[test]
    fn borrow_atom() {
        let text: Arc<str> = Arc::from("borrow-atom");
        let mut lexer = Lexer::new(text.clone());
        let expected: Vec<Token> = vec![
            Token::new(
                Atom,
                0,
                11,
                text.clone()
            )
        ];

        let received = lexer.collect::<Vec<Token>>();
        assert_eq!(expected, received);

    }

    #[test]
    fn atom_with_brackets() {
        let text: Arc<str> = Arc::from("(((atom)))");
        let mut lexer = Lexer::new(text.clone());
        let expected: Vec<Token> = vec![
            Token::new(
                OpenBracket,
                0,
                1,
                text.clone()
            ),
            Token::new(
                OpenBracket,
                1,
                2,
                text.clone()
            ),
            Token::new(
                OpenBracket,
                2,
                3,
                text.clone()
            ),
            Token::new(
                Atom,
                3,
                7,
                text.clone()
            ),
            Token::new(
                CloseBracket,
                7,
                8,
                text.clone()
            ),
            Token::new(
                CloseBracket,
                8,
                9,
                text.clone()
            ),
            Token::new(
                CloseBracket,
                9,
                10,
                text.clone()
            ),
        ];

        let received = lexer.collect::<Vec<Token>>();
        assert_eq!(expected, received);

    }
}