use anyhow::{bail, Result};
use serde_json::{Map, Number, Value};
use std::fmt::Write as _;

pub fn to_vec(value: &Value) -> Result<Vec<u8>> {
    let mut out = String::new();
    write_value(&mut out, value)?;
    Ok(out.into_bytes())
}

fn write_value(out: &mut String, value: &Value) -> Result<()> {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(flag) => {
            if *flag {
                out.push_str("true");
            } else {
                out.push_str("false");
            }
        }
        Value::Number(number) => write_number(out, number)?,
        Value::String(string) => out.push_str(&serde_json::to_string(string)?),
        Value::Array(values) => {
            out.push('[');
            for (index, item) in values.iter().enumerate() {
                if index != 0 {
                    out.push(',');
                }
                write_value(out, item)?;
            }
            out.push(']');
        }
        Value::Object(map) => write_object(out, map)?,
    }
    Ok(())
}

fn write_object(out: &mut String, map: &Map<String, Value>) -> Result<()> {
    let mut keys = map.keys().collect::<Vec<_>>();
    keys.sort();

    out.push('{');
    for (index, key) in keys.iter().enumerate() {
        if index != 0 {
            out.push(',');
        }
        out.push_str(&serde_json::to_string(key)?);
        out.push(':');
        write_value(out, &map[*key])?;
    }
    out.push('}');
    Ok(())
}

fn write_number(out: &mut String, number: &Number) -> Result<()> {
    if number.is_i64() || number.is_u64() {
        write!(out, "{number}")?;
        return Ok(());
    }

    if let Some(value) = number.as_f64() {
        if !value.is_finite() {
            bail!("non-finite float is not supported by canonical_json");
        }
        if value.fract() == 0.0 {
            write!(out, "{value:.0}")?;
            return Ok(());
        }
    }

    bail!("floating-point JSON numbers are not supported by canonical_json")
}
