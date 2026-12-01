use crate::*;

impl Expr {
    fn parse(src: &str) -> Result<Expr, ParseError> {
        if let Ok(int) = src.parse() {
            Ok(Expr::Integer(int))
        } else {
            Err(ParseError::NotClosed(src.to_string()))
        }
    }
}

fn lexer(src: &str, del: &str) -> Result<Vec<String>, ParseError> {
    let chars = src.chars().collect::<Vec<char>>();

    let mut depth = 0;
    let mut idx = 0;
    let mut quote = false;
    let mut esc = false;

    let mut tokens = vec![];
    let mut current = String::new();

    while idx < chars.len() {
        let c = chars[idx];
        if esc {
            current.push(c);
            esc = false;
            idx += 1;
            continue;
        }
        match c {
            '<' | '(' | '{' | '[' if !quote => {
                if c.to_string() == del && depth == 0 {
                    tokens.push(current.clone());
                    current.clear();
                }
                current.push(c);
                depth += 1;
            }
            '>' | ')' | '}' | ']' if !quote => {
                current.push(c);
                depth -= 1;
            }
            '"' => {
                quote = !quote;
                current.push(c);
            }
            '\\' if quote => {
                current.push(c);
                esc = true;
            }
            _ if src.get(idx..idx + del.len()) == Some(del) => {
                if depth != 0 || quote || esc {
                    current += del;
                } else if !current.is_empty() {
                    tokens.push(current.clone());
                    current.clear();
                }
                idx += del.len();
                continue;
            }
            _ => current.push(c),
        }
        idx += 1
    }
    if esc || quote || depth != 0 {
        return Err(ParseError::NotClosed(current));
    }
    if !current.is_empty() {
        tokens.push(current.clone());
        current.clear();
    }
    Ok(tokens)
}

enum ParseError {
    NotClosed(String),
}
