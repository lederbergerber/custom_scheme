use std::sync::Arc;
use crate::lexer::LexerResult::Continue;
use crate::lexer::LexerState::{Atom, Finished, Skip};
use crate::lexer::LexerTokenType::OpenBracket;

#[derive(Debug, Clone, PartialOrd, PartialEq)]
enum LexerTokenType {
    Atom,
    OpenBracket,
    CloseBracket
}

#[derive(Debug, Clone, PartialEq)]
struct LexerToken {
    start_position: usize,
    end_position: usize,
    token_type: LexerTokenType,
    string: Arc<str>
}

impl LexerToken {
    pub fn token_string(&self) -> &str {
        &self.string[self.start_position..self.end_position]
    }
}

#[derive(Debug, PartialEq)]
enum LexerState {
    Skip,
    Atom(usize /* start position */),
    OpenBracket,
    CloseBracket,
    Finished
}

#[derive(Debug, PartialEq)]
enum LexerResult {
    Continue,
    Finished,
    ParsingError(String),
    Token(LexerToken)
}

struct Lexer {
    current_position: usize,
    string: Arc<str>,
    current_state: LexerState
}

impl Lexer {
    pub fn new(string: Arc<str>) -> Lexer {
        Lexer {
            current_position: 0,
            string: string,
            current_state: Skip
        }
    }

    fn next_char(&self) -> char {
        self.string[self.current_position..].chars().next().unwrap()
    }

    pub fn skip(&mut self) -> LexerResult {
        if self.current_position >= self.string.len() {
            self.current_state = LexerState::Finished;
            return LexerResult::Finished
        }
        let symbol = self.next_char();
        match symbol {
            ' ' | '\r' | '\n' => {
                self.current_position += 1;
                Continue
            },
            '(' => {
                self.current_state = LexerState::OpenBracket;
                Continue
            }
            ')' => {
                self.current_state = LexerState::CloseBracket;
                Continue
            }
            _ => {
                self.current_state = Atom(self.current_position);
                Continue
            }
        }
    }

    fn atom(&mut self, start_position: usize) -> LexerResult {
        if self.current_position >= self.string.len() {
            self.current_state = Skip;
            return LexerResult::Token(LexerToken {
                start_position: start_position,
                end_position: self.current_position,
                token_type: LexerTokenType::Atom,
                string: self.string.clone()
            })
        }
        let symbol = self.next_char();
        match symbol {
            ' ' | '\r' | '\n' | '(' | ')' => {
                self.current_state = Skip;
                LexerResult::Token(LexerToken {
                    start_position: start_position,
                    end_position: self.current_position,
                    token_type: LexerTokenType::Atom,
                    string: self.string.clone()
                })
            },
            _ => {
                self.current_position += 1;
                Continue
            }
        }
    }

    fn open_bracket(&mut self) -> LexerResult {
        let start_position = self.current_position;
        self.current_position += 1;
        self.current_state = Skip;
        LexerResult::Token(LexerToken{
            start_position: start_position,
            end_position: self.current_position,
            token_type: OpenBracket,
            string: self.string.clone()
        })
    }


    fn close_bracket(&mut self) -> LexerResult {
        let start_position = self.current_position;
        self.current_position += 1;
        self.current_state = Skip;
        LexerResult::Token(LexerToken{
            start_position: start_position,
            end_position: self.current_position,
            token_type: LexerTokenType::CloseBracket,
            string: self.string.clone()
        })
    }

    pub fn parse_next_char(&mut self) -> LexerResult {
        match self.current_state {
            Atom(start_position) => self.atom(start_position),
            Skip => self.skip(),
            LexerState::OpenBracket => self.open_bracket(),
            LexerState::CloseBracket => self.close_bracket(),
            Finished => LexerResult::Finished
        }
    }

    pub fn next_token(&mut self) -> LexerResult {
        loop {
            let next = self.parse_next_char();
            let result = match next {
                LexerResult::Continue => true,
                _ => false
            };
            if !result {
                return next
            }
        }
    }

}

impl Iterator for Lexer {
    type Item = Result<LexerToken, String>;

    fn next(&mut self) -> Option<Self::Item> {
        let next_token = self.next_token();
        match next_token {
            LexerResult::Finished => Option::None,
            LexerResult::Continue => Option::Some(Err("Incorrect continue".to_string())),
            LexerResult::Token(token) => Option::Some(Ok(token)),
            LexerResult::ParsingError(string) => Option::Some(Err(string))
        }
    }
}


#[cfg(test)]
mod lexer_tests {
    use std::sync::Arc;
    use crate::lexer::{Lexer, LexerTokenType};

    #[test]
    fn just_brackets() {
        let string: Arc<str> = Arc::from("(())");
        let lexer = Lexer::new(string);
        let parsing_result: Vec<_> = lexer.collect();
        let expected = vec![
            LexerTokenType::OpenBracket,
            LexerTokenType::OpenBracket,
            LexerTokenType::CloseBracket,
            LexerTokenType::CloseBracket
        ];
        assert_eq!(parsing_result.iter().map(|x| {x.clone().unwrap().token_type}).collect::<Vec<LexerTokenType>>(), expected);
    }

    #[test]
    fn atom_and_bracket() {
        let string = Arc::from("(atom)");
        let lexer = Lexer::new(string);
        let parsing_result: Vec<_> = lexer.map(|x|{x.unwrap()}).collect();
        let expected = vec![
            LexerTokenType::OpenBracket,
            LexerTokenType::Atom,
            LexerTokenType::CloseBracket
        ];
        assert_eq!(parsing_result.iter().map(|x|{x.clone().token_type}).collect::<Vec<_>>(), expected);

        let value = parsing_result.iter().nth(1).unwrap().token_string();
        assert_eq!("atom", value);

    }
}