//! **S-expressions as the rules' facts and files are written**: a name, a
//! string, or a list in parentheses; `;` begins a comment to the end of its
//! line. What [`super`] reads a derived fact the kernel narrated with, and a
//! rule file the closed vocabulary's check walks. It reads no Ein form's
//! meaning: that is the kernel's.

use std::fmt;

/// One s-expression.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Sx {
    /// A name, a variable (`?x`) or a keyword (`:why`), as written.
    Atom(String),
    /// A string, its escapes read.
    Str(String),
    /// A list: a fact's relation and its arguments, or a form.
    List(Vec<Sx>),
}

impl Sx {
    /// The name, where it is one.
    pub fn atom(&self) -> Option<&str> {
        match self {
            Sx::Atom(a) => Some(a),
            _ => None,
        }
    }

    /// The list's items, where it is one.
    pub fn items(&self) -> Option<&[Sx]> {
        match self {
            Sx::List(l) => Some(l),
            _ => None,
        }
    }

    /// The list's head, where it is a list headed by a name.
    pub fn head(&self) -> Option<&str> {
        self.items()?.first()?.atom()
    }

    /// Every name in it, at any depth, in order.
    pub fn atoms(&self) -> Vec<&str> {
        let mut out = Vec::new();
        self.walk(&mut |a| out.push(a));
        out
    }

    fn walk<'a>(&'a self, f: &mut dyn FnMut(&'a str)) {
        match self {
            Sx::Atom(a) => f(a),
            Sx::Str(_) => {}
            Sx::List(l) => l.iter().for_each(|x| x.walk(f)),
        }
    }
}

impl fmt::Display for Sx {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Sx::Atom(a) => write!(f, "{a}"),
            Sx::Str(s) => write!(f, "{}", crate::analysis::facts::quoted(s)),
            Sx::List(l) => {
                write!(f, "(")?;
                for (i, x) in l.iter().enumerate() {
                    if i > 0 {
                        write!(f, " ")?;
                    }
                    write!(f, "{x}")?;
                }
                write!(f, ")")
            }
        }
    }
}

/// **Every top-level s-expression of `text`**, or where it does not read.
pub fn read_all(text: &str) -> Result<Vec<Sx>, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut at = 0;
    let mut out = Vec::new();
    loop {
        skip(&chars, &mut at);
        if at >= chars.len() {
            return Ok(out);
        }
        out.push(one(&chars, &mut at)?);
    }
}

/// **One s-expression**, the whole of `text`.
pub fn read(text: &str) -> Result<Sx, String> {
    let mut all = read_all(text)?;
    match all.len() {
        1 => Ok(all.remove(0)),
        n => Err(format!("{n} s-expressions where one was expected: {text}")),
    }
}

fn skip(chars: &[char], at: &mut usize) {
    while *at < chars.len() {
        match chars[*at] {
            c if c.is_whitespace() => *at += 1,
            ';' => {
                while *at < chars.len() && chars[*at] != '\n' {
                    *at += 1;
                }
            }
            _ => return,
        }
    }
}

fn one(chars: &[char], at: &mut usize) -> Result<Sx, String> {
    skip(chars, at);
    match chars.get(*at) {
        None => Err("the text ends inside a list".to_string()),
        Some(')') => Err(format!("a `)` that closes nothing, at character {}", *at)),
        Some('(') => {
            *at += 1;
            let mut items = Vec::new();
            loop {
                skip(chars, at);
                match chars.get(*at) {
                    None => return Err("a list is not closed".to_string()),
                    Some(')') => {
                        *at += 1;
                        return Ok(Sx::List(items));
                    }
                    _ => items.push(one(chars, at)?),
                }
            }
        }
        Some('"') => {
            *at += 1;
            let mut s = String::new();
            loop {
                match chars.get(*at) {
                    None => return Err("a string is not closed".to_string()),
                    Some('"') => {
                        *at += 1;
                        return Ok(Sx::Str(s));
                    }
                    Some('\\') => {
                        let c = chars.get(*at + 1).ok_or("a string ends in a backslash")?;
                        s.push(match c {
                            'n' => '\n',
                            't' => '\t',
                            'r' => '\r',
                            c => *c,
                        });
                        *at += 2;
                    }
                    Some(c) => {
                        s.push(*c);
                        *at += 1;
                    }
                }
            }
        }
        Some(_) => {
            let start = *at;
            while *at < chars.len()
                && !chars[*at].is_whitespace()
                && !matches!(chars[*at], '(' | ')' | '"' | ';')
            {
                *at += 1;
            }
            Ok(Sx::Atom(chars[start..*at].iter().collect()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fact_a_file_and_a_string_read() {
        let f = read("(statement S4 (phrase drink-01 ARG1 location) s4-z2 s4-z3)").unwrap();
        assert_eq!(f.head(), Some("statement"));
        assert_eq!(
            f.to_string(),
            "(statement S4 (phrase drink-01 ARG1 location) s4-z2 s4-z3)"
        );
        assert_eq!(f.atoms().len(), 8);
        let all =
            read_all(";; a comment\n(rule r () :match (p ?x) :why \"a \\\"quoted\\\" (word)\")\n")
                .unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(
            all[0].items().unwrap()[6],
            Sx::Str("a \"quoted\" (word)".to_string())
        );
        assert!(read("(p a").is_err());
        assert!(read("p)").is_err());
    }
}
