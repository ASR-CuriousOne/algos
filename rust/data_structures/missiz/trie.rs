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
}

impl Trie {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, word: &str) {
        let mut curr = &mut self.root;

        for c in word.chars() {
            curr = curr.children.entry(c).or_default();
        }

        curr.is_end = true;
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
    pub fn contains_prefix(&self, word: &str) -> bool {
        self.find_node(word).is_some()
    }

    fn recursive_remove(
        curr: &mut TrieNode,
        mut chars: std::str::Chars<'_>,
    ) -> Result<bool, TrieError> {
        match chars.next() {
            None => {
                if !curr.is_end {
                    return Err(TrieError::WordNotFound);
                }
                curr.is_end = false;
                Ok(curr.children.is_empty())
            }
            Some(c) => {
                let child = curr.children.get_mut(&c).ok_or(TrieError::WordNotFound)?;
                let can_prune = Self::recursive_remove(child, chars)?;

                if can_prune {
                    curr.children.remove(&c);
                    return Ok(!curr.is_end && curr.children.is_empty());
                }

                Ok(false)
            }
        }
    }

    /// Removes `word` from the trie, pruning unused nodes.
    ///
    /// # Errors
    ///
    /// Returns [`TrieError::WordNotFound`] if `word` is not in the trie.
    pub fn remove(&mut self, word: &str) -> Result<(), TrieError> {
        Self::recursive_remove(&mut self.root, word.chars())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_and_lookup() {
        let mut trie = Trie::new();
        assert!(!trie.contains_word("apple"));
        assert!(!trie.contains_prefix("app"));
        assert!(trie.contains_prefix(""));

        trie.insert("apple");
        assert!(trie.contains_word("apple"));
        assert!(trie.contains_prefix("app"));
        assert!(!trie.contains_word("app"));

        trie.insert("app");
        assert!(trie.contains_word("app"));
        assert!(trie.contains_word("apple"));
    }

    #[test]
    fn remove_prunes_unused_nodes_and_preserves_prefixes() {
        let mut trie = Trie::new();
        trie.insert("app");
        trie.insert("apple");
        trie.insert("apt");

        // Removing "apple" should prune 'l' and 'e' but keep "app" and "apt"
        assert_eq!(trie.remove("apple"), Ok(()));
        assert!(!trie.contains_word("apple"));
        assert!(!trie.contains_prefix("appl"));
        assert!(trie.contains_word("app"));
        assert!(trie.contains_word("apt"));

        // Removing "app" should keep "ap" prefix for "apt"
        assert_eq!(trie.remove("app"), Ok(()));
        assert!(!trie.contains_word("app"));
        assert!(trie.contains_prefix("ap"));
        assert!(trie.contains_word("apt"));

        // Removing last word should prune all children from root
        assert_eq!(trie.remove("apt"), Ok(()));
        assert!(!trie.contains_word("apt"));
        assert!(!trie.contains_prefix("a"));
        assert!(trie.root.children.is_empty());
    }

    #[test]
    fn remove_missing_word_returns_error() {
        let mut trie = Trie::new();
        trie.insert("apple");

        assert_eq!(trie.remove("banana"), Err(TrieError::WordNotFound));
        assert_eq!(trie.remove("app"), Err(TrieError::WordNotFound));
        assert_eq!(trie.remove("apples"), Err(TrieError::WordNotFound));

        // Double remove errors the second time
        assert_eq!(trie.remove("apple"), Ok(()));
        assert_eq!(trie.remove("apple"), Err(TrieError::WordNotFound));
    }

    #[test]
    fn empty_string_and_unicode() {
        let mut trie = Trie::new();
        assert!(!trie.contains_word(""));
        assert_eq!(trie.remove(""), Err(TrieError::WordNotFound));

        trie.insert("");
        assert!(trie.contains_word(""));
        assert_eq!(trie.remove(""), Ok(()));
        assert!(!trie.contains_word(""));

        trie.insert("café");
        trie.insert("日本語");
        assert!(trie.contains_word("café"));
        assert!(trie.contains_prefix("caf"));
        assert!(trie.contains_word("日本語"));
        assert!(trie.contains_prefix("日本"));
        assert_eq!(trie.remove("café"), Ok(()));
        assert!(!trie.contains_prefix("caf"));
        assert!(trie.contains_word("日本語"));
    }
}
