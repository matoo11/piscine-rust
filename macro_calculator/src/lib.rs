use json::JsonValue;

pub struct Food {
    pub name: String,
    pub calories: (String, String),
    pub fats: f64,
    pub carbs: f64,
    pub proteins: f64,
    pub nbr_of_portions: f64,
}

pub fn calculate_macros(foods: &[Food]) -> JsonValue {
    let mut res = JsonValue::new_object();

    let mut cals = 0.0;
    let mut carbs = 0.0;
    let mut proteins = 0.0;
    let mut fats = 0.0;

    for food in foods {
        let kcal = food.calories.1
            .replace("kcal", "")
            .parse::<f64>()
            .unwrap();

        cals += kcal * food.nbr_of_portions;
        carbs += food.carbs * food.nbr_of_portions;
        proteins += food.proteins * food.nbr_of_portions;
        fats += food.fats * food.nbr_of_portions;
    }

    res["cals"] = round(cals).into();
    res["carbs"] = round(carbs).into();
    res["proteins"] = round(proteins).into();
    res["fats"] = round(fats).into();

    res
}

fn round(n: f64) -> f64 {
    (n * 100.0).round() / 100.0
}