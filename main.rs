fn parse_int(s: &str) -> Result<i32, String> {
    s.trim()
        .parse::<i32>()
        .map_err(|_| "not a number".to_string())
}

fn main() {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();
    match parse_int(&input) {
        Ok(n) => println!("ok: {}", n),
        Err(e) => println!("error: {}", e),
    }
}
