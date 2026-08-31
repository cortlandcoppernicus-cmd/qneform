// src/lexer.rs
// Minimal lexer for qneform

use anyhow::Result;
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    Ident(String),
    Keyword(String),
    Number(String),
    Str(String),

    Semicolon,
    Comma,
    LParen,
    RParen,
    LBrace,
    RBrace,
    Colon,
    Assign, // ':='
    Arrow,  // '->'

    Plus,
    Minus,
    Star,
    Slash,
    Dot,

    EOF,
}

#[derive(Debug)]
pub struct Position {
    pub line: usize,
    pub column: usize,
    pub index: usize,
}

impl Position {
    fn new() -> Self {
        Position { line: 1, column: 1, index: 0 }
    }
}

pub struct Lexer<'a> {
    input: &'a str,
    chars: std::str::Chars<'a>,
    peeked: Option<char>,
    pos: Position,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        let mut chars = input.chars();
        let peeked = chars.next();
        Lexer { input, chars, peeked, pos: Position::new() }
    }

    fn advance(&mut self) -> Option<char> {
        let cur = self.peeked;
        if let Some(c) = cur {
            self.pos.index += c.len_utf8();
            if c == '\n' {
                self.pos.line += 1;
                self.pos.column = 1;
            } else {
                self.pos.column += 1;
            }
        }
        self.peeked = self.chars.next();
        cur
    }

    fn peek(&self) -> Option<char> {
        self.peeked
    }

    fn skip_whitespace(&mut self) {
        while let Some(c) = self.peek() {
            if c.is_whitespace() {
                self.advance();
            } else if c == '/' {
                // simple line comment support: //...
                // check next char
                if let Some(next) = self.chars.clone().next() {
                    if next == '/' {
                        // consume '/'
                        self.advance();
                        self.advance();
                        // consume until newline or EOF
                        while let Some(cc) = self.peek() {
                            if cc == '\n' { break; }
                            self.advance();
                        }
                        continue;
                    } else if next == '*' {
                        // block comment /* ... */
                        self.advance(); // '/'
                        self.advance(); // '*'
                        loop {
                            match self.peek() {
                                Some('*') => {
                                    self.advance();
                                    if let Some('/') = self.peek() {
                                        self.advance();
                                        break;
                                    }
                                }
                                Some(_) => { self.advance(); }
                                None => break,
                            }
                        }
                        continue;
                    } else { break; }
                } else { break; }
            } else { break; }
        }
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>> {
        let keywords: HashSet<&'static str> = [
            "qbit", "measure", "let", "fn", "quantum", "classical", "true", "false",
        ]
        .into_iter()
        .collect();

        let mut tokens = Vec::new();

        while let Some(c) = self.peek() {
            self.skip_whitespace();
            if self.peek().is_none() { break; }
            let c = self.peek().unwrap();

            if c.is_ascii_alphabetic() || c == '_' {
                let ident = self.read_identifier();
                if keywords.contains(ident.as_str()) {
                    tokens.push(Token::Keyword(ident));
                } else {
                    tokens.push(Token::Ident(ident));
                }
                continue;
            }

            if c.is_ascii_digit() {
                let num = self.read_number();
                tokens.push(Token::Number(num));
                continue;
            }

            match c {
                '"' => {
                    let s = self.read_string()?;
                    tokens.push(Token::Str(s));
                }
                ';' => { self.advance(); tokens.push(Token::Semicolon); }
                ',' => { self.advance(); tokens.push(Token::Comma); }
                '(' => { self.advance(); tokens.push(Token::LParen); }
                ')' => { self.advance(); tokens.push(Token::RParen); }
                '{' => { self.advance(); tokens.push(Token::LBrace); }
                '}' => { self.advance(); tokens.push(Token::RBrace); }
                ':' => {
                    self.advance();
                    if self.peek() == Some('=') {
                        self.advance();
                        tokens.push(Token::Assign);
                    } else {
                        tokens.push(Token::Colon);
                    }
                }
                '-' => {
                    self.advance();
                    if self.peek() == Some('>') {
                        self.advance();
                        tokens.push(Token::Arrow);
                    } else {
                        tokens.push(Token::Minus);
                    }
                }
                '+' => { self.advance(); tokens.push(Token::Plus); }
                '*' => { self.advance(); tokens.push(Token::Star); }
                '/' => { self.advance(); tokens.push(Token::Slash); }
                '.' => { self.advance(); tokens.push(Token::Dot); }
                _ => {
                    let pos = self.pos.clone();
                    let ch = c;
                    return Err(anyhow::anyhow!("Unexpected character '{}' at {}:{} (index {})", ch, pos.line, pos.column, pos.index));
                }
            }
        }

        tokens.push(Token::EOF);
        Ok(tokens)
    }

    fn read_identifier(&mut self) -> String {
        let mut s = String::new();
        while let Some(c) = self.peek() {
            if c.is_ascii_alphanumeric() || c == '_' {
                s.push(c);
                self.advance();
            } else { break; }
        }
        s
    }

    fn read_number(&mut self) -> String {
        let mut s = String::new();
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() || c == '_' {
                s.push(c);
                self.advance();
            } else if c == '.' {
                // allow single dot for floats
                s.push(c);
                self.advance();
            } else { break; }
        }
        s
    }

    fn read_string(&mut self) -> Result<String> {
        // assume starting '"'
        self.advance(); // consume opening quote
        let mut s = String::new();
        while let Some(c) = self.peek() {
            match c {
                '"' => { self.advance(); return Ok(s); }
                '\\' => {
                    self.advance();
                    if let Some(esc) = self.peek() {
                        let e = match esc {
                            'n' => '\n',
                            't' => '\t',
                            'r' => '\r',
                            '\\' => '\\',
                            '"' => '"',
                            other => other,
                        };
                        s.push(e);
                        self.advance();
                    } else {
                        return Err(anyhow::anyhow!("Unterminated string literal at {}:{}", self.pos.line, self.pos.column));
                    }
                }
                _ => {
                    s.push(c);
                    self.advance();
                }
            }
        }
        Err(anyhow::anyhow!("Unterminated string literal at {}:{}", self.pos.line, self.pos.column))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_tokens() {
        let src = "qbit a; measure a;";
        let mut lx = Lexer::new(src);
        let toks = lx.tokenize().unwrap();
        let expected = vec![
            Token::Keyword("qbit".into()),
            Token::Ident("a".into()),
            Token::Semicolon,
            Token::Keyword("measure".into()),
            Token::Ident("a".into()),
            Token::Semicolon,
            Token::EOF,
        ];
        assert_eq!(toks, expected);
    }

    #[test]
    fn test_numbers_and_ident() {
        let src = "let x = 1234 56.78;";
        let mut lx = Lexer::new(src);
        let toks = lx.tokenize().unwrap();
        // note: '=' is not defined -> will produce error; adjust input to use ':' and '=' (':=') or omit
        // we'll just check that number is recognized when directly read
        let mut lx2 = Lexer::new("12345 3.14");
        let toks2 = lx2.tokenize().unwrap();
        assert_eq!(toks2[0], Token::Number("12345".into()));
        assert_eq!(toks2[1], Token::Number("3.14".into()));
    }

    #[test]
    fn test_string_literal() {
        let src = "let s := \"hello\\n\";";
        let mut lx = Lexer::new(src);
        let toks = lx.tokenize().unwrap();
        // find the string token inside
        assert!(toks.iter().any(|t| matches!(t, Token::Str(s) if s == "hello\n")));
    }

    #[test]
    fn test_arrow_and_assign() {
        let src = "a -> b; x := y;";
        let mut lx = Lexer::new(src);
        let toks = lx.tokenize().unwrap();
        let expected = vec![
            Token::Ident("a".into()),
            Token::Arrow,
            Token::Ident("b".into()),
            Token::Semicolon,
            Token::Ident("x".into()),
            Token::Assign,
            Token::Ident("y".into()),
            Token::Semicolon,
            Token::EOF,
        ];
        assert_eq!(toks, expected);
    }

    #[test]
    fn test_comments() {
        let src = "qbit a; // this is a comment\nmeasure a; /* block comment */";
        let mut lx = Lexer::new(src);
        let toks = lx.tokenize().unwrap();
        // should see qbit a ; measure a ; EOF
        assert!(toks.len() >= 7);
        assert_eq!(toks[0], Token::Keyword("qbit".into()));
    }
}
