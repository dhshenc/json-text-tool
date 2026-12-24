use serde_json::Value;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonError {
    pub line: usize,
    pub column: usize,
    pub message: String,
}

impl fmt::Display for JsonError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "JSON 格式错误（第 {} 行，第 {} 列）：{}",
            self.line, self.column, self.message
        )
    }
}

impl std::error::Error for JsonError {}

impl From<serde_json::Error> for JsonError {
    fn from(error: serde_json::Error) -> Self {
        Self {
            line: error.line(),
            column: error.column(),
            message: error.to_string(),
        }
    }
}

pub fn parse(input: &str) -> Result<Value, JsonError> {
    serde_json::from_str(input).map_err(JsonError::from)
}

/// Normalize the two relaxed syntax extensions before the usual validation.
pub(crate) fn normalize_relaxed(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut chars = input.chars();
    let mut delimiter = None;
    let mut comma = None;
    let mut previous = None;
    while let Some(ch) = chars.next() {
        if let Some(quote) = delimiter {
            match ch {
                '\\' => {
                    let next = chars.next();
                    if quote != '\'' || next != Some('\'') {
                        output.push('\\');
                    }
                    if let Some(next) = next {
                        output.push(next);
                    }
                }
                c if c == quote => {
                    output.push('"');
                    delimiter = None;
                }
                '"' => output.push_str("\\\""),
                c => output.push(c),
            }
            continue;
        }
        if matches!(ch, ' ' | '\t' | '\r' | '\n') {
            output.push(ch);
            continue;
        }
        if let Some(index) = comma.take() {
            if matches!(ch, ']' | '}') {
                output.replace_range(index..index + 1, " ");
            }
        }
        match ch {
            '\'' | '"' => {
                delimiter = Some(ch);
                output.push('"');
            }
            ',' => {
                if !matches!(previous, None | Some('[' | '{' | ',' | ':')) {
                    comma = Some(output.len());
                }
                output.push(ch);
            }
            c => output.push(c),
        }
        previous = Some(ch);
    }
    output
}

pub fn format(input: &str) -> Result<String, JsonError> {
    parse(input)?;
    Ok(layout(input, true))
}

pub fn minify(input: &str) -> Result<String, JsonError> {
    parse(input)?;
    Ok(layout(input, false))
}

/// Only change whitespace outside strings. A Value map cannot represent
/// repeated members, so render from the validated source tokens.
pub(crate) fn layout(input: &str, pretty: bool) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars();
    let mut depth = 0;
    let mut previous = None;
    while let Some(ch) = chars.next() {
        if matches!(ch, ' ' | '\n' | '\t' | '\r') {
            continue;
        }
        let closing = matches!(ch, '}' | ']');
        let after_open = matches!(previous, Some('{' | '['));
        if closing {
            depth -= 1;
        }
        if pretty && (previous == Some(',') || after_open != closing) {
            out.push('\n');
            for _ in 0..depth {
                out.push_str("  ");
            }
        }
        out.push(ch);
        match ch {
            '"' => {
                while let Some(c) = chars.next() {
                    out.push(c);
                    match c {
                        '\\' => out.push(chars.next().expect("validated string escape")),
                        '"' => break,
                        _ => {}
                    }
                }
            }
            '{' | '[' => depth += 1,
            ':' if pretty => out.push(' '),
            _ => {}
        }
        previous = Some(ch);
    }
    out
}

pub fn escape(input: &str) -> String {
    serde_json::to_string(input).expect("serializing a Rust string cannot fail")
}

pub fn unescape(input: &str) -> Result<String, JsonError> {
    let value: Value = serde_json::from_str(input).map_err(JsonError::from)?;
    match value {
        Value::String(text) => Ok(text),
        _ => Err(JsonError {
            line: 1,
            column: 1,
            message: "去转义输入必须是带外层双引号的 JSON 字符串".to_owned(),
        }),
    }
}
