use super::Parser;
use crate::diagnostic_code::DiagnosticCode;
use crate::source_file::SourceFile;
use crate::span::Span;
use crate::syntax::constant::Constant;
use crate::syntax::declaration::Declaration;
use crate::syntax::declaration_kind::DeclarationKind;
use crate::syntax::enumeration::Enumeration;
use crate::syntax::field::Field;
use crate::syntax::function::Function;
use crate::syntax::import::Import;
use crate::syntax::parameter::Parameter;
use crate::syntax::refinement::Refinement;
use crate::syntax::specification::Specification;
use crate::syntax::structure::Structure;
use crate::syntax::test_block::TestBlock;
use crate::syntax::type_id::TypeId;
use crate::syntax::variant::Variant;
use crate::syntax_error::SyntaxError;
use crate::text_segment::has_interpolation;
use crate::token_kind::TokenKind;

impl Parser {
    pub(super) fn parse_item(&mut self, source: &SourceFile) -> Result<(), SyntaxError> {
        self.open_delimiters = 0;
        self.condition_level = None;
        self.nesting = 0;
        self.deepest_nesting = 0;
        let documentation = self.parse_documentation(source);
        if self.kind() == TokenKind::KwImport {
            let import = self.parse_import(source)?;
            self.tree.imports.push(import);
        } else {
            let declaration = self.parse_declaration(source, documentation)?;
            self.tree.declarations.push(declaration);
        }
        self.end_line(source)
    }

    fn parse_import(&mut self, source: &SourceFile) -> Result<Import, SyntaxError> {
        let start = self.start();
        if !self.tree.declarations.is_empty() {
            return Err(SyntaxError {
                code: DiagnosticCode::ImportAfterDeclaration,
                offset: start,
                message: String::from("imports stand before all other declarations of a file"),
                fix: None,
            });
        }
        self.advance();
        let mut path = vec![self.expect(source, TokenKind::Ident, "a module name")?.span];
        while self.consume(TokenKind::Dot) {
            let segment = self.expect(source, TokenKind::Ident, "a module or type name")?;
            path.push(segment.span);
        }
        Ok(Import {
            path,
            span: self.span_from(start),
        })
    }

    fn parse_declaration(
        &mut self,
        source: &SourceFile,
        documentation: Vec<Span>,
    ) -> Result<Declaration, SyntaxError> {
        let start = self.start_with_documentation(&documentation);
        let specification = if self.kind() == TokenKind::At {
            Some(self.parse_specification(source)?)
        } else {
            None
        };
        let is_public = self.consume(TokenKind::KwPub);
        let kind = match self.kind() {
            TokenKind::KwFn => self.parse_function(source, specification)?,
            TokenKind::KwTest if !is_public => self.parse_test(source, specification)?,
            TokenKind::KwConst if specification.is_none() => self.parse_constant(source)?,
            TokenKind::KwStruct if specification.is_none() => self.parse_structure(source)?,
            TokenKind::KwEnum if specification.is_none() => self.parse_enumeration(source)?,
            TokenKind::KwType if specification.is_none() => self.parse_refinement(source)?,
            _ => {
                let expected = match (specification.is_some(), is_public) {
                    (true, true) => "a function",
                    (true, false) => "a function or a test",
                    (false, true) => "a constant, a type or a function",
                    (false, false) if documentation.is_empty() => "a declaration",
                    (false, false) => "a declaration after its documentation comment",
                };
                return Err(self.unexpected(source, expected));
            }
        };
        Ok(Declaration {
            documentation,
            is_public,
            kind,
            span: self.span_from(start),
        })
    }

    fn parse_constant(&mut self, source: &SourceFile) -> Result<DeclarationKind, SyntaxError> {
        self.advance();
        let name = self
            .expect(source, TokenKind::Ident, "a constant name")?
            .span;
        let declared_type = self.parse_declared_type(source)?;
        self.expect(source, TokenKind::Assign, "`=`")?;
        let value = self.parse_expression(source)?;
        Ok(DeclarationKind::Constant(Constant {
            name,
            declared_type,
            value,
        }))
    }

    fn parse_structure(&mut self, source: &SourceFile) -> Result<DeclarationKind, SyntaxError> {
        self.advance();
        let name = self.expect(source, TokenKind::Ident, "a struct name")?.span;
        let mut fields = Vec::new();
        let body_start = self.expect(source, TokenKind::LBrace, "`{`")?.span.start;
        while !self.consume(TokenKind::RBrace) {
            fields.push(self.parse_field(source)?);
            self.separate(source, TokenKind::RBrace, "`,` or `}`")?;
        }
        Ok(DeclarationKind::Structure(Structure {
            name,
            fields,
            body: self.span_from(body_start),
        }))
    }

    fn parse_field(&mut self, source: &SourceFile) -> Result<Field, SyntaxError> {
        let documentation = self.parse_documentation(source);
        let start = self.start_with_documentation(&documentation);
        let name = self
            .expect(source, TokenKind::Ident, "a field name or `}`")?
            .span;
        let declared_type = self.parse_declared_type(source)?;
        Ok(Field {
            documentation,
            name,
            declared_type,
            span: self.span_from(start),
        })
    }

    fn parse_enumeration(&mut self, source: &SourceFile) -> Result<DeclarationKind, SyntaxError> {
        self.advance();
        let name = self.expect(source, TokenKind::Ident, "an enum name")?.span;
        let mut variants = Vec::new();
        let body_start = self.expect(source, TokenKind::LBrace, "`{`")?.span.start;
        while !self.consume(TokenKind::RBrace) {
            variants.push(self.parse_variant(source)?);
            self.separate(source, TokenKind::RBrace, "`,` or `}`")?;
        }
        if variants.is_empty() {
            self.errors.push(empty_enum(source, name));
        }
        Ok(DeclarationKind::Enumeration(Enumeration {
            name,
            variants,
            body: self.span_from(body_start),
        }))
    }

    fn parse_variant(&mut self, source: &SourceFile) -> Result<Variant, SyntaxError> {
        let documentation = self.parse_documentation(source);
        let start = self.start_with_documentation(&documentation);
        let name = self
            .expect(source, TokenKind::Ident, "a variant name or `}`")?
            .span;
        let mut payload = Vec::new();
        if self.consume(TokenKind::LParen) {
            loop {
                payload.push(self.parse_type(source)?);
                self.separate(source, TokenKind::RParen, "`,` or `)`")?;
                if self.consume(TokenKind::RParen) {
                    break;
                }
            }
        }
        Ok(Variant {
            documentation,
            name,
            payload,
            span: self.span_from(start),
        })
    }

    fn parse_refinement(&mut self, source: &SourceFile) -> Result<DeclarationKind, SyntaxError> {
        self.advance();
        let name = self.expect(source, TokenKind::Ident, "a type name")?.span;
        self.expect(source, TokenKind::Assign, "`=`")?;
        let base = self.parse_type(source)?;
        self.expect(source, TokenKind::KwWhere, "`where`")?;
        let predicate = self.parse_expression(source)?;
        Ok(DeclarationKind::Refinement(Refinement {
            name,
            base,
            predicate,
        }))
    }

    fn parse_function(
        &mut self,
        source: &SourceFile,
        specification: Option<Specification>,
    ) -> Result<DeclarationKind, SyntaxError> {
        self.advance();
        let name = self
            .expect(source, TokenKind::Ident, "a function name")?
            .span;
        let mut parameters = Vec::new();
        let list_start = self.expect(source, TokenKind::LParen, "`(`")?.span.start;
        while !self.consume(TokenKind::RParen) {
            parameters.push(self.parse_parameter(source, parameters.is_empty())?);
            self.separate(source, TokenKind::RParen, "`,` or `)`")?;
        }
        let parameter_list = self.span_from(list_start);
        let result = if self.consume(TokenKind::Arrow) {
            Some(self.parse_type(source)?)
        } else if self.kind() == TokenKind::LBrace {
            None
        } else {
            return Err(self.unexpected(source, "`->` or `{`"));
        };
        let body = self.parse_block(source)?;
        Ok(DeclarationKind::Function(Function {
            name,
            specification,
            parameters,
            parameter_list,
            result,
            body,
        }))
    }

    fn parse_parameter(
        &mut self,
        source: &SourceFile,
        is_first: bool,
    ) -> Result<Parameter, SyntaxError> {
        let start = self.start();
        let mode = self.parse_passing_mode();
        let name = self.parse_parameter_name(source, is_first)?;
        let declared_type = self.parse_declared_type(source)?;
        Ok(Parameter {
            mode,
            name,
            declared_type,
            span: self.span_from(start),
        })
    }

    fn parse_parameter_name(
        &mut self,
        source: &SourceFile,
        is_first: bool,
    ) -> Result<Span, SyntaxError> {
        match self.kind() {
            TokenKind::Ident | TokenKind::Underscore => Ok(self.advance().span),
            TokenKind::KwSelf if is_first => Ok(self.advance().span),
            _ => Err(self.unexpected(source, "a parameter name")),
        }
    }

    fn parse_declared_type(&mut self, source: &SourceFile) -> Result<TypeId, SyntaxError> {
        self.expect(source, TokenKind::Colon, "`:` and a type")?;
        self.parse_type(source)
    }

    fn parse_test(
        &mut self,
        source: &SourceFile,
        specification: Option<Specification>,
    ) -> Result<DeclarationKind, SyntaxError> {
        self.advance();
        let name = self.expect(source, TokenKind::Text, "the name of the test as a string")?;
        if has_interpolation(self.lexed.segments_of(name)) {
            self.errors.push(interpolated_test_name(name.span.start));
        }
        let body = self.parse_block(source)?;
        Ok(DeclarationKind::Test(TestBlock {
            name: name.span,
            specification,
            body,
        }))
    }
}

fn empty_enum(source: &SourceFile, name: Span) -> SyntaxError {
    SyntaxError {
        code: DiagnosticCode::EmptyEnum,
        offset: name.start,
        message: format!(
            "the enum `{}` has no variants: an enum has at least one",
            source.text_of(name)
        ),
        fix: None,
    }
}

fn interpolated_test_name(offset: usize) -> SyntaxError {
    SyntaxError {
        code: DiagnosticCode::InterpolatedTestName,
        offset,
        message: String::from(
            "the name of a test is fixed text: it holds no interpolation `${...}`",
        ),
        fix: None,
    }
}
