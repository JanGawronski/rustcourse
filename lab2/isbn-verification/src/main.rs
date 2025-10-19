fn verify_isbn(isbn: &str) -> bool {
    let isbn = isbn.replace("-", "");
    if isbn.len() != 10 {
        return false;
    }
    let mut sum = 0;
    for (i, c) in isbn.chars().enumerate() {
        if !c.is_digit(10) && !(c == 'X' && i == 9) {
            return false;
        }

        let value = if c == 'X' && i == 9 {
            10
        } else {
            c.to_digit(10).unwrap()
        };
        sum += value * (10 - i as u32);
    }
    sum % 11 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_verify_isbn() {
        assert!(verify_isbn("0-19-853453-1"));
    }}


fn main() {
    println!("Hello, world!");
}
