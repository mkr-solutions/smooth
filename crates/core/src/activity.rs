//! How a line the user wrote for a button becomes a program and what it gets.

/// A line as the user writes it for a button, as the program to start and what to pass to it. An address, or a path
/// that is there even with spaces in it, is all program.
pub fn command(line: &str, exists: impl Fn(&str) -> bool) -> (String, String) {
    let line = line.trim();
    if let Some(rest) = line.strip_prefix('"') {
        if let Some((program, args)) = rest.split_once('"') {
            return (program.to_string(), args.trim().to_string());
        }
    }
    if line.contains("://") || exists(line) {
        return (line.to_string(), String::new());
    }
    match line.split_once(char::is_whitespace) {
        Some((program, args)) => (program.to_string(), args.trim().to_string()),
        None => (line.to_string(), String::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_a_program_and_what_it_gets() {
        let none = |_: &str| false;
        assert_eq!(command("notepad.exe C:\\a b.txt", none), ("notepad.exe".into(), "C:\\a b.txt".into()));
        assert_eq!(command("\"C:\\Program Files\\x.exe\" --go now", none), ("C:\\Program Files\\x.exe".into(), "--go now".into()));
        assert_eq!(command("https://example.com/a b", none), ("https://example.com/a b".into(), String::new()));
        assert_eq!(command("C:\\My Files\\notes.txt", |p| p.ends_with("notes.txt")), ("C:\\My Files\\notes.txt".into(), String::new()));
        assert_eq!(command("  ms-settings:display ", none), ("ms-settings:display".into(), String::new()));
    }
}
