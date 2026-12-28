use crate::token_kind::TokenKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinaryOperator {
    Or,
    And,
    Equal,
    NotEqual,
    Less,
    LessOrEqual,
    Greater,
    GreaterOrEqual,
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
}

impl BinaryOperator {
    pub const LOWEST_PRECEDENCE: u8 = 1;
    const COMPARISON_PRECEDENCE: u8 = 3;

    pub fn of_token(kind: TokenKind) -> Option<BinaryOperator> {
        match kind {
            TokenKind::PipePipe => Some(BinaryOperator::Or),
            TokenKind::AmpAmp => Some(BinaryOperator::And),
            TokenKind::Eq => Some(BinaryOperator::Equal),
            TokenKind::NotEq => Some(BinaryOperator::NotEqual),
            TokenKind::Less => Some(BinaryOperator::Less),
            TokenKind::LessEq => Some(BinaryOperator::LessOrEqual),
            TokenKind::Greater => Some(BinaryOperator::Greater),
            TokenKind::GreaterEq => Some(BinaryOperator::GreaterOrEqual),
            TokenKind::Plus => Some(BinaryOperator::Add),
            TokenKind::Minus => Some(BinaryOperator::Subtract),
            TokenKind::Star => Some(BinaryOperator::Multiply),
            TokenKind::Slash => Some(BinaryOperator::Divide),
            TokenKind::Percent => Some(BinaryOperator::Remainder),
            _ => None,
        }
    }

    pub fn precedence(self) -> u8 {
        match self {
            BinaryOperator::Or => BinaryOperator::LOWEST_PRECEDENCE,
            BinaryOperator::And => 2,
            BinaryOperator::Equal
            | BinaryOperator::NotEqual
            | BinaryOperator::Less
            | BinaryOperator::LessOrEqual
            | BinaryOperator::Greater
            | BinaryOperator::GreaterOrEqual => BinaryOperator::COMPARISON_PRECEDENCE,
            BinaryOperator::Add | BinaryOperator::Subtract => 4,
            BinaryOperator::Multiply | BinaryOperator::Divide | BinaryOperator::Remainder => 5,
        }
    }

    pub fn is_comparison(self) -> bool {
        self.precedence() == BinaryOperator::COMPARISON_PRECEDENCE
    }

    pub fn is_arithmetic(self) -> bool {
        self.precedence() > BinaryOperator::COMPARISON_PRECEDENCE
    }

    pub fn symbol(self) -> &'static str {
        match self {
            BinaryOperator::Or => "||",
            BinaryOperator::And => "&&",
            BinaryOperator::Equal => "==",
            BinaryOperator::NotEqual => "!=",
            BinaryOperator::Less => "<",
            BinaryOperator::LessOrEqual => "<=",
            BinaryOperator::Greater => ">",
            BinaryOperator::GreaterOrEqual => ">=",
            BinaryOperator::Add => "+",
            BinaryOperator::Subtract => "-",
            BinaryOperator::Multiply => "*",
            BinaryOperator::Divide => "/",
            BinaryOperator::Remainder => "%",
        }
    }
}
