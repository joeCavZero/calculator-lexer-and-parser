use crate::calculator::utils::*;

#[derive(Debug, Clone, Copy)]
pub enum Operator {
    Plus,
    Minus,
    Multiply,
    Divide,
    Power,
}

#[derive(Debug, Clone)]
pub enum Token {
    Number(f64),
    Operator(Operator),
    LeftParenthesis,
    RightParenthesis,
}
impl Token {
    pub fn from_string(s: &String) -> Result<Token, String> {
        if let Ok(num) = s.parse::<f64>() {
            return Ok(Token::Number(num));
        }
        match s.as_str() {
            "+" => Ok(Token::Operator(Operator::Plus)),
            "-" => Ok(Token::Operator(Operator::Minus)),
            "*" => Ok(Token::Operator(Operator::Multiply)),
            "/" => Ok(Token::Operator(Operator::Divide)),
            "^" => Ok(Token::Operator(Operator::Power)),
            "(" => Ok(Token::LeftParenthesis),
            ")" => Ok(Token::RightParenthesis),
            _ => Err(format!("Unknown token: {}", s)),
        }
    }

    pub fn operator_binding_power(oper: Operator) -> (u8, u8) {
        match oper {
            Operator::Plus 
            | Operator::Minus 
                => (1, 2),
            Operator::Multiply 
            | Operator::Divide 
                => (3, 4),
            Operator::Power 
                => (5, 6),
        }
    }
}

pub struct PositionedToken {
    pub token: Token,
    pub position: Position,
}

impl PositionedToken {
    pub fn from_string(s: String, position: Position) -> Result<Self, String> {
        match Token::from_string(&s) {
            Ok(token) => Ok(PositionedToken { token, position }),
            Err(err) => Err(err),
        }
    }
    pub fn test_number(value: f64) -> Self {
        PositionedToken {
            token: Token::Number(value),
            position: Position::new_test(),
        }
    }

    pub fn test_operator(operator: Operator) -> Self {
        PositionedToken {
            token: Token::Operator(operator),
            position: Position::new_test(),
        }
    }

    pub fn test_right_parenthesis() -> Self {
        PositionedToken {
            token: Token::RightParenthesis,
            position: Position::new_test(),
        }
    }

    pub fn test_left_parenthesis() -> Self {
        PositionedToken {
            token: Token::LeftParenthesis,
            position: Position::new_test(),
        }
    }
}