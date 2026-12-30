pub fn value_of<'line>(diagnostic: &'line str, key: &str) -> &'line str {
    let opening = format!("\"{key}\":");
    let (_, rest) = diagnostic.split_once(&opening).expect("the key");
    let (value, _) = rest.split_once(',').expect("another key after this one");
    value.trim_matches('"')
}
