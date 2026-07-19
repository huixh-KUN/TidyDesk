pub fn calculate_score(
    name: &str,
    pinyin: &str,
    acronym: &str,
    query: &str,
    frequency: i64,
    last_launched: &Option<String>,
    fuzzy_score_val: f64,
) -> f64 {
    let query_lower = query.to_lowercase();
    let name_lower = name.to_lowercase();
    let pinyin_lower = pinyin.to_lowercase();
    let acronym_lower = acronym.to_lowercase();

    let match_score = {
        if name_lower == query_lower {
            return 100.0 + frequency_bonus(frequency) + recency_bonus(last_launched);
        }

        let mut best: f64 = 0.0;

        if name_lower.starts_with(&query_lower) {
            best = best.max(80.0);
        } else if name_lower.contains(&query_lower) {
            best = best.max(50.0);
        }

        if pinyin_lower.starts_with(&query_lower) {
            best = best.max(60.0);
        } else if pinyin_lower.contains(&query_lower) {
            best = best.max(40.0);
        }

        if acronym_lower.starts_with(&query_lower) {
            best = best.max(60.0);
        } else if acronym_lower.contains(&query_lower) {
            best = best.max(35.0);
        }

        if fuzzy_score_val > 0.0 {
            best = best.max(fuzzy_score_val);
        }

        best
    };

    match_score + frequency_bonus(frequency) + recency_bonus(last_launched)
}

fn frequency_bonus(frequency: i64) -> f64 {
    (frequency as f64) * 0.1
}

fn recency_bonus(last_launched: &Option<String>) -> f64 {
    match last_launched {
        Some(time_str) => {
            match chrono::DateTime::parse_from_rfc3339(time_str) {
                Ok(last_time) => {
                    let now = chrono::Utc::now();
                    let duration = now.signed_duration_since(last_time);

                    if duration.num_hours() < 1 {
                        20.0
                    } else if duration.num_hours() < 24 {
                        10.0
                    } else if duration.num_days() < 7 {
                        5.0
                    } else {
                        0.0
                    }
                }
                Err(_) => 0.0,
            }
        }
        None => 0.0,
    }
}
