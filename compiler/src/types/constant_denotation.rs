use crate::modules::module_id::ModuleId;
use crate::names::declaration_id::DeclarationId;
use crate::names::declared_kind::DeclaredKind;
use crate::names::imported_module::ImportedModule;
use crate::names::meaning::Meaning;
use crate::names::program_names::ProgramNames;
use crate::parsed_source::ParsedSource;
use crate::syntax::expression_id::ExpressionId;
use crate::syntax::expression_kind::ExpressionKind;

pub enum ConstantDenotation {
    Constant(DeclarationId),
    Unknown,
    NoConstant,
}

pub fn constant_denoted_by(
    names: &ProgramNames,
    module: ModuleId,
    parsed: &ParsedSource,
    id: ExpressionId,
) -> ConstantDenotation {
    let expression = parsed.tree.expression(id);
    match &expression.kind {
        ExpressionKind::Name => {
            constant_declared_in(names, module, parsed.source.text_of(expression.span))
        }
        ExpressionKind::Member { object, name } => {
            let object = parsed.tree.expression(*object);
            if !matches!(object.kind, ExpressionKind::Name) {
                return ConstantDenotation::NoConstant;
            }
            let object_name = parsed.source.text_of(object.span);
            let Some(import) = names.module(module).imports.get(object_name) else {
                return ConstantDenotation::NoConstant;
            };
            match import.meaning {
                Meaning::Module(ImportedModule::Program(imported)) => {
                    constant_declared_in(names, imported, parsed.source.text_of(*name))
                }
                Meaning::Unknown => ConstantDenotation::Unknown,
                _ => ConstantDenotation::NoConstant,
            }
        }
        _ => ConstantDenotation::NoConstant,
    }
}

fn constant_declared_in(names: &ProgramNames, module: ModuleId, name: &str) -> ConstantDenotation {
    let own_names = names.module(module);
    let Some(declaration) = own_names.declarations.get(name) else {
        return ConstantDenotation::NoConstant;
    };
    if declaration.is_ambiguous {
        return ConstantDenotation::Unknown;
    }
    match own_names.declared[declaration.first].kind {
        DeclaredKind::Constant => ConstantDenotation::Constant(DeclarationId {
            module,
            index: declaration.first,
        }),
        _ => ConstantDenotation::NoConstant,
    }
}
