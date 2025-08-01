use crate::calculator::utils::*;
use crate::calculator::lexer::*;

#[derive(Debug, Clone)]
pub enum Expression {
    Number(f64),
    BinaryOperation {
        operator: Operator,
        left: Box<Expression>,
        right: Box<Expression>,
    }
}

impl Expression {
    pub fn parse_expression(ptokens: &mut impl Iterator<Item = PositionedToken>, bp: u8) -> Result<Expression, (String, Position)> {
        let mut left: Expression = match ptokens.next() {
            Some(ptkn) => match ptkn.token {
                Token::Number(v) => Expression::Number(v),
                Token::LeftParenthesis => {
                    match Expression::parse_expression(ptokens, 0) {
                        Ok(expr) => expr,
                        Err(err) => return Err(err),
                    }
                }
                _ => return Err(("Unexpected token".to_string(), ptkn.position)),
            }
            None => return Err(("Unexpected end of input".to_string(), Position::new_test())),
        };
        loop {
            let oper = match ptokens.next() {
                Some(ptkn) => match ptkn.token {
                    Token::Operator(op) => op,
                    Token::RightParenthesis => break,
                    tkn => return Err((format!("Expected operator or right parenthesis: {:?}", tkn), ptkn.position)),
                }
                None => break,
            };
            let (left_bp, right_bp) = Token::operator_binding_power(oper);
            if left_bp < bp {
                break;
            }
            let right = match Expression::parse_expression(ptokens, right_bp) {
                Ok(expr) => expr,
                Err(err) => return Err(err),
            };
            left = Expression::BinaryOperation {
                operator: oper,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    pub fn evaluate(&self) -> f64 {
        match self {
            Expression::Number(v) 
                => *v,
            Expression::BinaryOperation { operator, left, right } 
                => {
                    let left_value = left.evaluate();
                    let right_value = right.evaluate();
                    match operator {
                        Operator::Plus => left_value + right_value,
                        Operator::Minus => left_value - right_value,
                        Operator::Multiply => left_value * right_value,
                        Operator::Divide => left_value / right_value,
                        Operator::Power => left_value.powf(right_value),
                    }
                }
        }
    }
}