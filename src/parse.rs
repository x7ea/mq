use crate::*;

impl Expr {
    pub fn parse(src: &str) -> Result<Expr, ParseError> {
        let src = src.trim().to_string();
        let validate = |x: char| x == '_' || x.is_alphanumeric();
        if let Ok(int) = src.parse() {
            Ok(Expr::Integer(int))
        } else if let Ok(float) = src.parse() {
            Ok(Expr::Float(float))
        } else if let Some(src) = prefix!("typeof", src) {
            Ok(Expr::TypeOf(parse!(src)))
        } else if let Some(src) = prefix!("sizeof", src) {
            Ok(Expr::SizeOf(parse!(src)))
        } else if let Some(src) = prefix!("let", src) {
            let (bind, expr) = split!(src, " in")?;
            let (name, value) = split!(&bind, " = ")?;
            Ok(Expr::Let(parse!(name), parse!(value), parse!(expr)))
        } else if let Some(src) = prefix!("if", src) {
            let (cond, expr) = split!(src, "then")?;
            let (then, els) = split!(&expr, "else")?;
            Ok(Expr::If(parse!(cond), parse!(then), parse!(els)))
        } else if let Ok(tok) = lexer(&src, " ")
            && tok.len() >= 3
        {
            let pos: usize = tok.len() - 2;
            let lhs = parse!(&tok[..pos].join(" "));
            let rhs = parse!(&tok[pos + 1]);
            macro_rules! op {
                ($($op: pat => $expr: ident ,)*) => {
                    match tok[pos].as_str() {
                        $($op => Ok(Expr::$expr(lhs, rhs)),)*
                        op => Err(ParseError::Operator(op.to_string()))
                    }
                };
            }
            op!("+" => Add, "-" => Sub, "*" => Mul, "/" => Div, "==" => Eql, "!=" => Neq, ">" => Grt, "<" => Les, ">=" => Geq, "<=" => Leq, "|>" => Pipeline,)
        } else if let Some(src) = surround!("{", src, "}") {
            Ok(Expr::Dict(None, key_value!(src)))
        } else if let Ok((name, src)) = surround!(&src, "{", "}") {
            Ok(Expr::Dict(Some(name.trim().to_owned()), key_value!(&src)))
        } else if let Some(src) = surround!("(", src, ")") {
            Expr::parse(src)
        } else if let Ok((func, args)) = surround!(&src, "(", ")") {
            Ok(Expr::Apply(parse!(&func), serial!(&args, Expr::parse)))
        } else if let Some(src) = surround!("[", src, "]") {
            Ok(Expr::Array(serial!(&src, Expr::parse)))
        } else if let Ok((arr, idx)) = surround!(&src, "[", "]") {
            Ok(Expr::Index(parse!(&arr), parse!(&idx)))
        } else if let Some(src) = surround!("\"", src, "\"") {
            Ok(Expr::String(src.to_string()))
        } else if let Ok((obj, key)) = rsplit!(&src, ".") {
            Ok(Expr::Member(parse!(obj), key))
        } else if let Ok((value, typ)) = rsplit!(&src, ":") {
            Ok(Expr::Bind(parse!(value), parse!(typ)))
        } else if let Some(typ) = Type::parse(&src) {
            Ok(Expr::Kind(typ))
        } else {
            let name = src.strip_prefix("r#").unwrap_or(&src);
            match name.chars().all(validate) {
                true => Ok(Expr::Variable(name.to_string())),
                false => Err(ParseError::Invalid(src)),
            }
        }
    }
}

impl Type {
    pub fn parse(src: &str) -> Result<Type, ParseError> {
        let is_class = |s: &str| s.chars().next().is_some_and(char::is_uppercase);
        match src.trim() {
            "Int" => Ok(Type::Integer),
            "Float" => Ok(Type::Float),
            "Str" => Ok(Type::String),
            "None" => Ok(Type::None),
            "()" => Ok(Type::Any),
            name => {
                if is_class(name) {
                    return Ok(Type::Class(name.to_owned(), Vec::new()));
                };
                if let Ok((name, args)) = surround!(&src, "<", ">") {
                    return Ok(Type::Class(name.to_owned(), serial!(&args, Type::parse)));
                } else {
                    return Err(ParseError::Invalid(name.to_owned()));
                }
            }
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
            '(' | '{' | '[' if !quote => {
                if c.to_string() == del && depth == 0 {
                    tokens.push(current.clone());
                    current.clear();
                }
                current.push(c);
                depth += 1;
            }
            ')' | '}' | ']' if !quote => {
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

#[macro_export]
macro_rules! parse {
    ($src: expr) => {{ (ptr!(Expr::parse(&$src)?)) }};
}
#[macro_export]
macro_rules! prefix {
    ($x: literal, $src: expr) => {{ $src.strip_prefix(&asm!("{} ", $x)) }};
}
#[macro_export]
macro_rules! serial {
    ($arr: expr, $lambda: expr) => {{
        lexer($arr, ",")?
            .iter()
            .map(|x| $lambda(&x))
            .collect::<Result<_, _>>()?
    }};
}

#[macro_export]
macro_rules! surround {
    ($ls: literal, $x: expr, $rs: literal) => {{ $x.strip_prefix($ls).and_then(|x| x.strip_suffix($rs)) }};
    ($ls: literal, $rs: literal, $x: expr) => {{ $x.trim().strip_suffix($rs).and_then(|x| x.split_once($ls)) }};
    ($src: expr, $ls: literal, $rs: literal) => {{ rsplit!($src, &$ls).and_then(|(f, args)| Ok((f, args[1..args.len() - 1].to_string()))) }};
}
#[macro_export]
macro_rules! key_value {
    ($args: expr) => {{
        let mut map = IndexMap::new();
        for arg in lexer($args, ",")? {
            let (name, typ) = split!(&arg, ":")?;
            map.insert(name.trim().to_string(), Expr::parse(&typ)?);
        }
        map
    }};
}

#[macro_export]
macro_rules! __split {
    ($token: expr, $del: expr, $f: expr) => {{
        let token = lexer($token, $del)?;
        match token.len() {
            len if len >= 2 => Ok($f(&token, $del.to_string())),
            _ => Err(ParseError::Expected($del.trim().to_string())),
        }
    }};
}

pub fn left(tok: &[String], del: String) -> (String, String) {
    (tok[0].clone(), tok[1..].join(&del))
}
pub fn right(tok: &[String], del: String) -> (String, String) {
    (tok[..tok.len() - 1].join(&del), tok[tok.len() - 1].clone())
}

#[macro_export]
macro_rules! split {
    ($token: expr, $del: expr) => {{ __split!($token, $del, $crate::parse::left) }};
}
#[macro_export]
macro_rules! rsplit {
    ($token: expr, $del: expr) => {{ __split!($token, $del, $crate::parse::right) }};
}
