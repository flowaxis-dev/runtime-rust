pub fn greet(input: &str) -> Result<String, &'static str> {
    let name = input.trim();
    if name.is_empty() {
        return Err("name required");
    }
    Ok(format!("Hello {name}"))
}
