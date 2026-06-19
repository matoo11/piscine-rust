pub struct Food {
    pub name: String,
    pub calories: (String, String),
    pub fats: f64,
    pub carbs: f64,
    pub proteins: f64,
    pub nbr_of_portions: f64,
}
fn round(n: f64) -> f64 {
    (n * 100.0).round() / 100.0
}
pub fn calculate_macros(foods: &[Food]) -> json::JsonValue {
    let mut cals = 0.0;
    let mut carbs = 0.0;
    let mut proteins = 0.0;
    let mut fats = 0.0;

    for food in foods {
        let kcal = food
            .calories
            .1
            .replace("kcal", "")
            .parse::<f64>()
            .unwrap();

        cals += kcal * food.nbr_of_portions;
        carbs += food.carbs * food.nbr_of_portions;
        proteins += food.proteins * food.nbr_of_portions;
        fats += food.fats * food.nbr_of_portions;
    }
    json::object! {
        "cals" => round(cals),
        "carbs" => round(carbs),
        "proteins" => round(proteins),
        "fats" => round(fats),
    }
}