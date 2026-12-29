use std::collections::HashMap;
use std::error::Error;
use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum TrieError {
    WordNotFound,
}

impl fmt::Display for TrieError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WordNotFound => f.write_str("word not in the trie"),
        }
    }
}

impl Error for TrieError {}

#[derive(Default)]
struct TrieNode {
    children: HashMap<char, TrieNode>,
    is_end: bool,
}

#[derive(Default)]
pub struct Trie {
    root: TrieNode,
    num_of_words: usize,
}

impl TrieNode {
    fn recursive_remove(&mut self, mut chars: std::str::Chars<'_>) -> Result<bool, TrieError> {
        match chars.next() {
            None => {
                if !self.is_end {
                    return Err(TrieError::WordNotFound);
                }
                self.is_end = false;
                Ok(self.children.is_empty())
            }
            Some(c) => {
                let child = self.children.get_mut(&c).ok_or(TrieError::WordNotFound)?;
                let can_prune = Self::recursive_remove(child, chars)?;

                if can_prune {
                    self.children.remove(&c);
                    return Ok(!self.is_end && self.children.is_empty());
                }

                Ok(false)
            }
        }
    }

    fn collect_words(&self, buf: &mut String, words: &mut Vec<String>) {
        if self.is_end {
            words.push(buf.clone());
        }

        for (c, child_node) in &self.children {
            buf.push(*c);
            child_node.collect_words(buf, words);
            buf.pop();
        }
    }
}

impl Trie {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, word: &str) -> bool {
        let mut curr = &mut self.root;

        for c in word.chars() {
            curr = curr.children.entry(c).or_default();
        }

        if curr.is_end {
            false
        } else {
            curr.is_end = true;
            self.num_of_words += 1;
            true
        }
    }

    fn find_node(&self, word: &str) -> Option<&TrieNode> {
        let mut curr = &self.root;

        for c in word.chars() {
            let child = curr.children.get(&c)?;
            curr = child;
        }

        Some(curr)
    }

    #[must_use]
    pub fn contains_word(&self, word: &str) -> bool {
        self.find_node(word).is_some_and(|node| node.is_end)
    }

    #[must_use]
    pub fn contains_prefix(&self, prefix: &str) -> bool {
        self.find_node(prefix).is_some()
    }

    /// Removes `word` from the trie, pruning unused nodes.
    ///
    /// # Errors
    ///
    /// Returns [`TrieError::WordNotFound`] if `word` is not in the trie.
    pub fn remove(&mut self, word: &str) -> Result<(), TrieError> {
        self.root.recursive_remove(word.chars())?;
        self.num_of_words -= 1;
        Ok(())
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.num_of_words
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.num_of_words == 0
    }

    #[must_use]
    pub fn words_with_prefix(&self, prefix: &str) -> Vec<String> {
        match self.find_node(prefix) {
            Some(node) => {
                let mut words = Vec::new();

                node.collect_words(&mut prefix.to_string(), &mut words);

                words
            }
            None => Vec::new(),
        }
    }
}

impl<S: AsRef<str>> FromIterator<S> for Trie {
    fn from_iter<T: IntoIterator<Item = S>>(iter: T) -> Self {
        let mut trie = Trie::new();
        for word in iter {
            trie.insert(word.as_ref());
        }

        trie
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_and_lookup() {
        let mut trie = Trie::new();
        assert!(trie.is_empty());
        assert!(!trie.contains_word("apple"));
        assert!(!trie.contains_prefix("app"));
        assert!(trie.contains_prefix(""));

        assert!(trie.insert("apple"));
        assert_eq!(trie.len(), 1);
        assert!(trie.contains_word("apple"));
        assert!(trie.contains_prefix("app"));
        assert!(!trie.contains_word("app"));

        assert!(trie.insert("app"));
        assert_eq!(trie.len(), 2);
        assert!(trie.contains_word("app"));
        assert!(trie.contains_word("apple"));
    }

    #[test]
    fn remove_prunes_unused_nodes_and_preserves_prefixes() {
        let mut trie: Trie = ["app", "apple", "apt"].into_iter().collect();
        assert_eq!(trie.len(), 3);

        // Removing "apple" should prune 'l' and 'e' but keep "app" and "apt"
        assert_eq!(trie.remove("apple"), Ok(()));
        assert_eq!(trie.len(), 2);
        assert!(!trie.contains_word("apple"));
        assert!(!trie.contains_prefix("appl"));
        assert!(trie.contains_word("app"));
        assert!(trie.contains_word("apt"));

        // Removing "app" should keep "ap" prefix for "apt"
        assert_eq!(trie.remove("app"), Ok(()));
        assert_eq!(trie.len(), 1);
        assert!(!trie.contains_word("app"));
        assert!(trie.contains_prefix("ap"));
        assert!(trie.contains_word("apt"));

        // Removing last word should prune all children from root
        assert_eq!(trie.remove("apt"), Ok(()));
        assert!(trie.is_empty());
        assert!(!trie.contains_word("apt"));
        assert!(!trie.contains_prefix("a"));
        assert!(trie.root.children.is_empty());
    }

    #[test]
    fn remove_missing_word_returns_error() {
        let mut trie: Trie = ["apple"].into_iter().collect();

        assert_eq!(trie.remove("banana"), Err(TrieError::WordNotFound));
        assert_eq!(trie.remove("app"), Err(TrieError::WordNotFound));
        assert_eq!(trie.remove("apples"), Err(TrieError::WordNotFound));
        assert_eq!(trie.len(), 1);

        // Double remove errors the second time
        assert_eq!(trie.remove("apple"), Ok(()));
        assert!(trie.is_empty());
        assert_eq!(trie.remove("apple"), Err(TrieError::WordNotFound));
    }

    #[test]
    fn empty_string_and_unicode() {
        let mut trie = Trie::new();
        assert!(!trie.contains_word(""));
        assert_eq!(trie.remove(""), Err(TrieError::WordNotFound));

        assert!(trie.insert(""));
        assert_eq!(trie.len(), 1);
        assert!(trie.contains_word(""));
        assert_eq!(trie.remove(""), Ok(()));
        assert!(trie.is_empty());
        assert!(!trie.contains_word(""));

        let mut trie: Trie = ["café", "日本語"].into_iter().collect();
        assert_eq!(trie.len(), 2);
        assert!(trie.contains_word("café"));
        assert!(trie.contains_prefix("caf"));
        assert!(trie.contains_word("日本語"));
        assert!(trie.contains_prefix("日本"));
        assert_eq!(trie.words_with_prefix("caf"), vec!["café"]);
        assert_eq!(trie.remove("café"), Ok(()));
        assert_eq!(trie.len(), 1);
        assert!(!trie.contains_prefix("caf"));
        assert!(trie.contains_word("日本語"));
    }

    #[test]
    fn len_is_empty_and_duplicate_inserts() {
        let mut trie = Trie::new();
        assert!(trie.is_empty());
        assert_eq!(trie.len(), 0);

        assert!(trie.insert("rust"));
        assert!(!trie.insert("rust")); // duplicate doesn't increment len
        assert!(!trie.is_empty());
        assert_eq!(trie.len(), 1);

        assert!(trie.insert("rustacean"));
        assert_eq!(trie.len(), 2);

        assert_eq!(trie.remove("missing"), Err(TrieError::WordNotFound));
        assert_eq!(trie.len(), 2);

        assert_eq!(trie.remove("rust"), Ok(()));
        assert_eq!(trie.len(), 1);

        assert_eq!(trie.remove("rustacean"), Ok(()));
        assert!(trie.is_empty());
        assert_eq!(trie.len(), 0);
    }

    #[test]
    fn words_with_prefix_and_missing_prefix() {
        let trie: Trie = ["app", "apple", "apply", "apt", "bat"].into_iter().collect();

        let mut app_words = trie.words_with_prefix("app");
        app_words.sort();
        assert_eq!(app_words, vec!["app", "apple", "apply"]);

        let mut all_words = trie.words_with_prefix("");
        all_words.sort();
        assert_eq!(all_words, vec!["app", "apple", "apply", "apt", "bat"]);

        assert!(trie.words_with_prefix("cat").is_empty());
    }

    #[test]
    fn from_iterator_with_strings_and_duplicates() {
        let words = vec![
            String::from("one"),
            String::from("two"),
            String::from("one"),
        ];
        let trie: Trie = words.into_iter().collect();

        assert_eq!(trie.len(), 2);
        assert!(trie.contains_word("one"));
        assert!(trie.contains_word("two"));
    }
}
