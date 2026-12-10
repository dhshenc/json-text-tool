use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Number, Value};
use std::fmt;

const SERDE_JSON_NUMBER_TOKEN: &str = "$serde_json::private::Number";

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
    serde_json::from_str::<CheckedValue>(input)
        .map(|value| value.0)
        .map_err(JsonError::from)
}

pub fn format(input: &str) -> Result<String, JsonError> {
    let value = parse(input)?;
    Ok(format_value(&value))
}

pub(crate) fn format_value(value: &Value) -> String {
    serde_json::to_string_pretty(value).expect("serializing a JSON value cannot fail")
}

pub fn minify(input: &str) -> Result<String, JsonError> {
    let value = parse(input)?;
    Ok(minify_value(&value))
}

pub(crate) fn minify_value(value: &Value) -> String {
    serde_json::to_string(value).expect("serializing a JSON value cannot fail")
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

struct CheckedValue(Value);

impl<'de> Deserialize<'de> for CheckedValue {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer
            .deserialize_any(CheckedValueVisitor)
            .map(CheckedValue)
    }
}

struct CheckedValueVisitor;

impl<'de> Visitor<'de> for CheckedValueVisitor {
    type Value = Value;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON value without duplicate object keys")
    }

    fn visit_bool<E>(self, value: bool) -> Result<Self::Value, E> {
        Ok(Value::Bool(value))
    }

    fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E> {
        Ok(Value::Number(value.into()))
    }

    fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E> {
        Ok(Value::Number(value.into()))
    }

    fn visit_f64<E>(self, value: f64) -> Result<Self::Value, E> {
        Ok(Number::from_f64(value).map_or(Value::Null, Value::Number))
    }

    fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Ok(Value::String(value.to_owned()))
    }

    fn visit_string<E>(self, value: String) -> Result<Self::Value, E> {
        Ok(Value::String(value))
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(Value::Null)
    }

    fn visit_none<E>(self) -> Result<Self::Value, E> {
        Ok(Value::Null)
    }

    fn visit_some<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        CheckedValue::deserialize(deserializer).map(|value| value.0)
    }

    fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
    where
        M: MapAccess<'de>,
    {
        let Some(first_key) = map.next_key::<String>()? else {
            return Ok(Value::Object(Map::new()));
        };

        // With arbitrary_precision, serde_json represents numbers that need to
        // retain their exact source text as a one-entry map with this key.
        if first_key == SERDE_JSON_NUMBER_TOKEN {
            let number = map.next_value::<NumberFromString>()?;
            return Ok(Value::Number(number.value));
        }

        let mut values = Map::new();
        let first_value = map.next_value::<CheckedValue>()?.0;
        values.insert(first_key, first_value);

        while let Some(key) = map.next_key::<String>()? {
            if values.contains_key(&key) {
                return Err(de::Error::custom(format!("对象键重复：{key:?}")));
            }
            let value = map.next_value::<CheckedValue>()?.0;
            values.insert(key, value);
        }

        Ok(Value::Object(values))
    }

    fn visit_seq<S>(self, mut sequence: S) -> Result<Self::Value, S::Error>
    where
        S: SeqAccess<'de>,
    {
        let mut values = Vec::with_capacity(sequence.size_hint().unwrap_or(0));
        while let Some(value) = sequence.next_element::<CheckedValue>()? {
            values.push(value.0);
        }
        Ok(Value::Array(values))
    }
}

struct NumberFromString {
    value: Number,
}

impl<'de> Deserialize<'de> for NumberFromString {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct NumberFromStringVisitor;

        impl<'de> Visitor<'de> for NumberFromStringVisitor {
            type Value = NumberFromString;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a string containing a JSON number")
            }

            fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                value
                    .parse()
                    .map(|value| NumberFromString { value })
                    .map_err(de::Error::custom)
            }
        }

        deserializer.deserialize_str(NumberFromStringVisitor)
    }
}
