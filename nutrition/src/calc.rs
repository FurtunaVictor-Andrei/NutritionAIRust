use crate::models::Food;
use std::ops::Add;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Nutrition {
    pub kcal: f32,
    pub protein_g: f32,
    pub carbs_g: f32,
    pub fat_g: f32,
}

pub fn calc_nutrition(food: &Food, grams: f32) -> Nutrition {
    let factor = grams / 100.0;
    Nutrition {
        kcal: food.cal100g * factor,
        protein_g: food.protein100g * factor,
        carbs_g: food.carbs100g * factor,
        fat_g: food.fat100g * factor,
    }
}

impl Add for Nutrition {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            kcal: self.kcal + other.kcal,
            protein_g: self.protein_g + other.protein_g,
            carbs_g: self.carbs_g + other.carbs_g,
            fat_g: self.fat_g + other.fat_g,
        }
    }
}
use std::iter::Sum;

impl Sum for Nutrition {
    fn sum<I: Iterator<Item = Nutrition>>(iter: I) -> Self {
        iter.fold(Nutrition::default(), |acc, n| acc + n)
    }
}

//let total: Nutrition = items.iter().copied().sum();