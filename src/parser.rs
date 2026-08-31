// src/parser.rs

use anyhow::{anyhow, Result};
use crate::lexer::Token;
use crate::ast::{Program, TopLevelDecl, QuantumBlock, ClassicalBlock};

pub struct Parser {
    tokens: Vec<Token>,
    idx: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser { tokens, idx: 0 }
    }

    fn peek(&self) -> &Token {
        self.tokens.get(self.idx).unwrap_or(&Token::EOF)
    }

    fn advance(&mut self) -> &Token {
        let t = self.peek();
        if self.idx < self.tokens.len() { self.idx += 1; }
        t
    }

    fn expect_ident(&mut self) -> Result<String> {
        match self.advance() {
            Token::Ident(s) => Ok(s.clone()),
            other => Err(anyhow!("Expected identifier, found {:?}", other)),
        }
    }

    fn expect_semicolon(&mut self) -> Result<()> {
        match self.advance() {
            Token::Semicolon => Ok(()),
            other => Err(anyhow!("Expected ';', found {:?}", other)),
        }
    }

    fn expect_lbrace(&mut self) -> Result<()> {
        match self.advance() {
            Token::LBrace => Ok(()),
            other => Err(anyhow!("Expected '{{', found {:?}", other)),
        }
    }

    fn expect_rbrace(&mut self) -> Result<()> {
        match self.advance() {
            Token::RBrace => Ok(()),
            other => Err(anyhow!("Expected '}}', found {:?}", other)),
        }
    }

    fn consume_keyword(&mut self, kw: &str) -> Result<()> {
        match self.advance() {
            Token::Keyword(s) if s == kw => Ok(()),
            other => Err(anyhow!("Expected keyword '{}', found {:?}", kw, other)),
        }
    }

    pub fn parse(&mut self) -> Result<Program> {
        let mut decls = Vec::new();
        loop {
            match self.peek() {
                Token::EOF => break,
                Token::Keyword(k) if k == "qbit" => {
                    self.advance(); // consume qbit
                    let name = self.expect_ident()?;
                    self.expect_semicolon()?;
                    decls.push(TopLevelDecl::QBitDecl { name });
                }
                Token::Keyword(k) if k == "measure" => {
                    self.advance();
                    let operand = self.expect_ident()?;
                    self.expect_semicolon()?;
                    decls.push(TopLevelDecl::Measure { operand });
                }
                Token::Keyword(k) if k == "let" => {
                    self.advance();
                    let name = self.expect_ident()?;
                    // expect Assign ':='
                    match self.advance() {
                        Token::Assign => {
                            // accept Ident | Number | Str as value
                            let value = match self.advance() {
                                Token::Ident(s) => s.clone(),
                                Token::Number(s) => s.clone(),
                                Token::Str(s) => s.clone(),
                                other => return Err(anyhow!("Expected literal or ident after ':=', found {:?}", other)),
                            };
                            self.expect_semicolon()?;
                            decls.push(TopLevelDecl::Let { name, value });
                        }
                        other => return Err(anyhow!("Expected ':=' after let name, found {:?}", other)),
                    }
                }
                Token::Keyword(k) if k == "quantum" => {
                    self.advance();
                    self.expect_lbrace()?;
                    let mut stmts = Vec::new();
                    while let Token::RBrace = self.peek() {
                        // if next is RBrace, break
                        break;
                    }
                    while let token = self.peek() {
                        match token {
                            Token::RBrace => { break; }
                            Token::EOF => return Err(anyhow!("Unterminated quantum block")),
                            _ => {
                                // parse inner top-level decls similarly but not allowing nested blocks for simplicity
                                let decl = self.parse_inner_decl()?;
                                stmts.push(decl);
                            }
                        }
                    }
                    self.expect_rbrace()?;
                    decls.push(TopLevelDecl::QuantumBlock(QuantumBlock { stmts }));
                }
                Token::Keyword(k) if k == "classical" => {
                    self.advance();
                    self.expect_lbrace()?;
                    let mut stmts = Vec::new();
                    while let token = self.peek() {
                        match token {
                            Token::RBrace => { break; }
                            Token::EOF => return Err(anyhow!("Unterminated classical block")),
                            _ => {
                                let decl = self.parse_inner_decl()?;
                                stmts.push(decl);
                            }
                        }
                    }
                    self.expect_rbrace()?;
                    decls.push(TopLevelDecl::ClassicalBlock(ClassicalBlock { stmts }));
                }
                other => {
                    return Err(anyhow!("Unexpected token at top level: {:?}", other));
                }
            }
        }

        Ok(Program { decls })
    }

    fn parse_inner_decl(&mut self) -> Result<TopLevelDecl> {
        match self.peek() {
            Token::Keyword(k) if k == "qbit" => {
                self.advance();
                let name = self.expect_ident()?;
                self.expect_semicolon()?;
                Ok(TopLevelDecl::QBitDecl { name })
            }
            Token::Keyword(k) if k == "measure" => {
                self.advance();
                let operand = self.expect_ident()?;
                self.expect_semicolon()?;
                Ok(TopLevelDecl::Measure { operand })
            }
            Token::Keyword(k) if k == "let" => {
                self.advance();
                let name = self.expect_ident()?;
                match self.advance() {
                    Token::Assign => {
                        let value = match self.advance() {
                            Token::Ident(s) => s.clone(),
                            Token::Number(s) => s.clone(),
                            Token::Str(s) => s.clone(),
                            other => return Err(anyhow!("Expected literal or ident after ':=', found {:?}", other)),
                        };
                        self.expect_semicolon()?;
                        Ok(TopLevelDecl::Let { name, value })
                    }
                    other => Err(anyhow!("Expected ':=' after let name, found {:?}", other)),
                }
            }
            other => Err(anyhow!("Unexpected token inside block: {:?}", other)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;
    use crate::ast::{Program, TopLevelDecl, QuantumBlock, ClassicalBlock};

    #[test]
    fn test_parse_simple_program() {
        let src = "qbit a; measure a;";
        let mut lx = Lexer::new(src);
        let toks = lx.tokenize().unwrap();
        let mut p = Parser::new(toks);
        let program = p.parse().unwrap();
        let expected = Program { decls: vec![
            TopLevelDecl::QBitDecl { name: "a".into() },
            TopLevelDecl::Measure { operand: "a".into() },
        ]};
        assert_eq!(program, expected);
    }

    #[test]
    fn test_parse_blocks_and_let() {
        let src = "quantum { qbit q1; let x := 42; } classical { let c := \"ok\"; }";
        let mut lx = Lexer::new(src);
        let toks = lx.tokenize().unwrap();
        let mut p = Parser::new(toks);
        let program = p.parse().unwrap();

        let expected = Program { decls: vec![
            TopLevelDecl::QuantumBlock(QuantumBlock { stmts: vec![
                TopLevelDecl::QBitDecl { name: "q1".into() },
                TopLevelDecl::Let { name: "x".into(), value: "42".into() },
            ]}),
            TopLevelDecl::ClassicalBlock(ClassicalBlock { stmts: vec![
                TopLevelDecl::Let { name: "c".into(), value: "ok".into() },
            ]}),
        ]};

        assert_eq!(program, expected);
    }
}
