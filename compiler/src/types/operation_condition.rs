#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperationCondition {
    Always,
    IntegerArgument,
    SortableElement,
    CopyableValue,
    ClonableElement,
}
