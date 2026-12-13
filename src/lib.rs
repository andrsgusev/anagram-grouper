use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnagramGroup {
    pub key: String,
    pub words: Vec<String>,
}

pub fn normalize(word: &str) -> Option<String> {
    let mut out = String::new();
    for ch in word.chars() {
        if ch.is_alphabetic() {
            for lower in ch.to_lowercase() {
                out.push(lower);
            }
        }
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

pub fn canonical(word: &str) -> Option<String> {
    let normalized = normalize(word)?;
    let mut chars: Vec<char> = normalized.chars().collect();
    chars.sort_unstable();
    Some(chars.into_iter().collect())
}

pub fn group_words<I, S>(words: I, min_group: usize) -> Vec<AnagramGroup>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut buckets: HashMap<String, Vec<String>> = HashMap::new();
    for word in words {
        let original = word.as_ref().trim();
        let Some(key) = canonical(original) else {
            continue;
        };
        buckets.entry(key).or_default().push(original.to_string());
    }

    let mut groups: Vec<AnagramGroup> = buckets
        .into_iter()
        .filter(|(_, words)| words.len() >= min_group)
        .map(|(key, mut words)| {
            words.sort_by(|a, b| {
                let left = a.to_lowercase();
                let right = b.to_lowercase();
                left.cmp(&right).then_with(|| a.cmp(b))
            });
            AnagramGroup { key, words }
        })
        .collect();

    groups.sort_by(|a, b| a.key.cmp(&b.key));
    groups
}

pub fn format_groups(groups: &[AnagramGroup]) -> String {
    let mut out = String::new();
    for group in groups {
        out.push_str(&group.key);
        out.push_str(": ");
        out.push_str(&group.words.join(" "));
        out.push('\n');
    }
    out
}
