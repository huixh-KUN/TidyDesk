pub fn fuzzy_match(text: &str, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }

    let text_lower = text.to_lowercase();
    let query_lower = query.to_lowercase();

    if text_lower.contains(&query_lower) {
        return true;
    }

    let mut ti = 0;
    let text_chars: Vec<char> = text_lower.chars().collect();
    for qc in query_lower.chars() {
        while ti < text_chars.len() && text_chars[ti] != qc {
            ti += 1;
        }
        if ti >= text_chars.len() {
            return false;
        }
        ti += 1;
    }
    true
}

pub fn fuzzy_score(text: &str, query: &str) -> f64 {
    let text_lower = text.to_lowercase();
    let query_lower = query.to_lowercase();

    if query_lower.is_empty() {
        return 0.0;
    }

    if text_lower == query_lower {
        return 100.0;
    }

    if text_lower.starts_with(&query_lower) {
        return 80.0;
    }

    if text_lower.contains(&query_lower) {
        return 50.0;
    }

    if fuzzy_match(text, query) {
        let text_chars: Vec<char> = text_lower.chars().collect();
        let query_chars: Vec<char> = query_lower.chars().collect();

        let mut first_match = text_chars.len();
        let mut last_match = 0_usize;
        let mut ti = 0;

        for qc in &query_chars {
            while ti < text_chars.len() && &text_chars[ti] != qc {
                ti += 1;
            }
            if ti < text_chars.len() {
                if ti < first_match {
                    first_match = ti;
                }
                if ti > last_match {
                    last_match = ti;
                }
                ti += 1;
            }
        }

        let span = (last_match - first_match + 1) as f64;
        let density = query.len() as f64 / span;
        return 10.0 * density;
    }

    0.0
}
