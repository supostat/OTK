use crate::generated_function::GeneratedFunction;

impl GeneratedFunction {
    pub fn calls(&self, other: &GeneratedFunction) -> bool {
        let call = format!("{}(", other.name);
        self.text.match_indices(&call).any(|(start, _)| {
            let before = &self.text[..start];
            let is_a_whole_name = !before.ends_with(is_part_of_a_name);
            let follows_an_object = before.ends_with('.') && !before.ends_with("..");
            is_a_whole_name && !before.ends_with("fn ") && follows_an_object == other.is_method()
        })
    }

    fn is_method(&self) -> bool {
        let opening = format!("fn {}(", self.name);
        let (_, parameters) = self.text.split_once(&opening).expect("the signature");
        let first = parameters.trim_start();
        ["self: ", "mut self: ", "move self: "]
            .iter()
            .any(|receiver| first.starts_with(receiver))
    }
}

fn is_part_of_a_name(character: char) -> bool {
    character.is_ascii_alphanumeric() || character == '_'
}
