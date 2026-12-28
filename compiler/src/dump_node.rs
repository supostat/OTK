use crate::dump_child::DumpChild;

const MAXIMUM_WIDTH: usize = 100;
const INDENTATION_STEP: usize = 2;

pub struct DumpNode {
    head: &'static str,
    children: Vec<DumpChild>,
    width: usize,
}

impl DumpNode {
    pub fn new(head: &'static str) -> DumpNode {
        DumpNode {
            head,
            children: Vec::new(),
            width: "()".len() + head.len(),
        }
    }

    pub fn atom(mut self, text: &str) -> DumpNode {
        self.width += " ".len() + text.chars().count();
        self.children.push(DumpChild::Atom(String::from(text)));
        self
    }

    pub fn node(mut self, node: DumpNode) -> DumpNode {
        self.width += " ".len() + node.width;
        self.children.push(DumpChild::Node(node));
        self
    }

    pub fn nodes(mut self, nodes: Vec<DumpNode>) -> DumpNode {
        for node in nodes {
            self = self.node(node);
        }
        self
    }

    pub fn render(&self, indentation: usize, output: &mut String) {
        let fits_on_one_line = indentation + self.width <= MAXIMUM_WIDTH;
        let child_indentation = indentation + INDENTATION_STEP;
        let line_break = format!("\n{}", " ".repeat(child_indentation));
        let mut separator = " ";
        output.push('(');
        output.push_str(self.head);
        for child in &self.children {
            match child {
                DumpChild::Atom(text) => {
                    output.push_str(separator);
                    output.push_str(text);
                }
                DumpChild::Node(node) => {
                    if !fits_on_one_line {
                        separator = &line_break;
                    }
                    output.push_str(separator);
                    node.render(child_indentation, output);
                }
            }
        }
        output.push(')');
    }
}
