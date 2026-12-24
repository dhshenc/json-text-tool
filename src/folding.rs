use std::{borrow::Cow, collections::BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoldRegion {
    pub open_byte: usize,
    pub close_byte: usize,
    pub start_line: usize,
    pub end_line: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoldMarker {
    pub region: usize,
    pub line: usize,
    pub collapsed: bool,
}

pub struct FoldedView<'a> {
    pub text: Cow<'a, str>,
    pub markers: Vec<FoldMarker>,
}

#[derive(Debug, Clone, Default)]
pub struct FoldState {
    regions: Vec<FoldRegion>,
    collapsed: BTreeSet<usize>,
    root: Option<usize>,
    generation: u64,
}

impl FoldState {
    pub fn rebuild(&mut self, text: &str) {
        self.generation = self.generation.wrapping_add(1);
        self.regions = scan_regions(text);
        self.collapsed.clear();
        let last_line = text.trim_end().lines().count().saturating_sub(1);
        self.root = self
            .regions
            .iter()
            .position(|region| region.start_line == 0 && region.end_line == last_line);
    }

    pub fn clear(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.regions.clear();
        self.collapsed.clear();
        self.root = None;
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    pub fn regions(&self) -> &[FoldRegion] {
        &self.regions
    }

    pub fn collapsed(&self) -> impl Iterator<Item = usize> + '_ {
        self.collapsed.iter().copied()
    }

    pub fn is_active(&self) -> bool {
        !self.collapsed.is_empty()
    }

    pub fn toggle(&mut self, region: usize) {
        if region >= self.regions.len() {
            return;
        }
        self.generation = self.generation.wrapping_add(1);
        if !self.collapsed.remove(&region) {
            self.collapsed.insert(region);
        }
    }

    pub fn collapse_all(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.collapsed.clear();
        let mut hidden_until = 0;
        for (index, region) in self.regions.iter().enumerate() {
            if region.open_byte < hidden_until || Some(index) == self.root {
                continue;
            }
            self.collapsed.insert(index);
            hidden_until = region.close_byte;
        }
    }

    pub fn expand_all(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.collapsed.clear();
    }

    pub fn view<'a>(&self, text: &'a str) -> FoldedView<'a> {
        if self.collapsed.is_empty() {
            let markers = self
                .regions
                .iter()
                .enumerate()
                .map(|(region, region_info)| FoldMarker {
                    region,
                    line: region_info.start_line,
                    collapsed: false,
                })
                .collect();
            return FoldedView {
                text: Cow::Borrowed(text),
                markers,
            };
        }

        let mut output = String::with_capacity(text.len());
        let mut markers = Vec::new();
        let mut cursor = 0;
        let mut line = 0;
        let mut hidden_until: Option<usize> = None;

        for (index, region) in self.regions.iter().enumerate() {
            if let Some(end) = hidden_until {
                if region.open_byte < end {
                    continue;
                }
                hidden_until = None;
            }
            if region.open_byte < cursor {
                continue;
            }

            push_slice(&mut output, &mut line, &text[cursor..region.open_byte]);
            let collapsed = self.collapsed.contains(&index);
            markers.push(FoldMarker {
                region: index,
                line,
                collapsed,
            });

            if collapsed {
                push_slice(
                    &mut output,
                    &mut line,
                    &text[region.open_byte..region.open_byte + 1],
                );
                output.push_str(" … ");
                cursor = region.close_byte;
                hidden_until = Some(region.close_byte);
            } else {
                push_slice(
                    &mut output,
                    &mut line,
                    &text[region.open_byte..region.open_byte + 1],
                );
                cursor = region.open_byte + 1;
            }
        }

        push_slice(&mut output, &mut line, &text[cursor..]);
        FoldedView {
            text: Cow::Owned(output),
            markers,
        }
    }
}

fn push_slice(output: &mut String, line: &mut usize, slice: &str) {
    *line += slice.bytes().filter(|byte| *byte == b'\n').count();
    output.push_str(slice);
}

fn scan_regions(text: &str) -> Vec<FoldRegion> {
    let mut stack: Vec<(char, usize, usize)> = Vec::new();
    let mut regions = Vec::new();
    let mut line = 0;
    let mut delimiter = None;
    let mut escaped = false;

    for (byte, character) in text.char_indices() {
        if character == '\n' {
            line += 1;
        }
        if let Some(quote) = delimiter {
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == quote {
                delimiter = None;
            }
            continue;
        }

        match character {
            '"' | '\'' => delimiter = Some(character),
            '{' | '[' => stack.push((character, byte, line)),
            '}' | ']' => {
                let Some((opening, open_byte, start_line)) = stack.pop() else {
                    continue;
                };
                let matches = matches!((opening, character), ('{', '}') | ('[', ']'));
                if matches && line > start_line {
                    regions.push(FoldRegion {
                        open_byte,
                        close_byte: byte,
                        start_line,
                        end_line: line,
                    });
                }
            }
            _ => {}
        }
    }

    regions.sort_by_key(|region| region.open_byte);
    regions
}
