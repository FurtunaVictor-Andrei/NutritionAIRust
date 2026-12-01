use crate::models::Food;
use std::collections::HashMap;

// Words that should never be fuzzy-matched to a food ("some" ~ "lime", etc.)
const STOPWORDS: [&str; 14] = [
    "with", "some", "and", "of", "the", "for", "had", "ate", "eat", "have", "will", "going",
    "later", "today",
];

// "eggs" -> "egg", "tomatoes" -> "tomato", "berries" -> "berry"
fn normalize(word: &str) -> String {
    let w = word.to_lowercase();
    if w.len() > 3 {
        if let Some(stem) = w.strip_suffix("ies") {
            return format!("{stem}y");
        }
        if let Some(stem) = w.strip_suffix("oes") {
            return format!("{stem}o");
        }
        if !w.ends_with("ss") {
            if let Some(stem) = w.strip_suffix('s') {
                return stem.to_string();
            }
        }
    }
    w
}

// "Chicken Breasts" -> "chicken breast"
fn normalize_phrase(phrase: &str) -> String {
    phrase
        .split_whitespace()
        .map(normalize)
        .collect::<Vec<_>>()
        .join(" ")
}

// How many typos we tolerate, based on word length
fn max_typos(len: usize) -> usize {
    match len {
        0..=3 => 0, // short words: exact match only
        4..=6 => 1,
        _ => 2,
    }
}

pub fn find_quantity(words: &[String]) -> Option<f32> {
    words.iter().find_map(|w| w.parse::<f32>().ok())
}

// Built once from your food list, then reused for many lookups.
pub struct FoodIndex<'a> {
    map: HashMap<String, &'a Food>,
}

impl<'a> FoodIndex<'a> {
    pub fn new(foods: &'a [Food]) -> Self {
        let map = foods
            .iter()
            .map(|f| (normalize_phrase(&f.name), f))
            .collect();
        FoodIndex { map }
    }

    pub fn find(&self, words: &[String]) -> Option<&'a Food> {
        // 1. two-word names first ("chicken breast")
        for pair in words.windows(2) {
            let key = normalize_phrase(&format!("{} {}", pair[0], pair[1]));
            if let Some(&food) = self.map.get(&key) {
                return Some(food);
            }
        }

        // 2. exact single-word match (after normalizing plurals)
        let exact = words
            .iter()
            .find_map(|w| self.map.get(&normalize(w)).copied());

        // 3. fuzzy fallback for misspellings
        exact.or_else(|| self.fuzzy(words))
    }

    fn fuzzy(&self, words: &[String]) -> Option<&'a Food> {
        let mut best: Option<(usize, &'a Food)> = None;

        for w in words {
            if STOPWORDS.contains(&w.as_str()) {
                continue;
            }
            let w = normalize(w);
            let limit = max_typos(w.chars().count());
            if limit == 0 {
                continue;
            }
            for (key, &food) in &self.map {
                let d = strsim::damerau_levenshtein(&w, key);
                if d <= limit && best.map_or(true, |(best_d, _)| d < best_d) {
                    best = Some((d, food));
                }
            }
        }

        best.map(|(_, f)| f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(s: &[&str]) -> Vec<String> {
        s.iter().map(|w| w.to_string()).collect()
    }

    fn food(id: u32, name: &str) -> Food {
        Food {
            id,
            name: name.to_string(),
            cal100g: 100.0,
            protein100g: 1.0,
            carbs100g: 1.0,
            fat100g: 1.0,
        }
    }

    #[test]
    fn finds_quantity() {
        assert_eq!(find_quantity(&words(&["i", "ate", "2", "eggs"])), Some(2.0));
        assert_eq!(find_quantity(&words(&["i", "ate", "eggs"])), None);
    }

    #[test]
    fn matches_singular_and_plural() {
        let foods = vec![food(1, "egg"), food(2, "tomato")];
        let index = FoodIndex::new(&foods);
        assert_eq!(index.find(&words(&["egg"])).unwrap().name, "egg");
        assert_eq!(index.find(&words(&["eggs"])).unwrap().name, "egg");
        assert_eq!(index.find(&words(&["tomatoes"])).unwrap().name, "tomato");
    }

    #[test]
    fn matches_two_word_names() {
        let foods = vec![food(1, "chicken breast"), food(2, "chicken")];
        let index = FoodIndex::new(&foods);
        let found = index.find(&words(&["i", "ate", "chicken", "breast"]));
        assert_eq!(found.unwrap().id, 1);
    }

    #[test]
    fn unknown_food_returns_none() {
        let foods = vec![food(1, "egg")];
        let index = FoodIndex::new(&foods);
        assert!(index.find(&words(&["i", "ate", "pizzas"])).is_none());
    }

    #[test]
    fn tolerates_typos() {
        let foods = vec![food(1, "chicken"), food(2, "egg")];
        let index = FoodIndex::new(&foods);
        assert_eq!(
            index.find(&words(&["i", "ate", "chiken"])).unwrap().name,
            "chicken"
        );
        assert!(index.find(&words(&["i", "ate"])).is_none());
    }
}