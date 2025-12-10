use std::error::Error;
use std::fmt::Display;
use std::iter::Peekable;
use std::slice::Iter;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    Open,
    Close,
    Symbol(String),
}

impl Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Token::Open => write!(f, "("),
            Token::Close => write!(f, ")"),
            Token::Symbol(s) => write!(f, "{s}"),
        }
    }
}

pub fn tokenize(str: &str) -> Vec<Token> {
    str.replace("(", " ( ")
        .replace(")", " ) ")
        .split_whitespace()
        .map(|s| match s {
            "(" => Token::Open,
            ")" => Token::Close,
            s => Token::Symbol(s.to_string()),
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tree {
    pub label: String,
    pub kids: Vec<Tree>,
}

macro_rules! tr {
    ( $label: literal ) => {
        Tree::new($label.to_string(), vec![])
    };
    ( $label: literal, [ $( $kid: expr ),* ] ) => {
        Tree::new($label.to_string(), vec![ $( $kid ),* ])
    };
}

impl Tree {
    pub fn new(label: String, kids: Vec<Self>) -> Self {
        Tree { label, kids }
    }
}

pub fn parse_trees(tks: &mut Peekable<Iter<Token>>) -> Result<Vec<Tree>, ParseError> {
    let mut kids: Vec<Tree> = vec![];
    loop {
        match tks.peek() {
            Some(Token::Close) => {
                tks.next();
                break Ok(kids);
            }
            _ => kids.push(parse_tree(tks)?),
        }
    }
}

pub fn parse_tree(tks: &mut Peekable<Iter<Token>>) -> Result<Tree, ParseError> {
    match tks.next() {
        Some(Token::Open) => match tks.next() {
            Some(Token::Symbol(s)) => {
                let kids = parse_trees(tks)?;
                Ok(Tree::new(s.to_string(), kids))
            }
            Some(t) => Err(ParseError(format!(
                "Unexpected token `{t}`, expected node name Symbol"
            ))),
            None => Err(ParseError(
                "Unexpected end of input, expected Symbol".to_string(),
            )),
        },
        Some(Token::Symbol(s)) => Ok(Tree::new(s.to_string(), vec![])),
        Some(t) => Err(ParseError(format!("Unexpected token `{t}`; expected Tree"))),
        None => Err(ParseError(
            "Unexpected end of input; expected Tree".to_string(),
        )),
    }
}

impl Tree {
    pub fn parse(line: &str) -> Result<Self, ParseError> {
        let tks = tokenize(line);
        let mut tks = tks.iter().peekable();
        let t = parse_tree(&mut tks)?;
        if tks.len() > 0 {
            let tks: Vec<_> = tks.collect();
            return Err(ParseError(format!("extra tokens: {tks:?}")));
        }
        Ok(t)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError(String);

impl Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ParseError: {}", self.0)
    }
}

impl Error for ParseError {
    fn description(&self) -> &str {
        &self.0
    }

    fn source(&self) -> Option<&(dyn Error + 'static)> {
        None
    }

    fn cause(&self) -> Option<&dyn Error> {
        self.source()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1() {
        assert_eq!(
            Tree::parse("(hello world)"),
            Ok(tr!("hello", [tr!("world")]))
        );
    }
}
