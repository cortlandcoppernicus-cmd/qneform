// src/ast.rs

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    pub decls: Vec<TopLevelDecl>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TopLevelDecl {
    QBitDecl { name: String },
    Measure { operand: String },
    Let { name: String, value: String },
    QuantumBlock(QuantumBlock),
    ClassicalBlock(ClassicalBlock),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuantumBlock {
    pub stmts: Vec<TopLevelDecl>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassicalBlock {
    pub stmts: Vec<TopLevelDecl>,
}
