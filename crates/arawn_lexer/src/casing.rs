//! Règles de casse imposées par Arawn et calcul des correctifs.

fn has_bad_underscores(s: &str) -> bool {
    s.contains("__") || s.ends_with('_') || s.starts_with('_')
}

/// `snake_case` : `[a-z][a-z0-9_]*`, sans `_` doublé ni final.
pub fn is_snake(s: &str) -> bool {
    s.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        && !has_bad_underscores(s)
}

/// `PascalCase` : `[A-Z][A-Za-z0-9]*`.
pub fn is_pascal(s: &str) -> bool {
    s.as_bytes().first().is_some_and(u8::is_ascii_uppercase)
        && s.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// `UPPER_SNAKE` : `[A-Z][A-Z0-9_]*`, sans `_` doublé ni final.
pub fn is_upper_snake(s: &str) -> bool {
    s.as_bytes().first().is_some_and(u8::is_ascii_uppercase)
        && s.bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
        && !has_bad_underscores(s)
}

fn collapse_underscores(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if c == '_' && out.ends_with('_') {
            continue;
        }
        out.push(c);
    }
    out.trim_matches('_').to_string()
}

/// `accountId` → `account_id`, `parseHTTPBody` → `parse_http_body`.
pub fn to_snake(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len() + 4);
    for (i, &c) in chars.iter().enumerate() {
        if c.is_ascii_uppercase() {
            let prev = i.checked_sub(1).map(|j| chars[j]);
            let next = chars.get(i + 1).copied();
            let boundary = match prev {
                Some(p) if p.is_ascii_lowercase() || p.is_ascii_digit() => true,
                Some(p) if p.is_ascii_uppercase() => next.is_some_and(|n| n.is_ascii_lowercase()),
                _ => false,
            };
            if boundary {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    collapse_underscores(&out)
}

/// `My_type` → `MyType` ; `MAX__SIZE_` → `MAX_SIZE`.
pub fn fix_upper(s: &str) -> String {
    if s.bytes().any(|b| b.is_ascii_lowercase()) {
        s.split('_')
            .filter(|part| !part.is_empty())
            .map(|part| {
                let mut chars = part.chars();
                let first = chars.next().map(|c| c.to_ascii_uppercase());
                first.into_iter().chain(chars).collect::<String>()
            })
            .collect()
    } else {
        collapse_underscores(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snake() {
        assert!(is_snake("account_id"));
        assert!(is_snake("x2"));
        assert!(!is_snake("accountId"));
        assert!(!is_snake("a__b"));
        assert!(!is_snake("a_"));
        assert_eq!(to_snake("accountId"), "account_id");
        assert_eq!(to_snake("parseHTTPBody"), "parse_http_body");
        assert_eq!(to_snake("a__b_"), "a_b");
        assert_eq!(to_snake("toU64"), "to_u64");
    }

    #[test]
    fn upper() {
        assert!(is_pascal("TransferError"));
        assert!(is_pascal("U64"));
        assert!(is_upper_snake("MAX_SIZE"));
        assert!(is_upper_snake("U64"));
        assert!(!is_pascal("My_Type") && !is_upper_snake("My_Type"));
        assert_eq!(fix_upper("My_type"), "MyType");
        assert_eq!(fix_upper("MAX__SIZE_"), "MAX_SIZE");
    }
}
