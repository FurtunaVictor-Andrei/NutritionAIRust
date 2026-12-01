mod reader;
mod models;
mod calc;
mod parser;
mod matcher;
pub use models::{Food, ParsedItem, Timing};
pub use reader::{read_foods, load_from_path};
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn my_first_real_test() {
        // build a Food, build a ParsedItem, check the calories
    }
}
