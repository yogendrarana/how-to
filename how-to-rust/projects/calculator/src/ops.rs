pub fn calculate(a: f64, operator: &str, b: f64) -> Result<f64, String> {
    match operator {
        "+" => Ok(a + b),
        "-" => Ok(a - b),
        "*" => Ok(a * b),
        "/" => {
            if b == 0.0 {
                Err(String::from("Cannot divide by zero."))
            } else {
                Ok(a / b)
            }
        }
        _ => Err(format!("Invalid operator '{operator}'. Use +, -, * or /")),
    }
}
