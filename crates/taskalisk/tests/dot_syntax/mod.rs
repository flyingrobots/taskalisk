//! A small checker of the DOT language, for `dag.dot`
//! (flyingrobots/taskalisk#234).
//!
//! It parses the grammar of the Graphviz DOT language
//! (<https://graphviz.org/doc/info/lang.html>) without HTML strings, ports,
//! `strict` and `graph`: one `digraph`, statements that are attribute
//! statements, `ID = ID`, node statements, edge statements (`->`) and
//! subgraphs, with attribute lists. An ID is a name
//! (`[A-Za-z_][A-Za-z_0-9]*`), a numeral or a double-quoted string in which
//! `\"` and `\\` are read as pairs, as Graphviz's scanner reads them; this
//! checker also refuses a raw line break inside
//! a string, which `dag.dot` never writes. Anything else is an error that
//! names where it is. `dot -Tsvg` parses the golden files in CI as well
//! (`.github/workflows/test.yml`).

use std::collections::BTreeMap;

/// What a DOT text declares.
#[derive(Debug, Default)]
pub struct Dot {
    /// Each node statement's ID and its attributes, in the order written.
    pub nodes: Vec<(String, BTreeMap<String, String>)>,
    /// Each edge: its tail, its head and its attributes.
    pub edges: Vec<(String, String, BTreeMap<String, String>)>,
    /// The ID of each subgraph.
    pub subgraphs: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Id(String),
    Punct(&'static str),
}

fn tokens(text: &str) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(&c) = chars.get(i) {
        if c.is_whitespace() {
            i += 1;
        } else if c == '"' {
            let mut value = String::new();
            i += 1;
            loop {
                match chars.get(i) {
                    None => return Err("a string is not closed".to_owned()),
                    Some('"') => break,
                    Some('\n' | '\r') => return Err(format!("a line break inside {value:?}")),
                    Some('\\') if matches!(chars.get(i + 1), Some('"' | '\\')) => {
                        value.push('\\');
                        value.push(chars[i + 1]);
                        i += 2;
                        continue;
                    }
                    Some(&other) => value.push(other),
                }
                i += 1;
            }
            out.push(Token::Id(value));
            i += 1;
        } else if c == '-' && chars.get(i + 1) == Some(&'>') {
            out.push(Token::Punct("->"));
            i += 2;
        } else if let Some(p) = ["{", "}", "[", "]", ";", ",", "="]
            .into_iter()
            .find(|p| p.starts_with(c))
        {
            out.push(Token::Punct(p));
            i += 1;
        } else if c.is_ascii_alphanumeric() || c == '_' || c == '.' {
            let start = i;
            while chars
                .get(i)
                .is_some_and(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '.')
            {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let numeral = word.chars().all(|c| c.is_ascii_digit() || c == '.');
            let name = word.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
                && !word.contains('.');
            if !(numeral || name) {
                return Err(format!("{word:?} is neither a name nor a numeral"));
            }
            out.push(Token::Id(word));
        } else {
            return Err(format!("unexpected character {c:?}"));
        }
    }
    Ok(out)
}

struct Parser {
    tokens: Vec<Token>,
    at: usize,
    dot: Dot,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.at)
    }

    fn next(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.at).cloned();
        self.at += 1;
        token
    }

    fn expect(&mut self, punct: &'static str) -> Result<(), String> {
        match self.next() {
            Some(Token::Punct(p)) if p == punct => Ok(()),
            other => Err(format!(
                "expected {punct}, found {other:?} at token {}",
                self.at
            )),
        }
    }

    fn id(&mut self) -> Result<String, String> {
        match self.next() {
            Some(Token::Id(id)) => Ok(id),
            other => Err(format!(
                "expected an ID, found {other:?} at token {}",
                self.at
            )),
        }
    }

    fn keyword(&self, word: &str) -> bool {
        matches!(self.peek(), Some(Token::Id(id)) if id.eq_ignore_ascii_case(word))
    }

    fn attributes(&mut self) -> Result<BTreeMap<String, String>, String> {
        let mut out = BTreeMap::new();
        while self.peek() == Some(&Token::Punct("[")) {
            self.at += 1;
            while self.peek() != Some(&Token::Punct("]")) {
                let key = self.id()?;
                self.expect("=")?;
                let value = self.id()?;
                if out.insert(key.clone(), value).is_some() {
                    return Err(format!("attribute {key} is repeated"));
                }
                if matches!(self.peek(), Some(Token::Punct("," | ";"))) {
                    self.at += 1;
                }
            }
            self.at += 1;
        }
        Ok(out)
    }

    fn statements(&mut self) -> Result<(), String> {
        self.expect("{")?;
        while self.peek() != Some(&Token::Punct("}")) {
            if self.peek().is_none() {
                return Err("a statement list is not closed".to_owned());
            }
            self.statement()?;
            if self.peek() == Some(&Token::Punct(";")) {
                self.at += 1;
            }
        }
        self.at += 1;
        Ok(())
    }

    fn statement(&mut self) -> Result<(), String> {
        if self.keyword("subgraph") {
            self.at += 1;
            let id = self.id()?;
            self.dot.subgraphs.push(id);
            return self.statements();
        }
        if self.keyword("graph") || self.keyword("node") || self.keyword("edge") {
            self.at += 1;
            if self.peek() != Some(&Token::Punct("[")) {
                return Err("an attribute statement without attributes".to_owned());
            }
            self.attributes()?;
            return Ok(());
        }
        let first = self.id()?;
        if self.peek() == Some(&Token::Punct("=")) {
            self.at += 1;
            self.id()?;
            return Ok(());
        }
        let mut chain = vec![first];
        while self.peek() == Some(&Token::Punct("->")) {
            self.at += 1;
            chain.push(self.id()?);
        }
        let attributes = self.attributes()?;
        if chain.len() == 1 {
            let id = chain.remove(0);
            self.dot.nodes.push((id, attributes));
        } else {
            for pair in chain.windows(2) {
                self.dot
                    .edges
                    .push((pair[0].clone(), pair[1].clone(), attributes.clone()));
            }
        }
        Ok(())
    }
}

/// Parses `text` as one `digraph`.
pub fn parse(text: &str) -> Result<Dot, String> {
    let mut parser = Parser {
        tokens: tokens(text)?,
        at: 0,
        dot: Dot::default(),
    };
    if !parser.keyword("digraph") {
        return Err("the text does not start with digraph".to_owned());
    }
    parser.at += 1;
    if matches!(parser.peek(), Some(Token::Id(_))) {
        parser.at += 1;
    }
    parser.statements()?;
    if parser.at != parser.tokens.len() {
        return Err(format!("text after the graph at token {}", parser.at));
    }
    Ok(parser.dot)
}

/// A string ID's value, its `\"` and `\\` read as the characters they
/// stand for, or an error for any other backslash: `dag.dot` doubles every
/// backslash of a title, so none can start a Graphviz escape such as `\N`
/// or `\l`.
pub fn unescape(id: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut chars = id.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some(e @ ('"' | '\\')) => out.push(e),
                other => return Err(format!("{id:?} has the escape \\{other:?}")),
            }
        } else {
            out.push(c);
        }
    }
    Ok(out)
}
