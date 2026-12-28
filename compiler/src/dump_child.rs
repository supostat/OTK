use crate::dump_node::DumpNode;

pub enum DumpChild {
    Atom(String),
    Node(DumpNode),
}
