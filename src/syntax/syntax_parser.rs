use std::arch::x86_64::{__m128, _rdrand32_step};
use std::cell::RefCell;
use std::collections::LinkedList;
use std::rc::Rc;
use std::sync::Arc;
use crate::lexing::lexer::{Lexer, LexerState};
use crate::lexing::token::{Token, TokenType};
use crate::lexing::token::TokenType::OpenBracket;
use crate::syntax::element::{SyntaxElement, SyntaxType};
use crate::syntax::element::SyntaxType::{Atom, SExpr};
use crate::syntax::syntax_parser::BackwardState::{Finished, QuoteCollection};
use crate::syntax::syntax_parser::ParserElement::{CloseBracket, Parsed, Quote};

pub enum SyntaxParserState {
    Forward,
    Finished,
    Error(String)
}

pub enum BackwardState {
    Finished,
    ListCollection,
    QuoteCollection,

}

pub enum ParserElement {
    Parsed(SyntaxElement),
    Quote(Token),
    OpenBracket(Token),
    CloseBracket(Token)
}

pub struct SyntaxParser {
    lexer: Lexer,
    parsed_elements: LinkedList<ParserElement>,
    state: SyntaxParserState
}

impl SyntaxParser {
    pub fn new(lexer: Lexer) -> SyntaxParser {
        SyntaxParser {
            lexer: lexer,
            parsed_elements: LinkedList::new(),
            state: SyntaxParserState::Forward
        }
    }

    pub fn handle(&mut self, token: Token) {
        self.parsed_elements.push_back(match token.token_type {
            TokenType::OpenBracket => ParserElement::OpenBracket(token),
            TokenType::CloseBracket => ParserElement::CloseBracket(token),
            TokenType::Quote => ParserElement::Quote(token),
            _ => {
                let token_ = Arc::from(token);
                ParserElement::Parsed(SyntaxElement::new(
                Atom,
                token_.clone(),
                token_.clone(),
                vec![]
            ))}
        })
    }

    fn backward(&mut self) {
        let last_element = self.parsed_elements.back().unwrap();
        match last_element {
            ParserElement::Quote(_) | ParserElement::OpenBracket(_) => {
                return;
            }
            ParserElement::Parsed(_) => self.expression_rolling(),
            ParserElement::CloseBracket(_) => self.list_collection()
        }
    }

    fn list_collection(&mut self) {
        let Some(ParserElement::CloseBracket(last_token)) = self.parsed_elements.pop_back() else {
            self.state = SyntaxParserState::Error("Incorrect parsing algorithm! list_collection has been called with incorrect element in last position".to_string());
            return;
        };
        let mut collected: LinkedList<SyntaxElement> = LinkedList::new();
        while matches!(self.parsed_elements.back(), Some(ParserElement::Parsed(_))) {
            let Some(ParserElement::Parsed(element)) = self.parsed_elements.pop_back() else {
                return;
            };
            collected.push_front(element);
        }
        let Some(ParserElement::OpenBracket(start_token)) = self.parsed_elements.pop_back() else {
            self.state = SyntaxParserState::Error("Incorrect token in parsing".to_string());
            return;
        };
        self.parsed_elements.push_back(Parsed(SyntaxElement::new(
            SExpr,
            Arc::from(start_token),
            Arc::from(last_token),
            collected.into_iter().collect::<Vec<SyntaxElement>>()
        )));
        self.expression_rolling();
    }

    fn expression_rolling(&mut self) {
        let Some(ParserElement::Parsed(mut curelement)) = self.parsed_elements.pop_back() else {
            self.state = SyntaxParserState::Error("Incorrect algorithm! expression_rolling has been called with incorrect last element!".to_string());
            return;
        };
        while matches!(self.parsed_elements.back(), Some(ParserElement::Quote(_))) {
            let Some(Quote(token)) = self.parsed_elements.pop_back() else { return; };
            curelement = SyntaxElement::new(
                SExpr,
                Arc::from(token),
                curelement.finish_token.clone(),
                vec![curelement]
            )
        }
        self.parsed_elements.push_back(Parsed(curelement));
    }

    fn handle_next_token(&mut self) {
        let maybe_token = self.lexer.next_token();
        if maybe_token.is_none() {
            return;
        }
        let token = maybe_token.unwrap();
        self.handle(token);
        self.backward();
    }

    fn next_element(&mut self) -> Option<SyntaxElement> {
        loop {
            if matches!(self.state, SyntaxParserState::Error(_) | SyntaxParserState::Finished) {
                return None
            }
            if self.lexer.error().is_some() {
                return None
            }
            if self.lexer.is_finished() {
                self.state = match self.parsed_elements.len() {
                    0 => SyntaxParserState::Finished,
                    _ => SyntaxParserState::Error("Incorrect expression".to_string())
                };
                return None
            }

            self.handle_next_token();

            if self.parsed_elements.len() > 1 {
                continue;
            }
            if matches!(self.parsed_elements.back(), Some(ParserElement::Parsed(_))) {
                let Some(ParserElement::Parsed(element)) = self.parsed_elements.pop_back() else {
                    return None;
                };
                return Some(element)
            }
            else {
                return None
            }
        }
    }
}

impl Iterator for SyntaxParser {
    type Item = SyntaxElement;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if matches!(self.state, SyntaxParserState::Forward) {
                let Some(next_element) = self.next_element() else {
                    continue
                };
                return Some(next_element);
            }
            else {
                return None
            }
        }
    }
}

#[cfg(test)]
mod syntax_parser_tests {
    use std::sync::Arc;
    use crate::lexing::lexer::Lexer;
    use crate::lexing::token::{Token, TokenType};
    use crate::syntax::element::{SyntaxElement, SyntaxType};
    use crate::syntax::syntax_parser::SyntaxParser;
}