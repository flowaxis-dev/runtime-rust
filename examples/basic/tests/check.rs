#[path = "../app/greeting.rs"]
mod greeting;

#[test]
fn greeting_trims() {
    assert_eq!(greeting::greet(" Ada ").unwrap(), "Hello Ada");
}

#[test]
fn rejects_empty() {
    assert!(greeting::greet(" ").is_err());
}
