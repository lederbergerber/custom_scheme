use std::string::String;
use std::sync::Arc;
use crate::lexing::lexer::LexerState::{SymbolParsing, Error, FloatParsing, IntegerParsing, Skipping, Finished};
use crate::lexing::token::{Token, TokenType};
use crate::lexing::token::TokenType::{Symbol, CloseBracket, Float, Integer, OpenBracket};

#[derive(Debug, PartialOrd, PartialEq, Clone)]
pub enum LexerState {
    Skipping,
    SymbolParsing(usize /*start_position*/),
    StringParsing(usize /*start_position*/),
    IntegerParsing(usize /* start position */),
    FloatParsing(usize /* start position */, bool /* has_dot */),
    QuoteParsing,
    OpenBracketParsing,
    CloseBracketParsing,
    Finished,
    Error(String)
}

pub struct Lexer {
    text: Arc<str>,
    current_position: usize,
    pub(crate) state: LexerState
}


impl Lexer {
    pub fn new(string: Arc<str>) -> Lexer {
        Lexer {
            text: string,
            current_position: 0,
            state: LexerState::Skipping
        }
    }

    pub fn error(&self) -> Option<&str> {
        let LexerState::Error(string) = &self.state else { return None };
        Some(string.as_str())
    }

    pub fn is_finished(&self) -> bool {
        matches!(&self.state, Finished)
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
            },
            '0'..='9' => {
                self.state = LexerState::IntegerParsing(self.current_position);
            }
            '.' => {
                self.state = LexerState::FloatParsing(self.current_position, false);
            }
            '\'' => {
                self.state = LexerState::QuoteParsing;
            }
            '(' => {
                self.state = LexerState::OpenBracketParsing;
            }
            ')' => {
                self.state = LexerState::CloseBracketParsing;
            }
            '"' => {
                self.state = LexerState::StringParsing(self.current_position);
            }
            _ => {
                self.state = LexerState::SymbolParsing(self.current_position);
            }
        }
        None
    }

    pub fn integer(&mut self, start_position: usize) -> Option<Token> {
        if self.current_position >= self.text.len() {
            self.state = Skipping;
            return Option::Some(Token::new(
                Integer,
                start_position,
                self.current_position,
                self.text.clone()
            ))
        }
        let ch = self.next_char();
        match ch {
            '0'..='9' => {
                self.current_position += 1;
                None
            }
            '.' => {
                self.state = FloatParsing(start_position, false);
                None
            }
            ' ' | '\r' | '\n' | '\"' | '\'' | '(' | ')' => {
                self.state = Skipping;
                Option::Some(Token::new(
                    Integer,
                    start_position,
                    self.current_position,
                    self.text.clone()
                ))
            }
            _ => {
                self.state = SymbolParsing(start_position);
                None
            }
        }
    }

    pub fn float(&mut self, start_position: usize, has_dot: bool) -> Option<Token> {
        if self.current_position >= self.text.len() {
            self.state = LexerState::Skipping;
            return Option::Some(Token::new(
                Float,
                start_position,
                self.current_position,
                self.text.clone()
            ))
        }
        let ch = self.next_char();
        match ch {
            '0'..='9' => {
                self.current_position += 1;
                None
            }
            '.' => {
                self.current_position += 1;
                if has_dot {
                    self.state = SymbolParsing(start_position);
                }
                else {
                    self.state = FloatParsing(start_position, true)
                }
                None
            }
            ' ' | '\r' | '\n' | '\"' | '\'' | '(' | ')' => {
                self.state = Skipping;
                Option::Some(Token::new(
                    Float,
                    start_position,
                    self.current_position,
                    self.text.clone()
                ))
            }
            _ => {
                self.state = SymbolParsing(start_position);
                None
            }
        }
    }

    pub fn string(&mut self, start_position: usize) -> Option<Token> {
        if start_position == self.current_position {
            self.current_position += 1;
            return None
        };
        if self.current_position >= self.text.len() {
            self.state = Error(String::from("Incorrect string"));
            return None
        };
        let ch = self.next_char();
        match ch {
            '\\' => {
                self.current_position += 2;
                Option::None
            },
            '"' => {
                self.current_position += 1;
                self.state = LexerState::Skipping;
                Option::Some(Token::new(
                    TokenType::String,
                    start_position,
                    self.current_position,
                    self.text.clone()
                ))
            }
            _ => {
                self.current_position += 1;
                Option::None
            }
        }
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

    pub fn quote(&mut self) -> Option<Token> {
        self.state = Skipping;
        let result = Token::new(
            TokenType::Quote,
            self.current_position,
            self.current_position+1,
            self.text.clone()
        );
        self.current_position += 1;
        Some(result)
    }

    pub fn symbol(&mut self, start_position: usize) -> Option<Token> {
        if self.current_position >= self.text.len() {
            self.state = LexerState::Skipping;
            return Option::Some(Token::new(
                Symbol,
                start_position,
                self.current_position,
                self.text.clone()
            ));
        }
        let ch = self.next_char();
        match ch {
            ' ' | '\r' | '\n' | '(' | ')' | '\"' | '\'' => {
                self.state = LexerState::Skipping;
                Option::Some(Token::new(
                    Symbol,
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
            LexerState::SymbolParsing(start) => self.symbol(*start),
            LexerState::Skipping => self.skip(),
            LexerState::OpenBracketParsing => self.open_bracket(),
            LexerState::QuoteParsing => self.quote(),
            LexerState::IntegerParsing(start) => self.integer(*start),
            LexerState::FloatParsing(start, has_dot) => self.float(*start, *has_dot),
            LexerState::CloseBracketParsing => self.close_bracket(),
            LexerState::StringParsing(start) => self.string(*start),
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
    use crate::lexing::lexer::LexerState::Finished;
    use crate::lexing::token::{Token, TokenType};
    use crate::lexing::token::TokenType::{Symbol, CloseBracket, OpenBracket, Quote, String};

    #[test]
    fn empty_string() {
        let text: Arc<str> = Arc::from("    ");
        let mut lexer = Lexer::new(text);
        let expected: Vec<Token> = vec![];
        let received = lexer.by_ref().collect::<Vec<Token>>();
        assert_eq!(expected, received);
        assert_eq!(lexer.state, Finished);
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

        let received = lexer.by_ref().collect::<Vec<Token>>();
        assert_eq!(expected, received);
        assert_eq!(lexer.state, Finished);
    }

    #[test]
    fn borrow_symbol() {
        let text: Arc<str> = Arc::from("borrow-symbol");
        let mut lexer = Lexer::new(text.clone());
        let expected: Vec<Token> = vec![
            Token::new(
                Symbol,
                0,
                13,
                text.clone()
            )
        ];

        let received = lexer.by_ref().collect::<Vec<Token>>();
        assert_eq!(expected, received);
        assert_eq!(lexer.state, Finished);

    }

    #[test]
    fn symbol_with_brackets() {
        let text: Arc<str> = Arc::from("(((symbol)))");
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
                Symbol,
                3,
                9,
                text.clone()
            ),
            Token::new(
                CloseBracket,
                9,
                10,
                text.clone()
            ),
            Token::new(
                CloseBracket,
                10,
                11,
                text.clone()
            ),
            Token::new(
                CloseBracket,
                11,
                12,
                text.clone()
            ),
        ];

        let received = lexer.by_ref().collect::<Vec<Token>>();
        assert_eq!(expected, received);
        assert_eq!(lexer.state, Finished);

    }

    #[test]
    fn simple_string() {
        let text: Arc<str> = Arc::from("\"hello, world!\"");
        let mut lexer = Lexer::new(text.clone());
        let expected: Vec<Token> = vec![
            Token::new(
                String,
                0,
                text.len(),
                text.clone()
            )
        ];
        let received: Vec<Token> = lexer.by_ref().collect();
        assert_eq!(expected, received);
        assert_eq!(lexer.state, Finished);
    }

    #[test]
    fn simple_string_with_mirror() {
        let text: Arc<str> = Arc::from("\"hel\\\"lo, world!\"");
        let mut lexer = Lexer::new(text.clone());
        let expected: Vec<Token> = vec![
            Token::new(
                String,
                0,
                text.len(),
                text.clone()
            )
        ];
        let received: Vec<Token> = lexer.by_ref().collect();
        assert_eq!(expected, received);
        assert_eq!(lexer.state, Finished);
    }

    #[test]
    fn simple_string_with_brackets() {
        let text: Arc<str> = Arc::from("(\"hel\\\"lo, world!\")");
        let mut lexer = Lexer::new(text.clone());
        let expected: Vec<Token> = vec![
            Token::new(
                OpenBracket,
                0,
                1,
                text.clone()
            ),
            Token::new(
                String,
                1,
                text.len()-1,
                text.clone()
            ),
            Token::new(
                CloseBracket,
                text.len()-1,
                text.len(),
                text.clone()
            )
        ];
        let received: Vec<Token> = lexer.by_ref().collect();
        assert_eq!(expected, received);
        assert_eq!(lexer.state, Finished);

    }

    #[test]
    fn string_after_symbol() {
        let text: Arc<str> = Arc::from("symbol\"string\"");
        let mut lexer = Lexer::new(text.clone());
        let expected: Vec<Token> = vec![
            Token::new(
                Symbol,
                0,
                "symbol".len(),
                text.clone()
            ),
            Token::new(
                String,
                "symbol".len(),
                "symbol\"string\"".len(),
                text.clone()
            )
        ];
        let received: Vec<Token> = lexer.by_ref().collect();
        assert_eq!(expected, received);
        assert_eq!(lexer.state, Finished);
    }

    #[test]
    fn symbol_after_string() {
        let text: Arc<str> = Arc::from("\"string\"symbol");
        let mut lexer = Lexer::new(text.clone());
        let expected: Vec<Token> = vec![
            Token::new(
                String,
                0,
                "\"string\"".len(),
                text.clone()
            ),
            Token::new(
                Symbol,
                "\"string\"".len(),
                "\"string\"symbol".len(),
                text.clone()
            )
        ];
        let received: Vec<Token> = lexer.by_ref().collect();
        assert_eq!(expected, received);
        assert_eq!(lexer.state, Finished);
    }

    #[test]
    fn quote_1() {
        let text: Arc<str> = Arc::from("'");
        let mut lexer = Lexer::new(text.clone());
        let expected: Vec<Token> = vec![
            Token::new(
                Quote,
                0,
                "'".len(),
                text.clone()
            )
        ];
        let received: Vec<Token> = lexer.by_ref().collect();
        assert_eq!(expected, received);
        assert_eq!(lexer.state, Finished);
    }

    #[test]
    fn quotes() {
        let text: Arc<str> = Arc::from("'''");
        let mut lexer = Lexer::new(text.clone());
        let expected: Vec<Token> = vec![
            Token::new(
                Quote,
                0,
                "'".len(),
                text.clone()
            ),
            Token::new(
                Quote,
                "'".len(),
                "''".len(),
                text.clone()
            ),
            Token::new(
                Quote,
                "''".len(),
                "'''".len(),
                text.clone()
            ),
        ];
        let received: Vec<Token> = lexer.by_ref().collect();
        assert_eq!(expected, received);
        assert_eq!(lexer.state, Finished);
    }

    #[test]
    fn string_symbol_and_brackets() {
        let text: Arc<str> = Arc::from("(symbol) ((symbol) (\"string\")");
        let mut lexer = Lexer::new(text.clone());
        let expected: Vec<Token> = vec![
            Token::new(
                OpenBracket,
                0,
                "(".len(),
                text.clone()
            ),
            Token::new(
                Symbol,
                "(".len(),
                "(symbol".len(),
                text.clone()
            ),
            Token::new(
                CloseBracket,
                "(symbol".len(),
                "(symbol)".len(),
                text.clone()
            ),
            Token::new(
                OpenBracket,
                "(symbol) ".len(),
                "(symbol) (".len(),
                text.clone()
            ),
            Token::new(
                OpenBracket,
                "(symbol) (".len(),
                "(symbol) ((".len(),
                text.clone()
            ),
            Token::new(
                Symbol,
                "(symbol) ((".len(),
                "(symbol) ((symbol".len(),
                text.clone()
            ),
            Token::new(
                CloseBracket,
                "(symbol) ((symbol".len(),
                "(symbol) ((symbol)".len(),
                text.clone()
            ),
            Token::new(
                OpenBracket,
                "(symbol) ((symbol) ".len(),
                "(symbol) ((symbol) (".len(),
                text.clone()
            ),
            Token::new(
                String,
                "(symbol) ((symbol) (".len(),
                "(symbol) ((symbol) (\"string\"".len(),
                text.clone()
            ),
            Token::new(
                CloseBracket,
                "(symbol) ((symbol) (\"string\"".len(),
                "(symbol) ((symbol) (\"string\")".len(),
                text.clone()
            )
        ];
        let received: Vec<Token> = lexer.by_ref().collect();
        assert_eq!(expected, received);
        assert_eq!(lexer.state, Finished);
    }

    #[test]
    fn symbols_with_quote_without_separation() {
        let text: Arc<str> = Arc::from("symbol1'symbol2");
        let mut lexer = Lexer::new(text.clone());
        let expected: Vec<Token> = vec![
            Token::new(
                Symbol,
                0,
                "symbol1".len(),
                text.clone()
            ),
            Token::new(
                Quote,
                "symbol1".len(),
                "symbol1'".len(),
                text.clone()
            ),
            Token::new(
                Symbol,
                "symbol1'".len(),
                "symbol1'symbol2".len(),
                text.clone()
            ),
        ];
        let received: Vec<Token> = lexer.by_ref().collect();
        assert_eq!(expected, received);
        assert_eq!(lexer.state, Finished);
    }

    #[test]
    fn integer() {
        let text: Arc<str> = Arc::from("100");
        let mut lexer = Lexer::new(text.clone());
        let expected: Vec<Token> = vec![
            Token::new(
                TokenType::Integer,
                0,
                "100".len(),
                text.clone()
            )
        ];
        let received: Vec<Token> = lexer.by_ref().collect();
        assert_eq!(expected, received);
        assert_eq!(lexer.state, Finished);
    }

    #[test]
    fn integer_after_symbol() {
        let text: Arc<str> = Arc::from("symbol100");
        let mut lexer = Lexer::new(text.clone());
        let expected: Vec<Token> = vec![
            Token::new(
                TokenType::Symbol,
                0,
                "symbol100".len(),
                text.clone()
            )
        ];
        let received: Vec<Token> = lexer.by_ref().collect();
        assert_eq!(expected, received);
        assert_eq!(lexer.state, Finished);
    }


    #[test]
    fn integer_before_symbol() {
        let text: Arc<str> = Arc::from("100symbol");
        let mut lexer = Lexer::new(text.clone());
        let expected: Vec<Token> = vec![
            Token::new(
                TokenType::Symbol,
                0,
                "100symbol".len(),
                text.clone()
            )
        ];
        let received: Vec<Token> = lexer.by_ref().collect();
        assert_eq!(expected, received);
        assert_eq!(lexer.state, Finished);
    }

    #[test]
    fn float() {
        let text: Arc<str> = Arc::from("100.");
        let mut lexer = Lexer::new(text.clone());
        let expected: Vec<Token> = vec![
            Token::new(
                TokenType::Float,
                0,
                "100.".len(),
                text.clone()
            )
        ];
        let received: Vec<Token> = lexer.by_ref().collect();
        assert_eq!(expected, received);
        assert_eq!(lexer.state, Finished);
    }

    #[test]
    fn float_after_symbol() {
        let text: Arc<str> = Arc::from("symbol100.");
        let mut lexer = Lexer::new(text.clone());
        let expected: Vec<Token> = vec![
            Token::new(
                TokenType::Symbol,
                0,
                "symbol100.".len(),
                text.clone()
            )
        ];
        let received: Vec<Token> = lexer.by_ref().collect();
        assert_eq!(expected, received);
        assert_eq!(lexer.state, Finished);
    }

    #[test]
    fn float_before_symbol() {
        let text: Arc<str> = Arc::from("100.symbol");
        let mut lexer = Lexer::new(text.clone());
        let expected: Vec<Token> = vec![
            Token::new(
                TokenType::Symbol,
                0,
                "100.symbol".len(),
                text.clone()
            )
        ];
        let received: Vec<Token> = lexer.by_ref().collect();
        assert_eq!(expected, received);
        assert_eq!(lexer.state, Finished);
    }

    #[test]
    fn two_numbers_with_quotes() {
        let text: Arc<str> = Arc::from("100'200");
        let mut lexer = Lexer::new(text.clone());
        let expected: Vec<Token> = vec![
            Token::new(
                TokenType::Integer,
                0,
                "100".len(),
                text.clone()
            ),Token::new(
                TokenType::Quote,
                "100".len(),
                "100'".len(),
                text.clone()
            ),Token::new(
                TokenType::Integer,
                "100'".len(),
                "100'200".len(),
                text.clone()
            ),
        ];
        let received: Vec<Token> = lexer.by_ref().collect();
        assert_eq!(expected, received);
        assert_eq!(lexer.state, Finished);
    }

    #[test]
    fn two_numbers_with_brackets() {
        let text: Arc<str> = Arc::from("(100)");
        let mut lexer = Lexer::new(text.clone());
        let expected: Vec<Token> = vec![
            Token::new(
                TokenType::OpenBracket,
                0,
                "(".len(),
                text.clone()
            ),Token::new(
                TokenType::Integer,
                "(".len(),
                "(100".len(),
                text.clone()
            ),Token::new(
                TokenType::CloseBracket,
                "(100".len(),
                "(100)".len(),
                text.clone()
            ),
        ];
        let received: Vec<Token> = lexer.by_ref().collect();
        assert_eq!(expected, received);
        assert_eq!(lexer.state, Finished);
    }

    #[test]
    fn two_floats_with_quotes() {
        let text: Arc<str> = Arc::from("100.'200.");
        let mut lexer = Lexer::new(text.clone());
        let expected: Vec<Token> = vec![
            Token::new(
                TokenType::Float,
                0,
                "100.".len(),
                text.clone()
            ),Token::new(
                TokenType::Quote,
                "100.".len(),
                "100.'".len(),
                text.clone()
            ),Token::new(
                TokenType::Float,
                "100.'".len(),
                "100.'200.".len(),
                text.clone()
            ),
        ];
        let received: Vec<Token> = lexer.by_ref().collect();
        assert_eq!(expected, received);
        assert_eq!(lexer.state, Finished);
    }


    #[test]
    fn float_with_brackets() {
        let text: Arc<str> = Arc::from("(100.)");
        let mut lexer = Lexer::new(text.clone());
        let expected: Vec<Token> = vec![
            Token::new(
                TokenType::OpenBracket,
                0,
                "(".len(),
                text.clone()
            ),Token::new(
                TokenType::Float,
                "(".len(),
                "(100.".len(),
                text.clone()
            ),Token::new(
                TokenType::CloseBracket,
                "(100.".len(),
                "(100.)".len(),
                text.clone()
            ),
        ];
        let received: Vec<Token> = lexer.by_ref().collect();
        assert_eq!(expected, received);
        assert_eq!(lexer.state, Finished);
    }

    #[test]
    fn float_splitted_by_dot() {
        let text: Arc<str> = Arc::from("100.00");
        let mut lexer = Lexer::new(text.clone());
        let expected: Vec<Token> = vec![
            Token::new(
                TokenType::Float,
                0,
                "100.00".len(),
                text.clone()
            )
        ];
        let received: Vec<Token> = lexer.by_ref().collect();
        assert_eq!(expected, received);
        assert_eq!(lexer.state, Finished);
    }

    #[test]
    fn float_splitted_by_two_dots() {
        let text: Arc<str> = Arc::from("100.00.00");
        let mut lexer = Lexer::new(text.clone());
        let expected: Vec<Token> = vec![
            Token::new(
                TokenType::Symbol,
                0,
                "100.00.00".len(),
                text.clone()
            )
        ];
        let received: Vec<Token> = lexer.by_ref().collect();
        assert_eq!(expected, received);
        assert_eq!(lexer.state, Finished);
    }
    #[test]
    fn float_splitted_by_two_dots_2() {
        let text: Arc<str> = Arc::from("100.00.");
        let mut lexer = Lexer::new(text.clone());
        let expected: Vec<Token> = vec![
            Token::new(
                TokenType::Symbol,
                0,
                "100.00.".len(),
                text.clone()
            )
        ];
        let received: Vec<Token> = lexer.by_ref().collect();
        assert_eq!(expected, received);
        assert_eq!(lexer.state, Finished);
    }
}