use std::ops::Range;

use crate::{err, token::{self, Token, TokenKind, Tokenizer}};

#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Number(f32),
    Function(String),
    Branch(Vec<Node>),
}

impl Node {
    pub fn new_number(value: f32) -> Self {
        Node::Number(value)
    }
    pub fn new_function(name: impl Into<String>) -> Self {
        Node::Function(name.into())
    }
    pub fn new_branch(children: impl Into<Vec<Node>>) -> Self {
        Node::Branch(children.into())
    }

    pub fn from_tokenizer(mut tokenizer: Tokenizer) -> Result<Self, err::Error> {
        let mut top: Vec<Node> = vec![];
        // stack containing the previous branches and the span of their opening character
        let mut stack: Vec<(Vec<Node>, Range<usize>)> = vec![];

        while let Some(Token { span, kind }) = tokenizer.next() {
            let node = match kind {
                TokenKind::Open => {
                    stack.push((vec![], span));
                    continue;
                },
                TokenKind::Close => {
                    let Some((branch, _)) = stack.pop() else {
                        return Err(err::Error::UnmatchedClose { unmatched_close_span: span });
                    };
                    Node::new_branch(branch)
                },
                TokenKind::Plus => Node::new_function(String::from("+")),
                TokenKind::Identifier(name) => Node::new_function(name),
                TokenKind::Number(value) => Node::new_number(value.parse().map_err(|e| err::Error::InvalidNumber { span, e })?),
                TokenKind::Whitespace => continue,
                TokenKind::UnknownChar(c) => return Err(err::Error::UnexpectedChar { char: c, span }),
            };
            stack.last_mut().map(|x| &mut x.0).unwrap_or(&mut top).push(node);
        }

        if let Some((_, span)) = stack.pop() {
            Err(err::Error::UnmatchedOpen { unmatched_open_span: span })
        }
        else if top.len() == 1 {
            Ok(top.pop().unwrap())
        }
        else {
            Ok(Node::Branch(top))
        }
    }
}

pub fn parse_ast(input: &str) -> Result<Node, err::Error> {
    Node::from_tokenizer(token::Tokenizer::new(input))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty() {
        assert_eq!(parse_ast(""), Ok(Node::Branch(vec![])));
        assert_eq!(parse_ast("     "), Ok(Node::Branch(vec![])));
    }

    #[test]
    fn test_simple() {
        assert_eq!(parse_ast("1"), Ok(Node::Number(1.0)));
        assert_eq!(parse_ast("+ 1 2"), Ok(Node::Branch(vec![Node::Function(String::from("+")), Node::Number(1.0), Node::Number(2.0)])));
        assert_eq!(parse_ast("(+ 1.5 (3.14))"), Ok(Node::Branch(vec![Node::Function(String::from("+")), Node::Number(1.5), Node::Branch(vec![Node::Number(3.14)])])));
    }
}
