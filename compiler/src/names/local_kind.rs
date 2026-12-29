use crate::names::name_kind::NameKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LocalKind {
    Parameter,
    MutableParameter,
    Variable,
    LoopVariable,
    PatternName,
    Implicit,
}

impl LocalKind {
    pub fn name_kind(self) -> NameKind {
        match self {
            LocalKind::Parameter | LocalKind::MutableParameter => NameKind::Parameter,
            LocalKind::Variable
            | LocalKind::LoopVariable
            | LocalKind::PatternName
            | LocalKind::Implicit => NameKind::Variable,
        }
    }

    pub fn noun(self) -> &'static str {
        match self {
            LocalKind::Parameter | LocalKind::MutableParameter => "parameter",
            LocalKind::Variable => "variable",
            LocalKind::LoopVariable => "loop variable",
            LocalKind::PatternName => "pattern name",
            LocalKind::Implicit => "implicit name",
        }
    }
}
