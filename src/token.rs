use std::ops::Range;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token<'a> {
    pub span: Range<usize>,
    pub kind: TokenKind<'a>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind<'a> {
    Open,
    Close,
    Plus,
    Identifier(&'a str),
    Number(&'a str),
    Whitespace,
    /// Catch-all for characters not expected by the parser
    UnknownChar(char),
}

pub struct Tokenizer<'a> {
    input: &'a str,
    offset: usize,
}

impl Tokenizer<'_> {
    pub const OPENING_BRACKET: char = '(';
    pub const CLOSING_BRACKET: char = ')';
    pub const PLUS: char = '+';

    pub fn is_identifier_char_first(c: char) -> bool {
        c.is_alphabetic() || c == '_'
    }

    pub fn is_identifier_char_body(c: char) -> bool {
        c.is_alphanumeric() || c == '-'
    }
}

impl<'a> Tokenizer<'a> {
    pub fn new(input: &'a str) -> Self {
        let trimmed = input.trim();
        Tokenizer {
            input: trimmed,
            offset: trimmed.as_ptr() as usize - input.as_ptr() as usize,
        }
    }
}

impl<'a> Iterator for Tokenizer<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let mut chars = self.input[self.offset..].chars();
        let create_token = |kind, len: usize| {
            Token {
                span: self.offset..self.offset + len,
                kind,
            }
        };

        let token = match chars.next() {
            Some(Self::OPENING_BRACKET) => create_token(TokenKind::Open, Self::OPENING_BRACKET.len_utf8()),
            Some(Self::CLOSING_BRACKET) => create_token(TokenKind::Close, Self::CLOSING_BRACKET.len_utf8()),
            Some(c) => {
                match c {
                    c if Self::is_identifier_char_first(c) => {
                        let len: usize = [c].into_iter().chain(chars).take_while(|&c| Self::is_identifier_char_body(c)).map(char::len_utf8).sum();
                        create_token(TokenKind::Identifier(&self.input[self.offset..self.offset + len]), len)
                    }
                    c if c.is_whitespace() => {
                        let whitespace_len: usize = [c].into_iter().chain(chars).take_while(|&c| c.is_whitespace()).map(char::len_utf8).sum();
                        create_token(TokenKind::Whitespace, whitespace_len)
                    }
                    c if c.is_digit(10) => {
                        let len: usize = [c].into_iter().chain(chars).take_while(|&c| c.is_digit(10) || c == '.').map(char::len_utf8).sum();
                        create_token(TokenKind::Number(&self.input[self.offset..self.offset + len]), len)
                    }
                    Self::PLUS => create_token(TokenKind::Plus, Self::PLUS.len_utf8()),
                    c => create_token(TokenKind::UnknownChar(c), c.len_utf8()),
                }
            },
            None => return None,
        };

        self.offset += token.span.len();
        Some(token)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    pub fn test_trim() {
        let input = "  hello world  ";
        let tokenizer = Tokenizer::new(input);
        assert_eq!(tokenizer.input, "hello world");
        assert_eq!(tokenizer.offset, 2);
    }

    #[test]
    pub fn test_tokenizer() {
        let input = "(hello \t world 2)";
        let mut tokenizer = Tokenizer::new(input);
        assert_eq!(tokenizer.next(), Some(Token {
            span: 0..1,
            kind: TokenKind::Open,
        }));
        assert_eq!(tokenizer.next(), Some(Token {
            span: 1..6,
            kind: TokenKind::Identifier("hello"),
        }));
        assert_eq!(tokenizer.next(), Some(Token {
            span: 6..9,
            kind: TokenKind::Whitespace,
        }));
        assert_eq!(tokenizer.next(), Some(Token {
            span: 9..14,
            kind: TokenKind::Identifier("world"),
        }));
        assert_eq!(tokenizer.next(), Some(Token {
            span: 14..15,
            kind: TokenKind::Whitespace,
        }));
        assert_eq!(tokenizer.next(), Some(Token {
            span: 15..16,
            kind: TokenKind::Number("2"),
        }));
        assert_eq!(tokenizer.next(), Some(Token {
            span: 16..17,
            kind: TokenKind::Close,
        }));
        assert_eq!(tokenizer.next(), None);
    }
}
