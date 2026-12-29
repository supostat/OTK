#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Effect {
    Env,
    Fs,
    Io,
    Net,
    Proc,
    Rand,
    Time,
}

impl Effect {
    pub const ALL: [Effect; 7] = [
        Effect::Env,
        Effect::Fs,
        Effect::Io,
        Effect::Net,
        Effect::Proc,
        Effect::Rand,
        Effect::Time,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Effect::Env => "env",
            Effect::Fs => "fs",
            Effect::Io => "io",
            Effect::Net => "net",
            Effect::Proc => "proc",
            Effect::Rand => "rand",
            Effect::Time => "time",
        }
    }

    pub fn of_name(name: &str) -> Option<Effect> {
        Effect::ALL.into_iter().find(|effect| effect.name() == name)
    }
}
