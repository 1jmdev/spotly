pub fn evaluate(query: &str) -> Option<String> {
    let expression = query.trim().trim_start_matches('=');
    if expression.is_empty() || !looks_like_math(expression) {
        return None;
    }

    match meval::eval_str(expression) {
        Ok(v) => Some(trim_float(v)),
        Err(_) => None,
    }
}

fn looks_like_math(s: &str) -> bool {
    s.chars()
        .all(|c| c.is_ascii_digit() || "+-*/().,^% ".contains(c))
}

fn trim_float(value: f64) -> String {
    if (value.fract()).abs() < f64::EPSILON {
        return format!("{value:.0}");
    }

    let s = format!("{value:.8}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}
