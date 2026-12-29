use crate::syntax::passing_mode::PassingMode;
use crate::types::type_form::TypeForm;

pub struct BuiltInParameter {
    pub mode: PassingMode,
    pub name: &'static str,
    pub form: TypeForm,
}

impl BuiltInParameter {
    pub const fn read_only(name: &'static str, form: TypeForm) -> BuiltInParameter {
        BuiltInParameter {
            mode: PassingMode::ReadOnly,
            name,
            form,
        }
    }

    pub const fn mutable(name: &'static str, form: TypeForm) -> BuiltInParameter {
        BuiltInParameter {
            mode: PassingMode::Mutable,
            name,
            form,
        }
    }

    pub const fn moved(name: &'static str, form: TypeForm) -> BuiltInParameter {
        BuiltInParameter {
            mode: PassingMode::Move,
            name,
            form,
        }
    }
}
