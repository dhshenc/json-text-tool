use crate::json::{self, JsonError};
use serde_json::Value;
use std::borrow::Cow;

#[derive(Debug, Default)]
pub struct Workspace {
    text: String,
    document: Option<Value>,
    error: Option<JsonError>,
    revision: u64,
    line_count: usize,
}

impl Workspace {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_text(text: impl Into<String>) -> Self {
        let mut workspace = Self::new();
        workspace.set_text(text.into());
        workspace
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn text_mut(&mut self) -> &mut String {
        &mut self.text
    }

    pub fn set_text(&mut self, text: String) {
        self.text = text;
        self.reparse();
    }

    fn parse_document(&self) -> Result<(Value, Cow<'_, str>), JsonError> {
        json::parse(&self.text)
            .map(|value| (value, Cow::Borrowed(self.text.as_str())))
            .or_else(|original| {
                let normalized = json::normalize_relaxed(&self.text);
                if normalized == self.text {
                    Err(original)
                } else {
                    json::parse(&normalized).map(|value| (value, Cow::Owned(normalized)))
                }
            })
    }

    pub fn reparse(&mut self) {
        self.revision = self.revision.wrapping_add(1);
        self.line_count = self.text.split('\n').count();
        if self.text.trim().is_empty() {
            self.document = None;
            self.error = None;
            return;
        }

        match self.parse_document() {
            Ok((value, _)) => {
                self.document = Some(value);
                self.error = None;
            }
            Err(error) => {
                self.document = None;
                self.error = Some(error);
            }
        }
    }

    pub fn format(&mut self) -> Result<(), JsonError> {
        let (value, source) = self.parse_document()?;
        let formatted = json::layout(&source, true);
        self.set_parsed_text(formatted, value);
        Ok(())
    }

    pub fn minified(&self) -> Result<String, JsonError> {
        self.parse_document()
            .map(|(_, source)| json::layout(&source, false))
    }

    pub fn compress(&mut self) -> Result<(), JsonError> {
        let (value, source) = self.parse_document()?;
        let minified = json::layout(&source, false);
        self.set_parsed_text(minified, value);
        Ok(())
    }

    pub fn escape(&mut self) {
        let original = std::mem::take(&mut self.text);
        let escaped = json::escape(&original);
        self.set_parsed_text(escaped, Value::String(original));
    }

    fn set_parsed_text(&mut self, text: String, document: Value) {
        self.revision = self.revision.wrapping_add(1);
        self.line_count = text.split('\n').count();
        self.text = text;
        self.document = Some(document);
        self.error = None;
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn line_count(&self) -> usize {
        self.line_count.max(1)
    }

    pub fn unescape(&mut self) -> Result<(), JsonError> {
        let unescaped = if self.text.trim_start().starts_with('\'') {
            json::unescape(&json::normalize_relaxed(&self.text))?
        } else {
            json::unescape(&self.text)?
        };
        self.set_text(unescaped);
        Ok(())
    }

    pub fn document(&self) -> Option<&Value> {
        self.document.as_ref()
    }

    pub fn error(&self) -> Option<&JsonError> {
        self.error.as_ref()
    }
}
