use std::fmt::format;
use std::sync::Arc;
use crate::lexing;
use crate::lexing::lexer::Lexer;
use crate::syntax::element::{SyntaxElement, SyntaxType};
use crate::syntax::syntax_parser::SyntaxParser;

pub struct Utils {}

impl Utils {

    fn parse_atom(&self, element: &SyntaxElement) -> String {
        let token = element.start_token.clone();
        String::from(format!("{}", token.as_string()))
    }

    fn parse_expression(&self, element: &SyntaxElement) -> String {
        if element.is_quoted() {
            let second = element.children.iter().by_ref().nth(0).unwrap();
            format!("(quote {})", self.parse_one(second))
        }
        else {
            let res = element.children.iter().map(|x| {self.parse_one(x)}).reduce(|prev, cur| {prev + ", " + cur.as_str()});
            match res {
                Some(elem) => format!("({})", elem),
                None => "()".to_string()
            }
        }
    }

    fn parse_one(&self, element: &SyntaxElement) -> String {
        match element.element_type {
            SyntaxType::SExpr => self.parse_expression(element),
            SyntaxType::Atom => self.parse_atom(element)
        }
    }
    pub fn get_all(&self, string: String) -> Vec<String> {
        let string: Arc<str> = Arc::from(string.as_str());
        let lexer = Lexer::new(string.clone());
        let parser = SyntaxParser::new(lexer);
        parser.map(|x| {self.parse_one(&x)}).collect()
    }
}