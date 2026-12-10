use std::ops::Range;

pub fn find_matches(text: &str, query: &str, case_sensitive: bool) -> Vec<Range<usize>> {
    if query.is_empty() {
        return Vec::new();
    }
    if case_sensitive {
        return literal_matches(text, query);
    }

    let folded_text = fold(text);
    let folded_query = fold(query).text;
    let mut matches = Vec::new();
    for (start, matched) in folded_text.text.match_indices(&folded_query) {
        let range = folded_text.original_range(start, start + matched.len());
        // Unicode case mappings can expand one original character into
        // several folded characters. Avoid overlapping replacements after
        // mapping those folded matches back to the original text.
        if matches
            .last()
            .is_some_and(|previous: &Range<usize>| range.start < previous.end)
        {
            continue;
        }
        matches.push(range);
    }
    matches
}

fn literal_matches(text: &str, query: &str) -> Vec<Range<usize>> {
    text.match_indices(query)
        .map(|(start, matched)| start..start + matched.len())
        .collect()
}

pub fn replace_range(text: &str, range: Range<usize>, replacement: &str) -> String {
    let mut result = String::with_capacity(text.len() + replacement.len());
    result.push_str(&text[..range.start]);
    result.push_str(replacement);
    result.push_str(&text[range.end..]);
    result
}

pub fn replace_all(text: &str, query: &str, replacement: &str, case_sensitive: bool) -> String {
    let matches = find_matches(text, query, case_sensitive);
    if matches.is_empty() {
        return text.to_owned();
    }

    let mut result = String::with_capacity(text.len());
    let mut cursor = 0;
    for range in matches {
        result.push_str(&text[cursor..range.start]);
        result.push_str(replacement);
        cursor = range.end;
    }
    result.push_str(&text[cursor..]);
    result
}

pub fn char_index(text: &str, byte_index: usize) -> usize {
    text.char_indices()
        .take_while(|(index, character)| index + character.len_utf8() <= byte_index)
        .count()
}

struct Segment {
    folded_start: usize,
    original_start: usize,
    original_end: usize,
}

struct FoldedText {
    text: String,
    segments: Option<Vec<Segment>>,
}

impl FoldedText {
    fn original_range(&self, folded_start: usize, folded_end: usize) -> Range<usize> {
        let Some(segments) = &self.segments else {
            return folded_start..folded_end;
        };

        let start_index = segments
            .partition_point(|segment| segment.folded_start <= folded_start)
            .saturating_sub(1);
        let end_index = segments
            .partition_point(|segment| segment.folded_start < folded_end)
            .saturating_sub(1);
        segments[start_index].original_start..segments[end_index].original_end
    }
}

fn fold(text: &str) -> FoldedText {
    let needs_mapping = text.chars().any(|character| {
        character
            .to_lowercase()
            .map(|lowercase| lowercase.len_utf8())
            .sum::<usize>()
            != character.len_utf8()
    });
    let mut folded = String::with_capacity(text.len());
    let mut segments = needs_mapping.then(Vec::new);

    for (original_start, character) in text.char_indices() {
        let folded_start = folded.len();
        for lowercase in character.to_lowercase() {
            folded.push(lowercase);
        }
        if let Some(segments) = &mut segments {
            segments.push(Segment {
                folded_start,
                original_start,
                original_end: original_start + character.len_utf8(),
            });
        }
    }

    FoldedText {
        text: folded,
        segments,
    }
}
