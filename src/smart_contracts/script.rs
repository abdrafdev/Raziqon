use anyhow::{Result, anyhow};
use std::collections::HashMap;
use serde::{Serialize, Deserialize};

#[allow(dead_code)]

use crate::smart_contracts::vm::Value;

/// Simple scripting language for smart contracts
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ScriptToken {
    // Keywords
    Contract,
    Function,
    If,
    Else,
    While,
    For,
    Return,
    Let,
    Const,
    True,
    False,
    
    // Operators
    Plus,      // +
    Minus,     // -
    Multiply,  // *
    Divide,    // /
    Modulo,    // %
    Equal,     // ==
    NotEqual,  // !=
    LessThan,  // <
    LessEqual, // <=
    GreaterThan, // >
    GreaterEqual, // >=
    And,       // &&
    Or,        // ||
    Not,       // !
    Assign,    // =
    
    // Delimiters
    LeftParen,    // (
    RightParen,   // )
    LeftBrace,    // {
    RightBrace,   // }
    LeftBracket,  // [
    RightBracket, // ]
    Semicolon,    // ;
    Comma,        // ,
    Colon,        // :
    
    // Literals
    Identifier(String),
    Integer(i64),
    String(String),
    Address(String),
    
    // Special
    Newline,
    Eof,
}

/// AST node types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AstNode {
    // Expressions
    Literal(Value),
    Identifier(String),
    BinaryOp {
        left: Box<AstNode>,
        operator: BinaryOperator,
        right: Box<AstNode>,
    },
    UnaryOp {
        operator: UnaryOperator,
        operand: Box<AstNode>,
    },
    FunctionCall {
        name: String,
        arguments: Vec<AstNode>,
    },
    
    // Statements
    VariableDeclaration {
        name: String,
        value: Option<Box<AstNode>>,
        is_const: bool,
    },
    Assignment {
        name: String,
        value: Box<AstNode>,
    },
    IfStatement {
        condition: Box<AstNode>,
        then_branch: Box<AstNode>,
        else_branch: Option<Box<AstNode>>,
    },
    WhileStatement {
        condition: Box<AstNode>,
        body: Box<AstNode>,
    },
    ForStatement {
        init: Option<Box<AstNode>>,
        condition: Option<Box<AstNode>>,
        increment: Option<Box<AstNode>>,
        body: Box<AstNode>,
    },
    ReturnStatement {
        value: Option<Box<AstNode>>,
    },
    Block {
        statements: Vec<AstNode>,
    },
    
    // Contract specific
    ContractDefinition {
        name: String,
        functions: Vec<AstNode>,
    },
    FunctionDefinition {
        name: String,
        parameters: Vec<String>,
        body: Box<AstNode>,
    },
}

/// Binary operators
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum BinaryOperator {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}

/// Unary operators
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum UnaryOperator {
    Not,
    Neg,
}

/// Script engine for parsing and compiling contracts
pub struct ScriptEngine {
    pub tokens: Vec<ScriptToken>,
    pub current: usize,
    pub variables: HashMap<String, Value>,
    pub functions: HashMap<String, AstNode>,
}

/// Script parsing errors
#[derive(Debug)]
pub enum ScriptError {
    UnexpectedToken(String),
    ExpectedToken(String),
    UndefinedVariable(String),
    UndefinedFunction(String),
    TypeMismatch { expected: String, actual: String },
    ParseError(String),
}

impl std::fmt::Display for ScriptError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ScriptError::UnexpectedToken(token) => write!(f, "Unexpected token: {}", token),
            ScriptError::ExpectedToken(token) => write!(f, "Expected token: {}", token),
            ScriptError::UndefinedVariable(var) => write!(f, "Undefined variable: {}", var),
            ScriptError::UndefinedFunction(func) => write!(f, "Undefined function: {}", func),
            ScriptError::TypeMismatch { expected, actual } => {
                write!(f, "Type mismatch: expected {}, got {}", expected, actual)
            }
            ScriptError::ParseError(msg) => write!(f, "Parse error: {}", msg),
        }
    }
}

impl std::error::Error for ScriptError {}

impl ScriptEngine {
    pub fn new() -> Self {
        Self {
            tokens: Vec::new(),
            current: 0,
            variables: HashMap::new(),
            functions: HashMap::new(),
        }
    }

    /// Tokenize source code
    pub fn tokenize(&mut self, source: &str) -> Result<Vec<ScriptToken>> {
        let mut tokens = Vec::new();
        let mut chars = source.chars().peekable();
        
        while let Some(ch) = chars.next() {
            match ch {
                // Whitespace
                ' ' | '\t' => continue,
                '\n' => tokens.push(ScriptToken::Newline),
                
                // Single character tokens
                '(' => tokens.push(ScriptToken::LeftParen),
                ')' => tokens.push(ScriptToken::RightParen),
                '{' => tokens.push(ScriptToken::LeftBrace),
                '}' => tokens.push(ScriptToken::RightBrace),
                '[' => tokens.push(ScriptToken::LeftBracket),
                ']' => tokens.push(ScriptToken::RightBracket),
                ';' => tokens.push(ScriptToken::Semicolon),
                ',' => tokens.push(ScriptToken::Comma),
                ':' => tokens.push(ScriptToken::Colon),
                
                // Operators
                '+' => tokens.push(ScriptToken::Plus),
                '-' => tokens.push(ScriptToken::Minus),
                '*' => tokens.push(ScriptToken::Multiply),
                '/' => tokens.push(ScriptToken::Divide),
                '%' => tokens.push(ScriptToken::Modulo),
                '!' => {
                    if chars.peek() == Some(&'=') {
                        chars.next();
                        tokens.push(ScriptToken::NotEqual);
                    } else {
                        tokens.push(ScriptToken::Not);
                    }
                }
                '=' => {
                    if chars.peek() == Some(&'=') {
                        chars.next();
                        tokens.push(ScriptToken::Equal);
                    } else {
                        tokens.push(ScriptToken::Assign);
                    }
                }
                '<' => {
                    if chars.peek() == Some(&'=') {
                        chars.next();
                        tokens.push(ScriptToken::LessEqual);
                    } else {
                        tokens.push(ScriptToken::LessThan);
                    }
                }
                '>' => {
                    if chars.peek() == Some(&'=') {
                        chars.next();
                        tokens.push(ScriptToken::GreaterEqual);
                    } else {
                        tokens.push(ScriptToken::GreaterThan);
                    }
                }
                '&' => {
                    if chars.peek() == Some(&'&') {
                        chars.next();
                        tokens.push(ScriptToken::And);
                    } else {
                        return Err(anyhow!("Unexpected character: {}", ch));
                    }
                }
                '|' => {
                    if chars.peek() == Some(&'|') {
                        chars.next();
                        tokens.push(ScriptToken::Or);
                    } else {
                        return Err(anyhow!("Unexpected character: {}", ch));
                    }
                }
                
                // String literals
                '"' => {
                    let mut string = String::new();
                    while let Some(ch) = chars.next() {
                        if ch == '"' {
                            break;
                        }
                        string.push(ch);
                    }
                    tokens.push(ScriptToken::String(string));
                }
                
                // Identifiers and keywords
                c if c.is_alphabetic() || c == '_' => {
                    let mut identifier = String::new();
                    identifier.push(c);
                    
                    while let Some(&ch) = chars.peek() {
                        if ch.is_alphanumeric() || ch == '_' {
                            identifier.push(chars.next().unwrap());
                        } else {
                            break;
                        }
                    }
                    
                    let token = match identifier.as_str() {
                        "contract" => ScriptToken::Contract,
                        "function" => ScriptToken::Function,
                        "if" => ScriptToken::If,
                        "else" => ScriptToken::Else,
                        "while" => ScriptToken::While,
                        "for" => ScriptToken::For,
                        "return" => ScriptToken::Return,
                        "let" => ScriptToken::Let,
                        "const" => ScriptToken::Const,
                        "true" => ScriptToken::True,
                        "false" => ScriptToken::False,
                        _ => ScriptToken::Identifier(identifier),
                    };
                    tokens.push(token);
                }
                
                // Numbers
                c if c.is_numeric() => {
                    let mut number = String::new();
                    number.push(c);
                    
                    while let Some(&ch) = chars.peek() {
                        if ch.is_numeric() {
                            number.push(chars.next().unwrap());
                        } else {
                            break;
                        }
                    }
                    
                    let num = number.parse::<i64>()
                        .map_err(|_| anyhow!("Invalid number: {}", number))?;
                    tokens.push(ScriptToken::Integer(num));
                }
                
                _ => return Err(anyhow!("Unexpected character: {}", ch)),
            }
        }
        
        tokens.push(ScriptToken::Eof);
        Ok(tokens)
    }

    /// Parse tokens into AST
    pub fn parse(&mut self, tokens: Vec<ScriptToken>) -> Result<AstNode> {
        self.tokens = tokens;
        self.current = 0;
        self.parse_contract()
    }

    fn parse_contract(&mut self) -> Result<AstNode> {
        self.expect_token(ScriptToken::Contract)?;
        let name = self.expect_identifier()?;
        self.expect_token(ScriptToken::LeftBrace)?;
        
        let mut functions = Vec::new();
        while !self.is_at_end() && !self.check(&ScriptToken::RightBrace) {
            functions.push(self.parse_function()?);
        }
        
        self.expect_token(ScriptToken::RightBrace)?;
        
        Ok(AstNode::ContractDefinition { name, functions })
    }

    fn parse_function(&mut self) -> Result<AstNode> {
        self.expect_token(ScriptToken::Function)?;
        let name = self.expect_identifier()?;
        self.expect_token(ScriptToken::LeftParen)?;
        
        let mut parameters = Vec::new();
        if !self.check(&ScriptToken::RightParen) {
            loop {
                parameters.push(self.expect_identifier()?);
                if !self.check(&ScriptToken::Comma) {
                    break;
                }
                self.advance();
            }
        }
        
        self.expect_token(ScriptToken::RightParen)?;
        self.expect_token(ScriptToken::LeftBrace)?;
        
        let body = self.parse_block()?;
        
        self.expect_token(ScriptToken::RightBrace)?;
        
        Ok(AstNode::FunctionDefinition {
            name,
            parameters,
            body: Box::new(body),
        })
    }

    fn parse_block(&mut self) -> Result<AstNode> {
        let mut statements = Vec::new();
        
        while !self.is_at_end() && !self.check(&ScriptToken::RightBrace) {
            statements.push(self.parse_statement()?);
        }
        
        Ok(AstNode::Block { statements })
    }

    fn parse_statement(&mut self) -> Result<AstNode> {
        if self.check(&ScriptToken::Let) || self.check(&ScriptToken::Const) {
            self.parse_variable_declaration()
        } else if self.check(&ScriptToken::If) {
            self.parse_if_statement()
        } else if self.check(&ScriptToken::While) {
            self.parse_while_statement()
        } else if self.check(&ScriptToken::For) {
            self.parse_for_statement()
        } else if self.check(&ScriptToken::Return) {
            self.parse_return_statement()
        } else if self.check(&ScriptToken::LeftBrace) {
            self.advance();
            let block = self.parse_block()?;
            self.expect_token(ScriptToken::RightBrace)?;
            Ok(block)
        } else {
            self.parse_expression_statement()
        }
    }

    fn parse_variable_declaration(&mut self) -> Result<AstNode> {
        let is_const = self.check(&ScriptToken::Const);
        self.advance(); // consume let/const
        
        let name = self.expect_identifier()?;
        let value = if self.check(&ScriptToken::Assign) {
            self.advance(); // consume =
            Some(Box::new(self.parse_expression()?))
        } else {
            None
        };
        
        self.expect_token(ScriptToken::Semicolon)?;
        
        Ok(AstNode::VariableDeclaration { name, value, is_const })
    }

    fn parse_if_statement(&mut self) -> Result<AstNode> {
        self.expect_token(ScriptToken::If)?;
        self.expect_token(ScriptToken::LeftParen)?;
        let condition = Box::new(self.parse_expression()?);
        self.expect_token(ScriptToken::RightParen)?;
        
        let then_branch = Box::new(self.parse_statement()?);
        let else_branch = if self.check(&ScriptToken::Else) {
            self.advance();
            Some(Box::new(self.parse_statement()?))
        } else {
            None
        };
        
        Ok(AstNode::IfStatement {
            condition,
            then_branch,
            else_branch,
        })
    }

    fn parse_while_statement(&mut self) -> Result<AstNode> {
        self.expect_token(ScriptToken::While)?;
        self.expect_token(ScriptToken::LeftParen)?;
        let condition = Box::new(self.parse_expression()?);
        self.expect_token(ScriptToken::RightParen)?;
        let body = Box::new(self.parse_statement()?);
        
        Ok(AstNode::WhileStatement { condition, body })
    }

    fn parse_for_statement(&mut self) -> Result<AstNode> {
        self.expect_token(ScriptToken::For)?;
        self.expect_token(ScriptToken::LeftParen)?;
        
        let init = if !self.check(&ScriptToken::Semicolon) {
            Some(Box::new(self.parse_statement()?))
        } else {
            None
        };
        
        let condition = if !self.check(&ScriptToken::Semicolon) {
            Some(Box::new(self.parse_expression()?))
        } else {
            None
        };
        
        self.expect_token(ScriptToken::Semicolon)?;
        
        let increment = if !self.check(&ScriptToken::RightParen) {
            Some(Box::new(self.parse_expression()?))
        } else {
            None
        };
        
        self.expect_token(ScriptToken::RightParen)?;
        let body = Box::new(self.parse_statement()?);
        
        Ok(AstNode::ForStatement {
            init,
            condition,
            increment,
            body,
        })
    }

    fn parse_return_statement(&mut self) -> Result<AstNode> {
        self.expect_token(ScriptToken::Return)?;
        let value = if !self.check(&ScriptToken::Semicolon) {
            Some(Box::new(self.parse_expression()?))
        } else {
            None
        };
        self.expect_token(ScriptToken::Semicolon)?;
        
        Ok(AstNode::ReturnStatement { value })
    }

    fn parse_expression_statement(&mut self) -> Result<AstNode> {
        let expr = self.parse_expression()?;
        self.expect_token(ScriptToken::Semicolon)?;
        Ok(expr)
    }

    fn parse_expression(&mut self) -> Result<AstNode> {
        self.parse_assignment()
    }

    fn parse_assignment(&mut self) -> Result<AstNode> {
        let expr = self.parse_or()?;
        
        if self.check(&ScriptToken::Assign) {
            self.advance();
            let value = self.parse_assignment()?;
            if let AstNode::Identifier(name) = expr {
                return Ok(AstNode::Assignment { name, value: Box::new(value) });
            } else {
                return Err(anyhow!("Invalid assignment target"));
            }
        }
        
        Ok(expr)
    }

    fn parse_or(&mut self) -> Result<AstNode> {
        let mut expr = self.parse_and()?;
        
        while self.check(&ScriptToken::Or) {
            self.advance();
            let right = self.parse_and()?;
            expr = AstNode::BinaryOp {
                left: Box::new(expr),
                operator: BinaryOperator::Or,
                right: Box::new(right),
            };
        }
        
        Ok(expr)
    }

    fn parse_and(&mut self) -> Result<AstNode> {
        let mut expr = self.parse_equality()?;
        
        while self.check(&ScriptToken::And) {
            self.advance();
            let right = self.parse_equality()?;
            expr = AstNode::BinaryOp {
                left: Box::new(expr),
                operator: BinaryOperator::And,
                right: Box::new(right),
            };
        }
        
        Ok(expr)
    }

    fn parse_equality(&mut self) -> Result<AstNode> {
        let mut expr = self.parse_comparison()?;
        
        while self.check(&ScriptToken::Equal) || self.check(&ScriptToken::NotEqual) {
            let operator = if self.check(&ScriptToken::Equal) {
                self.advance();
                BinaryOperator::Eq
            } else {
                self.advance();
                BinaryOperator::Ne
            };
            
            let right = self.parse_comparison()?;
            expr = AstNode::BinaryOp {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        
        Ok(expr)
    }

    fn parse_comparison(&mut self) -> Result<AstNode> {
        let mut expr = self.parse_term()?;
        
        while self.check(&ScriptToken::GreaterThan) || 
              self.check(&ScriptToken::GreaterEqual) ||
              self.check(&ScriptToken::LessThan) ||
              self.check(&ScriptToken::LessEqual) {
            let operator = if self.check(&ScriptToken::GreaterThan) {
                self.advance();
                BinaryOperator::Gt
            } else if self.check(&ScriptToken::GreaterEqual) {
                self.advance();
                BinaryOperator::Ge
            } else if self.check(&ScriptToken::LessThan) {
                self.advance();
                BinaryOperator::Lt
            } else {
                self.advance();
                BinaryOperator::Le
            };
            
            let right = self.parse_term()?;
            expr = AstNode::BinaryOp {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        
        Ok(expr)
    }

    fn parse_term(&mut self) -> Result<AstNode> {
        let mut expr = self.parse_factor()?;
        
        while self.check(&ScriptToken::Plus) || self.check(&ScriptToken::Minus) {
            let operator = if self.check(&ScriptToken::Plus) {
                self.advance();
                BinaryOperator::Add
            } else {
                self.advance();
                BinaryOperator::Sub
            };
            
            let right = self.parse_factor()?;
            expr = AstNode::BinaryOp {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        
        Ok(expr)
    }

    fn parse_factor(&mut self) -> Result<AstNode> {
        let mut expr = self.parse_unary()?;
        
        while self.check(&ScriptToken::Multiply) || 
              self.check(&ScriptToken::Divide) ||
              self.check(&ScriptToken::Modulo) {
            let operator = if self.check(&ScriptToken::Multiply) {
                self.advance();
                BinaryOperator::Mul
            } else if self.check(&ScriptToken::Divide) {
                self.advance();
                BinaryOperator::Div
            } else {
                self.advance();
                BinaryOperator::Mod
            };
            
            let right = self.parse_unary()?;
            expr = AstNode::BinaryOp {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        
        Ok(expr)
    }

    fn parse_unary(&mut self) -> Result<AstNode> {
        if self.check(&ScriptToken::Not) || self.check(&ScriptToken::Minus) {
            let operator = if self.check(&ScriptToken::Not) {
                self.advance();
                UnaryOperator::Not
            } else {
                self.advance();
                UnaryOperator::Neg
            };
            
            let operand = self.parse_unary()?;
            return Ok(AstNode::UnaryOp {
                operator,
                operand: Box::new(operand),
            });
        }
        
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<AstNode> {
        if self.check(&ScriptToken::True) {
            self.advance();
            return Ok(AstNode::Literal(Value::Boolean(true)));
        }
        
        if self.check(&ScriptToken::False) {
            self.advance();
            return Ok(AstNode::Literal(Value::Boolean(false)));
        }
        
        if let Some(ScriptToken::Integer(n)) = self.peek() {
            let value = *n;
            self.advance();
            return Ok(AstNode::Literal(Value::Integer(value)));
        }
        
        if let Some(ScriptToken::String(s)) = self.peek() {
            let value = s.clone();
            self.advance();
            return Ok(AstNode::Literal(Value::String(value)));
        }
        
        if let Some(ScriptToken::Address(addr)) = self.peek() {
            let value = addr.clone();
            self.advance();
            return Ok(AstNode::Literal(Value::Address(value)));
        }
        
        if let Some(ScriptToken::Identifier(name)) = self.peek() {
            let name_value = name.clone();
            self.advance();
            
            if self.check(&ScriptToken::LeftParen) {
                // Function call
                self.advance();
                let mut arguments = Vec::new();
                
                if !self.check(&ScriptToken::RightParen) {
                    loop {
                        arguments.push(self.parse_expression()?);
                        if !self.check(&ScriptToken::Comma) {
                            break;
                        }
                        self.advance();
                    }
                }
                
                self.expect_token(ScriptToken::RightParen)?;
                return Ok(AstNode::FunctionCall { name: name_value, arguments });
            } else {
                // Variable reference
                return Ok(AstNode::Identifier(name_value));
            }
        }
        
        if self.check(&ScriptToken::LeftParen) {
            self.advance();
            let expr = self.parse_expression()?;
            self.expect_token(ScriptToken::RightParen)?;
            return Ok(expr);
        }
        
        Err(anyhow!("Expected expression"))
    }

    // Helper methods
    fn is_at_end(&self) -> bool {
        self.current >= self.tokens.len() || self.check(&ScriptToken::Eof)
    }

    fn check(&self, token: &ScriptToken) -> bool {
        if self.is_at_end() {
            false
        } else {
            self.peek() == Some(token)
        }
    }

    fn advance(&mut self) -> &ScriptToken {
        if !self.is_at_end() {
            self.current += 1;
        }
        self.previous()
    }

    fn peek(&self) -> Option<&ScriptToken> {
        if self.current < self.tokens.len() {
            Some(&self.tokens[self.current])
        } else {
            None
        }
    }

    fn previous(&self) -> &ScriptToken {
        &self.tokens[self.current - 1]
    }

    fn expect_token(&mut self, expected: ScriptToken) -> Result<()> {
        if self.check(&expected) {
            self.advance();
            Ok(())
        } else {
            Err(anyhow!("Expected {:?}, got {:?}", expected, self.peek()))
        }
    }

    fn expect_identifier(&mut self) -> Result<String> {
        if let Some(ScriptToken::Identifier(name)) = self.peek() {
            let name = name.clone();
            self.advance();
            Ok(name)
        } else {
            Err(anyhow!("Expected identifier"))
        }
    }
}

impl Default for ScriptEngine {
    fn default() -> Self {
        Self::new()
    }
}
