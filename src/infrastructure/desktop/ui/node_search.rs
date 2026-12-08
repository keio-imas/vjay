use vjay_domain::node::NodeDescriptor;

fn folded(text: &str) -> String {
    text.chars()
        .map(|c| {
            if ('\u{ff01}'..='\u{ff5e}').contains(&c) {
                char::from_u32(c as u32 - 0xfee0).unwrap()
            } else {
                c
            }
        })
        .flat_map(char::to_lowercase)
        .collect()
}
fn words(text: &str) -> Vec<String> {
    folded(text)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<_> = b.chars().collect();
    let mut row: Vec<_> = (0..=b.len()).collect();
    for (i, a) in a.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, &b) in b.iter().enumerate() {
            let previous = row[j + 1];
            row[j + 1] = (diagonal + usize::from(a != b))
                .min(row[j] + 1)
                .min(previous + 1);
            diagonal = previous;
        }
    }
    row[b.len()]
}
pub(super) fn matching(
    entries: impl Iterator<Item = &'static NodeDescriptor>,
    query: &str,
) -> Vec<&'static NodeDescriptor> {
    let terms = words(query);
    let compact = terms.concat();
    let mut matches: Vec<_> = entries
        .filter_map(|node| {
            if terms.is_empty() {
                return Some((0, node));
            }
            let name_words = words(node.name);
            let name = name_words.concat();
            let id = words(node.type_id).concat();
            let category = words(node.category).concat();
            let score = if compact == name || compact == id {
                0
            } else if name.starts_with(&compact) || id.starts_with(&compact) {
                1
            } else {
                let mut score = 2;
                for term in &terms {
                    if name.contains(term) || id.contains(term) {
                        continue;
                    }
                    if category.contains(term) {
                        score += 2;
                        continue;
                    }
                    let limit = match term.chars().count() {
                        0..=3 => 0,
                        4..=7 => 1,
                        _ => 2,
                    };
                    if limit == 0
                        || !name_words.iter().chain(std::iter::once(&id)).any(|word| {
                            word.len().abs_diff(term.len()) <= limit
                                && distance(term, word) <= limit
                        })
                    {
                        return None;
                    }
                    score += 8;
                }
                score
            };
            Some((score, node))
        })
        .collect();
    matches.sort_by_key(|(score, node)| (*score, node.category, node.name));
    matches.into_iter().map(|(_, node)| node).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use vjay_domain::{builtins::registry, node::NodeFactory};
    #[test]
    fn search_handles_identifiers_words_punctuation_case_and_minor_typos() {
        let nodes = registry();
        for (query, expected) in [
            ("  TAP  tempo  ", "Tempo"),
            ("samplehold", "SampleHold"),
            ("release attack", "Envelope"),
            ("data-mosh", "DataMosh"),
            ("kaleidscope", "Kaleidoscope"),
            ("ＳＬＩＤＥＲ", "Slider"),
            ("browser", "InternalBrowser"),
            ("rgb split", "RGBSplit"),
        ] {
            let results = matching(nodes.catalog().iter().copied(), query);
            assert_eq!(
                results.first().map(|n| n.type_id),
                Some(expected),
                "{query}"
            );
        }
        assert!(
            matching(
                nodes.catalog().iter().copied(),
                "no such imaginary operator"
            )
            .is_empty()
        );
        assert_eq!(
            matching(nodes.catalog().iter().copied(), " / ").len(),
            nodes.catalog().len()
        );
    }
}
