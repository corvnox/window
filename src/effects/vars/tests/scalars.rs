// SPDX-License-Identifier: GPL-3.0-or-later

use crate::effects::vars::*;

#[test]
fn parses_scalar_var_types() {
    assert_eq!(
        parse_var_value(VarType::Float, " 1.25 "),
        Ok(VarValue::Float(1.25))
    );
    assert_eq!(
        parse_var_value(VarType::Float, "-0.5"),
        Ok(VarValue::Float(-0.5))
    );
    assert_eq!(parse_var_value(VarType::Int, "-42"), Ok(VarValue::Int(-42)));
    assert_eq!(parse_var_value(VarType::Uint, "42"), Ok(VarValue::Uint(42)));
    assert_eq!(
        parse_var_value(VarType::Bool, "true"),
        Ok(VarValue::Bool(true))
    );
    assert_eq!(
        parse_var_value(VarType::Bool, "false"),
        Ok(VarValue::Bool(false))
    );
}

#[test]
fn rejects_bad_scalar_values() {
    assert!(parse_var_value(VarType::Float, "NaN").is_err());
    assert!(parse_var_value(VarType::Float, "inf").is_err());
    assert!(parse_var_value(VarType::Float, "-inf").is_err());
    assert!(parse_var_value(VarType::Float, "abc").is_err());
    assert!(parse_var_value(VarType::Float, "").is_err());
    assert!(parse_var_value(VarType::Int, "1.5").is_err());
    assert!(parse_var_value(VarType::Int, "999999999999").is_err());
    assert!(parse_var_value(VarType::Uint, "-1").is_err());
    assert!(parse_var_value(VarType::Bool, "yes").is_err());
}
