use crate::models::Food;
use std::io::Read;

pub fn read_foods<R: Read>(source: R) -> Result<Vec<Food>, csv::Error>
{
    let mut rdr = csv::Reader::from_reader(source);
    let mut foods = Vec::new();
    for row in rdr.deserialize()
    {
        let food: Food = row?;
        foods.push(food);
    }
    Ok(foods)
}

pub fn load_from_path(path: &str) -> Result <Vec<Food>, csv::Error>
{
    let file = std::fs::File::open(path)?;
    read_foods(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_two_foods() {
        let data = "id,name,cal100g,protein100g,carbs100g,fat100g\n\
                    1,egg,143,12.6,0.7,9.5\n\
                    2,rice,130,2.7,28,0.3\n";
        let foods = read_foods(data.as_bytes()).unwrap();
        assert_eq!(foods.len(), 2);
        assert_eq!(foods[0].name, "egg");
    }
}