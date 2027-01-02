pub struct GeneratedFunction {
    pub name: String,
    pub needs: Vec<String>,
    pub fails: Vec<String>,
    pub text: String,
}

pub fn functions_in(text: &str) -> Vec<GeneratedFunction> {
    let mut functions = Vec::new();
    for declaration in text.split("\n\n") {
        if let Some(name) = function_name(declaration) {
            functions.push(GeneratedFunction {
                name: String::from(name),
                needs: names_in_set(declaration, "needs: { "),
                fails: names_in_set(declaration, "fails: { "),
                text: String::from(declaration),
            });
        }
    }
    functions
}

fn function_name(declaration: &str) -> Option<&str> {
    for line in declaration.lines() {
        if let Some(signature) = line.trim_start_matches("pub ").strip_prefix("fn ") {
            return signature.split('(').next();
        }
    }
    None
}

fn names_in_set(declaration: &str, opening: &str) -> Vec<String> {
    let Some((_, rest)) = declaration.split_once(opening) else {
        return Vec::new();
    };
    let (names, _) = rest.split_once(" }").expect("the end of the set");
    names.split(", ").map(String::from).collect()
}
