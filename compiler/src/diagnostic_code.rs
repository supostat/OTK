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
}
