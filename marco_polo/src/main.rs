use std::io::{self, Write};

fn response(input: &str) -> &'static str {
    if input.trim().eq_ignore_ascii_case("marco") {
        "Polo!"
    } else {
        "What's your name?"
    }
}

fn main() -> io::Result<()> {
    print!("Enter a name: ");
    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;

    println!("{}", response(&input));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::response;

    #[test]
    fn marco_returns_polo() {
        assert_eq!(response("marco\n"), "Polo!");
        assert_eq!(response("Marco"), "Polo!");
    }

    #[test]
    fn other_names_ask_for_the_name() {
        assert_eq!(response("Shahid"), "What's your name?");
    }
}
