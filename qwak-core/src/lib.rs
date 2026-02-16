pub fn get_core_message() -> String {
    "Hello from Qwak Core!".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_core_message() {
        assert_eq!(get_core_message(), "Hello from Qwak Core!");
    }
}
