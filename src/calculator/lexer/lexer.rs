use crate::calculator::lexer::*;
use crate::calculator::utils::*;

pub fn lex(src: &str) -> Result<Vec<PositionedToken>, (String, Position)> {
    let mut tokens = Vec::new();
    let mut token_accumulator = String::new();
    let mut token_position = Position::new(1);
    let mut actual_position = Position::new(1);
    let mut chars = src.chars().peekable();

    while let Some(ch) = chars.next() {
        if token_accumulator.is_empty() {
            token_position.column = actual_position.column;
        }

        match ch {
            '0'..='9' | '.' => {
                token_accumulator.push(ch);
            }
            '+' | '-' | '*' | '/' | '^' => {
                if !token_accumulator.is_empty() {
                    match PositionedToken::from_string(token_accumulator.clone(), token_position) {
                        Ok(ptoken) => tokens.push(ptoken),
                        Err(err) => return Err((err, token_position)),
                    }
                    token_accumulator.clear();
                }
                let operator = match Token::from_string(&ch.to_string()) {
                    Ok(op) => op,
                    Err(err) => return Err((err, token_position)),
                };
                tokens.push(PositionedToken { token: operator, position: token_position });
            }
            '(' => {
                if !token_accumulator.is_empty() {
                    match PositionedToken::from_string(token_accumulator.clone(), token_position) {
                        Ok(ptoken) => tokens.push(ptoken),
                        Err(err) => return Err((err, token_position)),
                    }
                    token_accumulator.clear();
                }
                tokens.push(PositionedToken { token: Token::LeftParenthesis, position: token_position });
            }
            ')' => {
                if !token_accumulator.is_empty() {
                    match PositionedToken::from_string(token_accumulator.clone(), token_position) {
                        Ok(ptoken) => tokens.push(ptoken),
                        Err(err) => return Err((err, token_position)),
                    }
                    token_accumulator.clear();
                }
                tokens.push(PositionedToken { token: Token::RightParenthesis, position: token_position });
            }
            ' ' => {
                if !token_accumulator.is_empty() {
                    match PositionedToken::from_string(token_accumulator.clone(), token_position) {
                        Ok(ptoken) => tokens.push(ptoken),
                        Err(err) => return Err((err, token_position)),
                    }
                    token_accumulator.clear();
                }
                
                actual_position.column += 1;
                
            }
            _ => return Err((format!("Unexpected character: '{}'", ch), actual_position.clone())),
        }
    }
    if !token_accumulator.is_empty() {
        match PositionedToken::from_string(token_accumulator, token_position) {
            Ok(ptoken) => tokens.push(ptoken),
            Err(err) => return Err((err, token_position)),
        }
    }
    Ok(tokens)
}