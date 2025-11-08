use std::sync::Arc;
use crate::lexing::token::Token;
use crate::syntax::element::SyntaxType::{Atom, SExpr};

#[derive(Debug, PartialEq)]
pub enum SyntaxType {
    SExpr,
    Atom
}
pub struct SyntaxElement {
    pub element_type: SyntaxType,
    pub start_token: Arc<Token>,
    pub finish_token: Arc<Token>,
    pub children: Vec<SyntaxElement>,
}

impl SyntaxElement {
    pub fn new(
        element_type: SyntaxType,
        start_token: Arc<Token>,
        finish_token: Arc<Token>,
        children: Vec<SyntaxElement>
    ) -> SyntaxElement {
        SyntaxElement {
            element_type: element_type,
            start_token: start_token,
            finish_token: finish_token,
            children: children,
        }
    }

    pub fn has_subexpressions(&self) -> bool {
        self.children.iter().by_ref()
            .map(|x| {(*x).is_atom()})
            .fold(true, |prev, cur| {prev && cur})
    }

    pub fn has_elements(&self) -> bool {
        self.children.len() == 0
    }

    pub fn is_atom(&self) -> bool {self.element_type == Atom}
    pub fn is_expression(&self) -> bool {self.element_type == SExpr}
    pub fn is_quoted(&self) -> bool {self.element_type == SExpr && self.children.len() == 1 && self.start_token.is_quote()}
}