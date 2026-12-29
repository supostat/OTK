macro_rules! catalogue_of_codes {
    ($($name:ident = $code:literal $kind:literal,)+) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum DiagnosticCode {
            $($name,)+
        }

        impl DiagnosticCode {
            pub const ALL: &[DiagnosticCode] = &[$(DiagnosticCode::$name,)+];

            pub fn code(self) -> &'static str {
                match self {
                    $(DiagnosticCode::$name => $code,)+
                }
            }

            pub fn kind(self) -> &'static str {
                match self {
                    $(DiagnosticCode::$name => $kind,)+
                }
            }
        }
    };
}

catalogue_of_codes! {
    UnexpectedCharacter = "E0001" "unexpected_character",
    UnterminatedString = "E0002" "unterminated_string",
    InvalidEscape = "E0003" "invalid_escape",
    InvalidByteLiteral = "E0004" "invalid_byte_literal",
    InvalidInterpolation = "E0005" "invalid_interpolation",
    IntegerOutOfRange = "E0006" "integer_out_of_range",
    MalformedNumber = "E0007" "malformed_number",
    InvalidUtf8 = "E0008" "invalid_utf8",
    UnexpectedToken = "E0101" "unexpected_token",
    ChainedComparison = "E0102" "chained_comparison",
    StructLiteralInCondition = "E0103" "struct_literal_in_condition",
    NestedPattern = "E0104" "nested_pattern",
    UnknownSpecKey = "E0105" "unknown_spec_key",
    MisplacedSpecKey = "E0106" "misplaced_spec_key",
    EmptySpec = "E0107" "empty_spec",
    ImportAfterDeclaration = "E0108" "import_after_declaration",
    InvalidAssignmentTarget = "E0109" "invalid_assignment_target",
    MisplacedDocumentation = "E0110" "misplaced_documentation",
    NestingTooDeep = "E0111" "nesting_too_deep",
    CompoundAssignment = "E0112" "compound_assignment",
    InvalidPatternLiteral = "E0113" "invalid_pattern_literal",
    InterpolatedTestName = "E0114" "interpolated_test_name",
    EmptyEnum = "E0115" "empty_enum",
    UnknownModule = "E0201" "unknown_module",
    UnknownImportedType = "E0202" "unknown_imported_type",
    ImportCycle = "E0203" "import_cycle",
    DuplicateName = "E0204" "duplicate_name",
    UnknownName = "E0205" "unknown_name",
    UnknownType = "E0206" "unknown_type",
    PrivateName = "E0207" "private_name",
    UnknownMember = "E0208" "unknown_member",
    TypeMismatch = "E0209" "type_mismatch",
    InvalidTypeArguments = "E0210" "invalid_type_arguments",
    RecursiveType = "E0211" "recursive_type",
    TypeNotInferred = "E0212" "type_not_inferred",
    UndefinedOperation = "E0213" "undefined_operation",
    NotCallable = "E0214" "not_callable",
    NotAValue = "E0215" "not_a_value",
    WrongArgumentCount = "E0216" "wrong_argument_count",
    MissingField = "E0217" "missing_field",
    NonExhaustiveMatch = "E0218" "non_exhaustive_match",
    InvalidPattern = "E0219" "invalid_pattern",
    MissingReturn = "E0220" "missing_return",
    MisplacedMethod = "E0221" "misplaced_method",
    InvalidConstant = "E0222" "invalid_constant",
    OutsideOfLoop = "E0223" "outside_of_loop",
    LiteralOutOfRange = "E0224" "literal_out_of_range",
    InvalidRefinementBase = "E0225" "invalid_refinement_base",
    EffectNotDeclared = "E0301" "effect_not_declared",
    UnknownEffect = "E0302" "unknown_effect",
    UnusedEffect = "E0303" "unused_effect",
    EffectInCondition = "E0304" "effect_in_condition",
    ErrorNotDeclared = "E0401" "error_not_declared",
    ErrorNotHandled = "E0402" "error_not_handled",
    UnusedError = "E0403" "unused_error",
    CallCannotFail = "E0404" "call_cannot_fail",
    NotACall = "E0405" "not_a_call",
    InvalidName = "E0701" "invalid_name",
    ShadowedName = "E0702" "shadowed_name",
    UnusedName = "E0703" "unused_name",
    UnusedValue = "E0704" "unused_value",
    WrongArgumentName = "E0705" "wrong_argument_name",
    UnreachableCode = "E0706" "unreachable_code",
}
