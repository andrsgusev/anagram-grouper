use anagram_grouper::{canonical, format_groups, group_words, normalize};

#[test]
fn canonical_sorts_letters() {
    assert_eq!(canonical("listen").as_deref(), Some("eilnst"));
    assert_eq!(canonical("Silent").as_deref(), Some("eilnst"));
}

#[test]
fn normalize_drops_non_letters() {
    assert_eq!(normalize("Dns-Records!").as_deref(), Some("dnsrecords"));
    assert_eq!(normalize("!!!"), None);
}

#[test]
fn groups_are_sorted_and_keep_original_spelling() {
    let words = vec!["cat", "act", "tac", "dog", "god", "bird"];
    let groups = group_words(words, 2);
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0].key, "act");
    assert_eq!(groups[0].words.join(" "), "act cat tac");
    assert_eq!(groups[1].key, "dgo");
    assert_eq!(groups[1].words.join(" "), "dog god");
}

#[test]
fn min_group_filters_small_classes() {
    let words = vec!["cat", "act", "dog", "god", "bird"];
    let groups = group_words(words, 3);
    assert!(groups.is_empty());
}

#[test]
fn format_uses_key_and_space_separated_words() {
    let groups = group_words(vec!["cat", "act"], 2);
    assert_eq!(format_groups(&groups), "act: act cat\n");
}
