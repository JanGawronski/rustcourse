use rand::Rng;

fn generate_password(length: usize, charsets: &[&str]) -> String {
    let mut chars = Vec::new();

    let lowercase = 'a'..='z';
    let uppercase = 'A'..='Z';
    let digits = '0'..='9';
    let symbols = "!@#$%^&*()_+-=[]{}|;:,.<>?".chars();

    if charsets.is_empty() {
        chars.extend(lowercase);
        chars.extend(uppercase);
        chars.extend(digits);
        chars.extend(symbols);
    } else {
        if charsets.contains(&"lowercase") {
            chars.extend(lowercase);
        }

        if charsets.contains(&"uppercase") {
            chars.extend(uppercase);
        }

        if charsets.contains(&"digits") {
            chars.extend(digits);
        }

        if charsets.contains(&"symbols") {
            chars.extend(symbols);
        }
    }

    let mut rng = rand::rng();
    
    (0..length).map(|_| chars[rng.random_range(0..chars.len())]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_length() {
        let password = generate_password(16, &["lowercase", "uppercase", "digits", "symbols"]);
        assert_eq!(password.len(), 16);
    }

    #[test]
    fn test_charsets() {
        let password = generate_password(100, &["lowercase", "digits"]);
        assert!(password.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()));
    }

    #[test]
    fn test_all_charsets() {
        let password = generate_password(100, &[]);
        assert!(password.chars().any(|c| c.is_ascii_lowercase()));
        assert!(password.chars().any(|c| c.is_ascii_uppercase()));
        assert!(password.chars().any(|c| c.is_ascii_digit()));
        assert!(password.chars().any(|c| "!@#$%^&*()_+-=[]{}|;:,.<>?".contains(c)));
    }
}

fn main() {
}
