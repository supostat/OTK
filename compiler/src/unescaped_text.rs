pub fn unescaped_text(text: &str) -> String {
    let mut unescaped = String::new();
    let mut is_escaped = false;
    for character in text.chars() {
        if is_escaped {
            unescaped.push(character_of_escape(character));
            is_escaped = false;
        } else if character == '\\' {
            is_escaped = true;
        } else {
            unescaped.push(character);
        }
    }
    unescaped
}

fn character_of_escape(letter: char) -> char {
    match letter {
        'n' => '\n',
        't' => '\t',
        'r' => '\r',
        '0' => '\0',
        _ => letter,
    }
}
