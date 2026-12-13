//! Built-in functions for Aether

use std::cell::RefCell;
use std::collections::HashSet;
use std::fmt::Write as _;
use std::rc::Rc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::{
    io_pool::{build_http_client_with_opts, HttpOptions},
    RuntimeError, Value,
};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use rand::Rng;
use serde_json::Value as JsonValue;

/// Built-in function: print(...values)
/// Prints values to stdout without a newline
pub fn builtin_print(args: &[Value]) -> Result<Value, RuntimeError> {
    for (i, arg) in args.iter().enumerate() {
        if i > 0 {
            print!(" ");
        }
        print!("{}", arg);
    }
    Ok(Value::Null)
}

/// Built-in function: println(...values)
/// Prints values to stdout with a newline
pub fn builtin_println(args: &[Value]) -> Result<Value, RuntimeError> {
    for (i, arg) in args.iter().enumerate() {
        if i > 0 {
            print!(" ");
        }
        print!("{}", arg);
    }
    println!();
    Ok(Value::Null)
}

/// Built-in function: len(collection)
/// Returns the length of a string or array
pub fn builtin_len(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }

    match &args[0] {
        Value::String(s) => Ok(Value::Int(s.len() as i64)),
        Value::Array(arr) => Ok(Value::Int(arr.borrow().len() as i64)),
        other => Err(RuntimeError::TypeError {
            expected: "string or array".to_string(),
            got: other.type_name().to_string(),
        }),
    }
}

/// Built-in function: join(array, separator)
/// Joins the string form of each element, separated by `separator`, in one pass.
///
/// @param args `[array, separator]`; a non-string separator is stringified
/// @return the joined string, or a type or arity error
pub fn builtin_join(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 2 {
        return Err(RuntimeError::ArityMismatch {
            expected: 2,
            got: args.len(),
        });
    }

    let Value::Array(items) = &args[0] else {
        return Err(RuntimeError::TypeError {
            expected: "array".to_string(),
            got: args[0].type_name().to_string(),
        });
    };

    let separator_owned;
    let separator: &str = match &args[1] {
        Value::String(s) => s.as_str(),
        other => {
            separator_owned = format!("{}", other);
            &separator_owned
        }
    };

    let mut out = String::new();
    for (index, item) in items.borrow().iter().enumerate() {
        if index > 0 {
            out.push_str(separator);
        }
        match item {
            Value::String(s) => out.push_str(s),
            other => {
                // Writing to a String cannot fail.
                let _ = write!(out, "{}", other);
            }
        }
    }
    Ok(Value::string(out))
}

/// Built-in function: type(value)
/// Returns the type name of a value as a string
pub fn builtin_type(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }

    Ok(Value::String(Rc::new(args[0].type_name().to_string())))
}

/// Built-in function: int(value)
/// Converts a value to an integer
pub fn builtin_int(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.is_empty() || args.len() > 2 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }

    // int(s, base) — parse string in given base
    if args.len() == 2 {
        let base = match &args[1] {
            Value::Int(b) if (2..=36).contains(b) => *b as u32,
            Value::Int(b) => {
                return Err(RuntimeError::InvalidOperation(format!(
                    "int() base must be between 2 and 36, got {}",
                    b
                )))
            }
            other => {
                return Err(RuntimeError::TypeError {
                    expected: "int".to_string(),
                    got: other.type_name().to_string(),
                })
            }
        };
        let s = match &args[0] {
            Value::String(s) => s.as_str(),
            other => {
                return Err(RuntimeError::TypeError {
                    expected: "string".to_string(),
                    got: other.type_name().to_string(),
                })
            }
        };
        let stripped = match base {
            16 => s
                .strip_prefix("0x")
                .or_else(|| s.strip_prefix("0X"))
                .unwrap_or(s),
            2 => s
                .strip_prefix("0b")
                .or_else(|| s.strip_prefix("0B"))
                .unwrap_or(s),
            8 => s
                .strip_prefix("0o")
                .or_else(|| s.strip_prefix("0O"))
                .unwrap_or(s),
            _ => s,
        };
        return i64::from_str_radix(stripped, base)
            .map(Value::Int)
            .map_err(|_| RuntimeError::ConversionError {
                from_type: "string".to_string(),
                to_type: "int".to_string(),
                value: s.to_string(),
            });
    }

    match &args[0] {
        Value::Int(n) => Ok(Value::Int(*n)),
        Value::Float(f) => Ok(Value::Int(*f as i64)),
        Value::String(s) => {
            s.parse::<i64>()
                .map(Value::Int)
                .map_err(|_| RuntimeError::ConversionError {
                    from_type: "string".to_string(),
                    to_type: "int".to_string(),
                    value: s.to_string(),
                })
        }
        Value::Bool(b) => Ok(Value::Int(if *b { 1 } else { 0 })),
        other => Err(RuntimeError::TypeError {
            expected: "number, string, or bool".to_string(),
            got: other.type_name().to_string(),
        }),
    }
}

/// Built-in function: format(fmt, ...args)
/// Renders a format string with `{}` / `{:spec}` placeholders.
pub fn builtin_format(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.is_empty() {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: 0,
        });
    }
    let fmt = match &args[0] {
        Value::String(s) => s.as_str(),
        other => {
            return Err(RuntimeError::TypeError {
                expected: "string".to_string(),
                got: other.type_name().to_string(),
            })
        }
    };
    let values = &args[1..];
    let chars: Vec<char> = fmt.chars().collect();
    let mut result = String::new();
    let mut arg_index = 0;
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '{' if chars.get(i + 1) == Some(&'{') => {
                result.push('{');
                i += 2;
            }
            '}' if chars.get(i + 1) == Some(&'}') => {
                result.push('}');
                i += 2;
            }
            '{' => {
                let start = i + 1;
                let end = chars[start..]
                    .iter()
                    .position(|&c| c == '}')
                    .map(|p| start + p)
                    .ok_or_else(|| {
                        RuntimeError::InvalidOperation(
                            "format() unclosed '{' in format string".to_string(),
                        )
                    })?;
                let spec: String = chars[start..end].iter().collect();
                let value = values.get(arg_index).ok_or_else(|| {
                    RuntimeError::InvalidOperation(format!(
                        "format() not enough arguments: placeholder {} needs an argument, only {} given",
                        arg_index + 1,
                        values.len()
                    ))
                })?;
                arg_index += 1;
                result.push_str(&format_placeholder(value, &spec)?);
                i = end + 1;
            }
            '}' => {
                return Err(RuntimeError::InvalidOperation(
                    "format() unmatched '}' in format string".to_string(),
                ))
            }
            c => {
                result.push(c);
                i += 1;
            }
        }
    }
    Ok(Value::string(result))
}

/// Renders one `{...}` placeholder body (without the braces) for `format()`.
fn format_placeholder(value: &Value, spec: &str) -> Result<String, RuntimeError> {
    if spec.is_empty() {
        return Ok(format!("{}", value));
    }
    let rest = spec.strip_prefix(':').ok_or_else(|| {
        RuntimeError::InvalidOperation(format!(
            "format() invalid placeholder '{{{}}}': expected '{{}}' or '{{:spec}}'",
            spec
        ))
    })?;
    let chars: Vec<char> = rest.chars().collect();
    let mut idx = 0;

    let mut fill = ' ';
    let mut align: Option<char> = None;
    if chars.len() >= 2 && matches!(chars[1], '<' | '>' | '^') {
        fill = chars[0];
        align = Some(chars[1]);
        idx = 2;
    } else if !chars.is_empty() && matches!(chars[0], '<' | '>' | '^') {
        align = Some(chars[0]);
        idx = 1;
    }

    let width_start = idx;
    while idx < chars.len() && chars[idx].is_ascii_digit() {
        idx += 1;
    }
    let width: usize = if idx > width_start {
        chars[width_start..idx]
            .iter()
            .collect::<String>()
            .parse()
            .unwrap_or(0)
    } else {
        0
    };

    let mut precision: Option<usize> = None;
    if chars.get(idx) == Some(&'.') {
        idx += 1;
        let prec_start = idx;
        while idx < chars.len() && chars[idx].is_ascii_digit() {
            idx += 1;
        }
        if idx == prec_start {
            return Err(RuntimeError::InvalidOperation(format!(
                "format() invalid precision in spec ':{}'",
                rest
            )));
        }
        precision = Some(
            chars[prec_start..idx]
                .iter()
                .collect::<String>()
                .parse()
                .unwrap_or(0),
        );
    }

    let type_char = chars.get(idx).copied();
    if type_char.is_some() {
        idx += 1;
    }
    if idx != chars.len() {
        return Err(RuntimeError::InvalidOperation(format!(
            "format() trailing characters in spec ':{}'",
            rest
        )));
    }

    let (body, is_numeric) = match type_char {
        Some('f') => (
            format!("{:.*}", precision.unwrap_or(6), as_f64(value)?),
            true,
        ),
        Some('d') => (as_i64(value)?.to_string(), true),
        Some('x') => (format!("{:x}", as_i64(value)?), true),
        Some('o') => (format!("{:o}", as_i64(value)?), true),
        Some('b') => (format!("{:b}", as_i64(value)?), true),
        Some('s') => (format!("{}", value), false),
        Some(other) => {
            return Err(RuntimeError::InvalidOperation(format!(
                "format() unknown type specifier '{}'",
                other
            )))
        }
        None => match value {
            Value::Float(_) if precision.is_some() => {
                (format!("{:.*}", precision.unwrap(), as_f64(value)?), true)
            }
            Value::Int(_) | Value::Float(_) => (format!("{}", value), true),
            _ => (format!("{}", value), false),
        },
    };

    let align = align.unwrap_or(if is_numeric { '>' } else { '<' });
    Ok(pad_to_width(&body, width, fill, align))
}

fn pad_to_width(s: &str, width: usize, fill: char, align: char) -> String {
    let len = s.chars().count();
    if len >= width {
        return s.to_string();
    }
    let total_pad = width - len;
    match align {
        '<' => format!("{}{}", s, fill.to_string().repeat(total_pad)),
        '^' => {
            let left = total_pad / 2;
            let right = total_pad - left;
            format!(
                "{}{}{}",
                fill.to_string().repeat(left),
                s,
                fill.to_string().repeat(right)
            )
        }
        _ => format!("{}{}", fill.to_string().repeat(total_pad), s),
    }
}

fn as_f64(value: &Value) -> Result<f64, RuntimeError> {
    match value {
        Value::Int(n) => Ok(*n as f64),
        Value::Float(f) => Ok(*f),
        other => Err(RuntimeError::TypeError {
            expected: "int or float".to_string(),
            got: other.type_name().to_string(),
        }),
    }
}

fn as_i64(value: &Value) -> Result<i64, RuntimeError> {
    match value {
        Value::Int(n) => Ok(*n),
        Value::Float(f) => Ok(*f as i64),
        other => Err(RuntimeError::TypeError {
            expected: "int".to_string(),
            got: other.type_name().to_string(),
        }),
    }
}

pub fn builtin_hex(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    match &args[0] {
        Value::Int(n) if *n < 0 => Ok(Value::string(format!("-0x{:x}", n.unsigned_abs()))),
        Value::Int(n) => Ok(Value::string(format!("0x{:x}", n))),
        other => Err(RuntimeError::TypeError {
            expected: "int".to_string(),
            got: other.type_name().to_string(),
        }),
    }
}

pub fn builtin_oct(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    match &args[0] {
        Value::Int(n) if *n < 0 => Ok(Value::string(format!("-0o{:o}", n.unsigned_abs()))),
        Value::Int(n) => Ok(Value::string(format!("0o{:o}", n))),
        other => Err(RuntimeError::TypeError {
            expected: "int".to_string(),
            got: other.type_name().to_string(),
        }),
    }
}

pub fn builtin_bin(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    match &args[0] {
        Value::Int(n) if *n < 0 => Ok(Value::string(format!("-0b{:b}", n.unsigned_abs()))),
        Value::Int(n) => Ok(Value::string(format!("0b{:b}", n))),
        other => Err(RuntimeError::TypeError {
            expected: "int".to_string(),
            got: other.type_name().to_string(),
        }),
    }
}

pub fn builtin_base64_encode(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    match &args[0] {
        Value::String(s) => Ok(Value::string(BASE64.encode(s.as_bytes()))),
        other => Err(RuntimeError::TypeError {
            expected: "string".to_string(),
            got: other.type_name().to_string(),
        }),
    }
}

pub fn builtin_base64_decode(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    match &args[0] {
        Value::String(s) => {
            let bytes = BASE64
                .decode(s.as_bytes())
                .map_err(|e| RuntimeError::InvalidOperation(format!("base64_decode: {}", e)))?;
            let decoded = String::from_utf8(bytes)
                .map_err(|e| RuntimeError::InvalidOperation(format!("base64_decode: {}", e)))?;
            Ok(Value::string(decoded))
        }
        other => Err(RuntimeError::TypeError {
            expected: "string".to_string(),
            got: other.type_name().to_string(),
        }),
    }
}

/// Built-in function: float(value)
/// Converts a value to a float
pub fn builtin_float(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }

    match &args[0] {
        Value::Int(n) => Ok(Value::Float(*n as f64)),
        Value::Float(f) => Ok(Value::Float(*f)),
        Value::String(s) => {
            s.parse::<f64>()
                .map(Value::Float)
                .map_err(|_| RuntimeError::ConversionError {
                    from_type: "string".to_string(),
                    to_type: "float".to_string(),
                    value: s.to_string(),
                })
        }
        Value::Bool(b) => Ok(Value::Float(if *b { 1.0 } else { 0.0 })),
        other => Err(RuntimeError::TypeError {
            expected: "number, string, or bool".to_string(),
            got: other.type_name().to_string(),
        }),
    }
}

/// Built-in function: str(value)
/// Converts a value to a string
pub fn builtin_str(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }

    Ok(Value::String(Rc::new(format!("{}", args[0]))))
}

/// Built-in function: bool(value)
/// Converts a value to a boolean using truthiness rules
pub fn builtin_bool(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }

    Ok(Value::Bool(args[0].is_truthy()))
}

/// Built-in function: read_file(path)
/// Reads a file and returns its contents as a string
pub fn builtin_read_file(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    let path = match &args[0] {
        Value::String(s) => s.as_ref().clone(),
        other => {
            return Err(RuntimeError::TypeError {
                expected: "string".to_string(),
                got: other.type_name().to_string(),
            })
        }
    };
    std::fs::read_to_string(&path)
        .map(Value::string)
        .map_err(|e| RuntimeError::IoError {
            operation: "read_file".to_string(),
            detail: format!("{}: {}", path, e),
        })
}

/// Built-in function: write_file(path, content)
/// Writes a string to a file, creating or overwriting it
pub fn builtin_write_file(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 2 {
        return Err(RuntimeError::ArityMismatch {
            expected: 2,
            got: args.len(),
        });
    }
    let path = match &args[0] {
        Value::String(s) => s.as_ref().clone(),
        other => {
            return Err(RuntimeError::TypeError {
                expected: "string".to_string(),
                got: other.type_name().to_string(),
            })
        }
    };
    let content = format!("{}", args[1]);
    std::fs::write(&path, content)
        .map(|_| Value::Null)
        .map_err(|e| RuntimeError::IoError {
            operation: "write_file".to_string(),
            detail: format!("{}: {}", path, e),
        })
}

/// Built-in function: read_lines(path)
/// Reads a file and returns an array of strings, one per line (newlines stripped)
pub fn builtin_read_lines(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    let path = match &args[0] {
        Value::String(s) => s.as_ref().clone(),
        other => {
            return Err(RuntimeError::TypeError {
                expected: "string".to_string(),
                got: other.type_name().to_string(),
            })
        }
    };
    let content = std::fs::read_to_string(&path).map_err(|e| RuntimeError::IoError {
        operation: "read_lines".to_string(),
        detail: format!("{}: {}", path, e),
    })?;
    let lines: Vec<Value> = content
        .lines()
        .map(|l| Value::string(l.to_string()))
        .collect();
    Ok(Value::array(lines))
}

/// Built-in function: append_file(path, content)
/// Appends a string to a file, creating it if it does not exist
pub fn builtin_append_file(args: &[Value]) -> Result<Value, RuntimeError> {
    use std::io::Write;
    if args.len() != 2 {
        return Err(RuntimeError::ArityMismatch {
            expected: 2,
            got: args.len(),
        });
    }
    let path = match &args[0] {
        Value::String(s) => s.as_ref().clone(),
        other => {
            return Err(RuntimeError::TypeError {
                expected: "string".to_string(),
                got: other.type_name().to_string(),
            })
        }
    };
    let content = format!("{}", args[1]);
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(&path)
        .map_err(|e| RuntimeError::IoError {
            operation: "append_file".to_string(),
            detail: format!("{}: {}", path, e),
        })?;
    file.write_all(content.as_bytes())
        .map(|_| Value::Null)
        .map_err(|e| RuntimeError::IoError {
            operation: "append_file".to_string(),
            detail: format!("{}: {}", path, e),
        })
}

/// Built-in function: file_exists(path) -> bool
pub fn builtin_file_exists(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    let path = match &args[0] {
        Value::String(s) => s.as_ref().clone(),
        other => {
            return Err(RuntimeError::TypeError {
                expected: "string".to_string(),
                got: other.type_name().to_string(),
            })
        }
    };
    match std::fs::metadata(&path) {
        Ok(_) => Ok(Value::Bool(true)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Value::Bool(false)),
        Err(e) => Err(RuntimeError::IoError {
            operation: "file_exists".to_string(),
            detail: format!("{}: {}", path, e),
        }),
    }
}

/// Built-in function: mkdir(path) — creates directory recursively
pub fn builtin_mkdir(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    let path = match &args[0] {
        Value::String(s) => s.as_ref().clone(),
        other => {
            return Err(RuntimeError::TypeError {
                expected: "string".to_string(),
                got: other.type_name().to_string(),
            })
        }
    };
    std::fs::create_dir_all(&path)
        .map(|_| Value::Null)
        .map_err(|e| RuntimeError::IoError {
            operation: "mkdir".to_string(),
            detail: format!("{}: {}", path, e),
        })
}

/// Built-in function: is_file(path) -> bool
pub fn builtin_is_file(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    let path = match &args[0] {
        Value::String(s) => s.as_ref().clone(),
        other => {
            return Err(RuntimeError::TypeError {
                expected: "string".to_string(),
                got: other.type_name().to_string(),
            })
        }
    };
    match std::fs::metadata(&path) {
        Ok(m) => Ok(Value::Bool(m.is_file())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Value::Bool(false)),
        Err(e) => Err(RuntimeError::IoError {
            operation: "is_file".to_string(),
            detail: format!("{}: {}", path, e),
        }),
    }
}

/// Built-in function: is_dir(path) -> bool
pub fn builtin_is_dir(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    let path = match &args[0] {
        Value::String(s) => s.as_ref().clone(),
        other => {
            return Err(RuntimeError::TypeError {
                expected: "string".to_string(),
                got: other.type_name().to_string(),
            })
        }
    };
    match std::fs::metadata(&path) {
        Ok(m) => Ok(Value::Bool(m.is_dir())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Value::Bool(false)),
        Err(e) => Err(RuntimeError::IoError {
            operation: "is_dir".to_string(),
            detail: format!("{}: {}", path, e),
        }),
    }
}

/// Built-in function: lines_iter(path) -> file_lines iterator
/// Returns a lazy iterator that reads one line at a time without loading the whole file
pub fn builtin_lines_iter(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    let path = match &args[0] {
        Value::String(s) => s.as_ref().clone(),
        other => {
            return Err(RuntimeError::TypeError {
                expected: "string".to_string(),
                got: other.type_name().to_string(),
            })
        }
    };
    Value::file_lines(&path)
}

/// Built-in function: read_bytes(path) -> array of ints (0–255)
pub fn builtin_read_bytes(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    let path = match &args[0] {
        Value::String(s) => s.as_ref().clone(),
        other => {
            return Err(RuntimeError::TypeError {
                expected: "string".to_string(),
                got: other.type_name().to_string(),
            })
        }
    };
    let bytes = std::fs::read(&path).map_err(|e| RuntimeError::IoError {
        operation: "read_bytes".to_string(),
        detail: format!("{}: {}", path, e),
    })?;
    let arr: Vec<Value> = bytes.iter().map(|&b| Value::Int(b as i64)).collect();
    Ok(Value::array(arr))
}

/// Built-in function: write_bytes(path, bytes_array)
/// Writes an array of ints (0–255) as raw bytes to a file
pub fn builtin_write_bytes(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 2 {
        return Err(RuntimeError::ArityMismatch {
            expected: 2,
            got: args.len(),
        });
    }
    let path = match &args[0] {
        Value::String(s) => s.as_ref().clone(),
        other => {
            return Err(RuntimeError::TypeError {
                expected: "string".to_string(),
                got: other.type_name().to_string(),
            })
        }
    };
    let elements = match &args[1] {
        Value::Array(a) => a.clone(),
        other => {
            return Err(RuntimeError::TypeError {
                expected: "array".to_string(),
                got: other.type_name().to_string(),
            })
        }
    };
    let elements_ref = elements.borrow();
    let mut bytes = Vec::with_capacity(elements_ref.len());
    for (i, v) in elements_ref.iter().enumerate() {
        match v {
            Value::Int(n) if *n >= 0 && *n <= 255 => bytes.push(*n as u8),
            Value::Int(n) => {
                return Err(RuntimeError::InvalidOperation(format!(
                    "write_bytes: byte at index {} is {} (must be 0–255)",
                    i, n
                )))
            }
            other => {
                return Err(RuntimeError::TypeError {
                    expected: "int (0–255)".to_string(),
                    got: other.type_name().to_string(),
                })
            }
        }
    }
    std::fs::write(&path, &bytes)
        .map(|_| Value::Null)
        .map_err(|e| RuntimeError::IoError {
            operation: "write_bytes".to_string(),
            detail: format!("{}: {}", path, e),
        })
}

/// Built-in function: list_dir(path) -> array of filenames (not full paths)
pub fn builtin_list_dir(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    let path = match &args[0] {
        Value::String(s) => s.as_ref().clone(),
        other => {
            return Err(RuntimeError::TypeError {
                expected: "string".to_string(),
                got: other.type_name().to_string(),
            })
        }
    };
    let entries = std::fs::read_dir(&path).map_err(|e| RuntimeError::IoError {
        operation: "list_dir".to_string(),
        detail: format!("{}: {}", path, e),
    })?;
    let mut names: Vec<Value> = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| RuntimeError::IoError {
            operation: "list_dir".to_string(),
            detail: format!("{}: {}", path, e),
        })?;
        let name = entry.file_name().to_string_lossy().into_owned();
        names.push(Value::string(name));
    }
    names.sort_by(|a, b| format!("{}", a).cmp(&format!("{}", b)));
    Ok(Value::array(names))
}

/// Built-in function: path_join(a, b) -> joined path string
pub fn builtin_path_join(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() < 2 {
        return Err(RuntimeError::ArityMismatch {
            expected: 2,
            got: args.len(),
        });
    }
    let mut path = std::path::PathBuf::new();
    for arg in args {
        match arg {
            Value::String(s) => path.push(s.as_ref().as_str()),
            other => {
                return Err(RuntimeError::TypeError {
                    expected: "string".to_string(),
                    got: other.type_name().to_string(),
                })
            }
        }
    }
    Ok(Value::string(path.to_string_lossy().into_owned()))
}

/// Built-in function: rename(src, dst) — move or rename a file/directory
pub fn builtin_rename(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 2 {
        return Err(RuntimeError::ArityMismatch {
            expected: 2,
            got: args.len(),
        });
    }
    let src = match &args[0] {
        Value::String(s) => s.as_ref().clone(),
        other => {
            return Err(RuntimeError::TypeError {
                expected: "string".to_string(),
                got: other.type_name().to_string(),
            })
        }
    };
    let dst = match &args[1] {
        Value::String(s) => s.as_ref().clone(),
        other => {
            return Err(RuntimeError::TypeError {
                expected: "string".to_string(),
                got: other.type_name().to_string(),
            })
        }
    };
    std::fs::rename(&src, &dst)
        .map(|_| Value::Null)
        .map_err(|e| RuntimeError::IoError {
            operation: "rename".to_string(),
            detail: format!("'{}' -> '{}': {}", src, dst, e),
        })
}

/// Built-in function: rm(path) — remove a file (use rmdir for directories)
pub fn builtin_rm(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    let path = match &args[0] {
        Value::String(s) => s.as_ref().clone(),
        other => {
            return Err(RuntimeError::TypeError {
                expected: "string".to_string(),
                got: other.type_name().to_string(),
            })
        }
    };
    std::fs::remove_file(&path)
        .map(|_| Value::Null)
        .map_err(|e| RuntimeError::IoError {
            operation: "rm".to_string(),
            detail: format!("{}: {}", path, e),
        })
}

/// Built-in function: input(prompt)
/// Reads a line from stdin, printing an optional prompt first
pub fn builtin_input(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() > 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    if let Some(prompt) = args.first() {
        print!("{}", prompt);
        use std::io::Write;
        std::io::stdout().flush().ok();
    }
    let mut line = String::new();
    std::io::stdin()
        .read_line(&mut line)
        .map_err(|e| RuntimeError::IoError {
            operation: "input".to_string(),
            detail: e.to_string(),
        })?;
    Ok(Value::string(
        line.trim_end_matches('\n')
            .trim_end_matches('\r')
            .to_string(),
    ))
}

/// Built-in function: json_parse(string) -> value
pub fn builtin_json_parse(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    let s = match &args[0] {
        Value::String(s) => s.as_ref().clone(),
        other => {
            return Err(RuntimeError::TypeError {
                expected: "string".to_string(),
                got: other.type_name().to_string(),
            })
        }
    };
    let json: JsonValue = serde_json::from_str(&s).map_err(|e| RuntimeError::ParseError {
        format: "JSON".to_string(),
        detail: e.to_string(),
    })?;
    json_to_value(json)
}

fn json_to_value(json: JsonValue) -> Result<Value, RuntimeError> {
    match json {
        JsonValue::Null => Ok(Value::Null),
        JsonValue::Bool(b) => Ok(Value::Bool(b)),
        JsonValue::Number(n) => {
            if let Some(i) = n.as_i64() {
                Ok(Value::Int(i))
            } else {
                Ok(Value::Float(n.as_f64().unwrap_or(0.0)))
            }
        }
        JsonValue::String(s) => Ok(Value::string(s)),
        JsonValue::Array(arr) => {
            let values: Result<Vec<Value>, RuntimeError> =
                arr.into_iter().map(json_to_value).collect();
            Ok(Value::array(values?))
        }
        JsonValue::Object(map) => {
            let pairs: Result<Vec<(Value, Value)>, RuntimeError> = map
                .into_iter()
                .map(|(k, v)| Ok((Value::string(k), json_to_value(v)?)))
                .collect();
            Ok(Value::dict(pairs?))
        }
    }
}

/// Built-in function: json_stringify(value) -> string
pub fn builtin_json_stringify(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    let json = value_to_json(&args[0])?;
    Ok(Value::string(json.to_string()))
}

fn value_to_json(value: &Value) -> Result<JsonValue, RuntimeError> {
    match value {
        Value::Null => Ok(JsonValue::Null),
        Value::Bool(b) => Ok(JsonValue::Bool(*b)),
        Value::Int(n) => Ok(JsonValue::Number((*n).into())),
        Value::Float(f) => serde_json::Number::from_f64(*f)
            .map(JsonValue::Number)
            .ok_or_else(|| RuntimeError::ParseError {
                format: "json".to_string(),
                detail: "cannot serialize non-finite float to JSON".to_string(),
            }),
        Value::String(s) => Ok(JsonValue::String(s.as_ref().clone())),
        Value::Array(arr) => {
            let values: Result<Vec<JsonValue>, RuntimeError> =
                arr.borrow().iter().map(value_to_json).collect();
            Ok(JsonValue::Array(values?))
        }
        Value::Dict(pairs) => {
            let mut map = serde_json::Map::new();
            for (k, v) in pairs.borrow().iter() {
                let key = match k {
                    Value::String(s) => s.as_ref().clone(),
                    other => {
                        return Err(RuntimeError::ParseError {
                            format: "json".to_string(),
                            detail: format!("dict key must be string, got {}", other.type_name()),
                        })
                    }
                };
                map.insert(key, value_to_json(v)?);
            }
            Ok(JsonValue::Object(map))
        }
        other => Err(RuntimeError::ParseError {
            format: "json".to_string(),
            detail: format!("cannot serialize {}", other.type_name()),
        }),
    }
}

/// Built-in function: clock() -> float
/// Returns seconds since Unix epoch as a float.
pub fn builtin_clock(args: &[Value]) -> Result<Value, RuntimeError> {
    if !args.is_empty() {
        return Err(RuntimeError::ArityMismatch {
            expected: 0,
            got: args.len(),
        });
    }
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_secs_f64();
    Ok(Value::Float(secs))
}

/// Built-in function: random()
/// Returns a random float in [0, 1)
pub fn builtin_random(args: &[Value]) -> Result<Value, RuntimeError> {
    if !args.is_empty() {
        return Err(RuntimeError::ArityMismatch {
            expected: 0,
            got: args.len(),
        });
    }
    Ok(Value::Float(rand::thread_rng().gen::<f64>()))
}

/// Built-in function: rand_int(n)
/// Returns a random int in [0, n)
pub fn builtin_rand_int(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    let n = match &args[0] {
        Value::Int(n) => *n,
        other => {
            return Err(RuntimeError::TypeError {
                expected: "int".to_string(),
                got: other.type_name().to_string(),
            })
        }
    };
    if n <= 0 {
        return Err(RuntimeError::InvalidOperation(format!(
            "rand_int() argument must be positive, got {}",
            n
        )));
    }
    Ok(Value::Int(rand::thread_rng().gen_range(0..n)))
}

/// Parse an optional config dict into `HttpOptions`.
/// Accepted keys: `timeout` (int seconds), `user_agent` (string).
pub fn parse_http_opts(val: &Value) -> Result<HttpOptions, RuntimeError> {
    let dict = match val {
        Value::Dict(p) => p.borrow().clone(),
        other => {
            return Err(RuntimeError::TypeError {
                expected: "dict".to_string(),
                got: other.type_name().to_string(),
            })
        }
    };

    let timeout_secs = match dict.get(&Value::string("timeout")) {
        Some(Value::Int(n)) => Some(*n as u64),
        Some(Value::Float(f)) => Some(*f as u64),
        Some(other) => {
            return Err(RuntimeError::TypeError {
                expected: "int".to_string(),
                got: other.type_name().to_string(),
            })
        }
        None => None,
    };
    let user_agent = match dict.get(&Value::string("user_agent")) {
        Some(Value::String(s)) => Some(s.as_ref().clone()),
        Some(other) => {
            return Err(RuntimeError::TypeError {
                expected: "string".to_string(),
                got: other.type_name().to_string(),
            })
        }
        None => None,
    };
    Ok(HttpOptions {
        timeout_secs,
        user_agent,
    })
}

fn parse_csv_inner(input: &str, delimiter: char) -> Vec<Vec<String>> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(ch);
            }
        } else if ch == '"' {
            in_quotes = true;
        } else if ch == delimiter {
            row.push(field.clone());
            field.clear();
        } else if ch == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            row.push(field.clone());
            field.clear();
            rows.push(row.clone());
            row.clear();
        } else if ch == '\n' {
            row.push(field.clone());
            field.clear();
            rows.push(row.clone());
            row.clear();
        } else {
            field.push(ch);
        }
    }

    row.push(field);
    if !row.iter().all(|s| s.is_empty()) || !rows.is_empty() {
        rows.push(row);
    }
    rows
}

fn stringify_csv_inner(rows: &[Value], delimiter: char) -> Result<String, RuntimeError> {
    let mut lines: Vec<String> = Vec::new();
    for row_val in rows {
        let fields = match row_val {
            Value::Array(rc) => rc.borrow().clone(),
            other => {
                return Err(RuntimeError::TypeError {
                    expected: "array".to_string(),
                    got: other.type_name().to_string(),
                })
            }
        };
        let mut parts: Vec<String> = Vec::new();
        for field in &fields {
            let s = format!("{}", field);
            let delim_str = delimiter.to_string();
            if s.contains(delimiter) || s.contains('"') || s.contains('\n') {
                parts.push(format!("\"{}\"", s.replace('"', "\"\"")));
            } else if s.contains(&delim_str) {
                parts.push(format!("\"{}\"", s));
            } else {
                parts.push(s);
            }
        }
        lines.push(parts.join(&delimiter.to_string()));
    }
    Ok(lines.join("\n"))
}

pub fn builtin_csv_parse(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.is_empty() || args.len() > 2 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    let input = match &args[0] {
        Value::String(s) => s.as_str(),
        other => {
            return Err(RuntimeError::TypeError {
                expected: "string".to_string(),
                got: other.type_name().to_string(),
            })
        }
    };
    let delimiter = if args.len() == 2 {
        match &args[1] {
            Value::String(s) if s.chars().count() == 1 => s.chars().next().unwrap(),
            Value::String(s) => {
                return Err(RuntimeError::InvalidOperation(format!(
                    "csv delimiter must be a single character, got {:?}",
                    s.as_str()
                )))
            }
            other => {
                return Err(RuntimeError::TypeError {
                    expected: "string".to_string(),
                    got: other.type_name().to_string(),
                })
            }
        }
    } else {
        ','
    };
    let rows = parse_csv_inner(input, delimiter);
    let value = Value::array(
        rows.into_iter()
            .map(|row| Value::array(row.into_iter().map(Value::string).collect()))
            .collect(),
    );
    Ok(value)
}

pub fn builtin_csv_stringify(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.is_empty() || args.len() > 2 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    let rows = match &args[0] {
        Value::Array(rc) => rc.borrow().clone(),
        other => {
            return Err(RuntimeError::TypeError {
                expected: "array".to_string(),
                got: other.type_name().to_string(),
            })
        }
    };
    let delimiter = if args.len() == 2 {
        match &args[1] {
            Value::String(s) if s.chars().count() == 1 => s.chars().next().unwrap(),
            Value::String(s) => {
                return Err(RuntimeError::InvalidOperation(format!(
                    "csv delimiter must be a single character, got {:?}",
                    s.as_str()
                )))
            }
            other => {
                return Err(RuntimeError::TypeError {
                    expected: "string".to_string(),
                    got: other.type_name().to_string(),
                })
            }
        }
    } else {
        ','
    };
    let result = stringify_csv_inner(&rows, delimiter)?;
    Ok(Value::string(result))
}

/// Built-in function: http_get(url [, opts]) -> string
pub fn builtin_http_get(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.is_empty() || args.len() > 2 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    let url = match &args[0] {
        Value::String(s) => s.as_ref().clone(),
        other => {
            return Err(RuntimeError::TypeError {
                expected: "string".to_string(),
                got: other.type_name().to_string(),
            })
        }
    };
    let opts = if args.len() == 2 {
        parse_http_opts(&args[1])?
    } else {
        HttpOptions::default()
    };
    let body = build_http_client_with_opts(&opts)
        .get(&url)
        .send()
        .map_err(|e| RuntimeError::HttpError {
            url: url.clone(),
            detail: e.to_string(),
        })?
        .text()
        .map_err(|e| RuntimeError::HttpError {
            url: url.clone(),
            detail: e.to_string(),
        })?;
    Ok(Value::string(body))
}

/// Built-in function: http_post(url, body [, opts]) -> string
pub fn builtin_http_post(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() < 2 || args.len() > 3 {
        return Err(RuntimeError::ArityMismatch {
            expected: 2,
            got: args.len(),
        });
    }
    let url = match &args[0] {
        Value::String(s) => s.as_ref().clone(),
        other => {
            return Err(RuntimeError::TypeError {
                expected: "string".to_string(),
                got: other.type_name().to_string(),
            })
        }
    };
    let body = format!("{}", args[1]);
    let opts = if args.len() == 3 {
        parse_http_opts(&args[2])?
    } else {
        HttpOptions::default()
    };
    let response_body = build_http_client_with_opts(&opts)
        .post(&url)
        .body(body)
        .send()
        .map_err(|e| RuntimeError::HttpError {
            url: url.clone(),
            detail: e.to_string(),
        })?
        .text()
        .map_err(|e| RuntimeError::HttpError {
            url: url.clone(),
            detail: e.to_string(),
        })?;
    Ok(Value::string(response_body))
}

/// Built-in function: sleep(seconds)
/// Pauses execution for the given number of seconds (int or float).
pub fn builtin_sleep(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    let secs = match &args[0] {
        Value::Int(n) => *n as f64,
        Value::Float(f) => *f,
        other => {
            return Err(RuntimeError::TypeError {
                expected: "int or float".to_string(),
                got: other.type_name().to_string(),
            })
        }
    };
    if secs > 0.0 {
        std::thread::sleep(Duration::from_secs_f64(secs));
    }
    Ok(Value::Null)
}

/// Built-in function: set(array)
/// Creates a set from an array (removes duplicates, only hashable values allowed)
pub fn builtin_set(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }

    match &args[0] {
        Value::Array(arr) => {
            // False positive: our Hash impl only hashes immutable data
            #[allow(clippy::mutable_key_type)]
            let mut set = HashSet::new();
            for value in arr.borrow().iter() {
                if !value.is_hashable() {
                    return Err(RuntimeError::TypeError {
                        expected: "hashable type (int, float, string, bool, null)".to_string(),
                        got: format!("{} (not hashable)", value.type_name()),
                    });
                }
                set.insert(value.clone());
            }
            Ok(Value::set(set))
        }
        other => Err(RuntimeError::TypeError {
            expected: "array".to_string(),
            got: other.type_name().to_string(),
        }),
    }
}

/// Built-in function: make_weak(val) -> weak
/// Returns a weak (non-owning) reference to an Instance, Array, or Dict.
/// Use this to break reference cycles that would otherwise leak memory.
pub fn builtin_make_weak(args: &[Value]) -> Result<Value, RuntimeError> {
    use crate::interpreter::value::WeakTarget;
    use std::rc::Rc;
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    match &args[0] {
        Value::Instance {
            type_name,
            fields,
            methods,
        } => Ok(Value::Weak(WeakTarget::Instance {
            type_name: type_name.clone(),
            fields: Rc::downgrade(fields),
            methods: methods.clone(),
        })),
        Value::Array(rc) => Ok(Value::Weak(WeakTarget::Array(Rc::downgrade(rc)))),
        Value::Dict(rc) => Ok(Value::Weak(WeakTarget::Dict(Rc::downgrade(rc)))),
        other => Err(RuntimeError::TypeError {
            expected: "instance, array, or dict".to_string(),
            got: other.type_name().to_string(),
        }),
    }
}

/// Built-in function: upgrade_weak(weak) -> value | null
/// Tries to upgrade a weak reference back to a strong one.
/// Returns null if the target has already been dropped.
pub fn builtin_upgrade_weak(args: &[Value]) -> Result<Value, RuntimeError> {
    use crate::interpreter::value::WeakTarget;
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    match &args[0] {
        Value::Weak(target) => match target {
            WeakTarget::Instance {
                type_name,
                fields,
                methods,
            } => match fields.upgrade() {
                Some(rc) => Ok(Value::Instance {
                    type_name: type_name.clone(),
                    fields: rc,
                    methods: methods.clone(),
                }),
                None => Ok(Value::Null),
            },
            WeakTarget::Array(w) => match w.upgrade() {
                Some(rc) => Ok(Value::Array(rc)),
                None => Ok(Value::Null),
            },
            WeakTarget::Dict(w) => match w.upgrade() {
                Some(rc) => Ok(Value::Dict(rc)),
                None => Ok(Value::Null),
            },
        },
        other => Err(RuntimeError::TypeError {
            expected: "weak".to_string(),
            got: other.type_name().to_string(),
        }),
    }
}

/// Built-in function: is_weak(val) -> bool
pub fn builtin_is_weak(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    Ok(Value::Bool(matches!(args[0], Value::Weak(_))))
}

/// Built-in function: id(val) -> int
/// Returns the Rc pointer address of a heap-allocated value as an integer.
/// Useful for distinguishing identity (same object) from equality (same contents).
pub fn builtin_id(args: &[Value]) -> Result<Value, RuntimeError> {
    use std::rc::Rc;
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    let addr: usize = match &args[0] {
        Value::Array(rc) => Rc::as_ptr(rc) as usize,
        Value::Dict(rc) => Rc::as_ptr(rc) as usize,
        Value::String(rc) => Rc::as_ptr(rc) as usize,
        Value::Instance { fields, .. } => Rc::as_ptr(fields) as usize,
        Value::Promise(rc) => Rc::as_ptr(rc) as usize,
        Value::Int(n) => *n as usize,
        Value::Float(f) => f.to_bits() as usize,
        Value::Bool(b) => *b as usize,
        Value::Null => 0,
        _ => 0,
    };
    Ok(Value::Int(addr as i64))
}

/// Depth-1 shallow copy: new outer container, inner elements share references.
/// Prevents infinite loops on circular structures.
fn shallow_copy(v: &Value) -> Value {
    match v {
        Value::Array(rc) => Value::array(rc.borrow().clone()),
        Value::Dict(rc) => Value::Dict(Rc::new(RefCell::new(rc.borrow().clone()))),
        Value::Instance {
            type_name,
            fields,
            methods,
        } => Value::Instance {
            type_name: type_name.clone(),
            fields: Rc::new(RefCell::new(fields.borrow().clone())),
            methods: Rc::clone(methods),
        },
        other => other.clone(),
    }
}

/// Built-in function: copy(val) -> val
/// Shallow (depth-1) copy: new outer container, inner elements share references.
pub fn builtin_copy(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    Ok(shallow_copy(&args[0]))
}

/// Built-in function: tcp_listen(addr [, opts]) -> tcp_server
///
/// Binds a TCP listener on `addr` (e.g. `"0.0.0.0:8080"`) and returns a
/// `tcp_server` value. The optional `opts` dict supports `{ "delimiter": "\n" }`
/// for framed line-mode.
pub fn builtin_tcp_listen(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.is_empty() || args.len() > 2 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    let addr = match &args[0] {
        Value::String(s) => s.as_str().to_string(),
        _ => {
            return Err(RuntimeError::TypeError {
                expected: "string".to_string(),
                got: args[0].type_name().to_string(),
            })
        }
    };

    let delimiter = if args.len() == 2 {
        match &args[1] {
            Value::Dict(pairs) => match pairs.borrow().get(&Value::string("delimiter")) {
                Some(Value::String(d)) => Some(d.as_str().to_string()),
                _ => None,
            },
            _ => {
                return Err(RuntimeError::TypeError {
                    expected: "dict".to_string(),
                    got: args[1].type_name().to_string(),
                })
            }
        }
    } else {
        None
    };

    use std::net::TcpListener;
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;

    let listener = TcpListener::bind(&addr).map_err(|e| {
        RuntimeError::InvalidOperation(format!("tcp_listen: cannot bind {}: {}", addr, e))
    })?;
    // mio requires a non-blocking socket
    listener.set_nonblocking(true).map_err(|e| {
        RuntimeError::InvalidOperation(format!("tcp_listen: set_nonblocking failed: {}", e))
    })?;

    use super::tcp::TcpServerState;
    use std::collections::HashMap;

    let state = TcpServerState {
        std_listener: Some(listener),
        cmd_tx: None,
        waker: None,
        shutdown: Arc::new(AtomicBool::new(false)),
        on_listen: None,
        on_connect: None,
        on_message: None,
        on_disconnect: None,
        on_error: None,
        on_timeout: None,
        delimiter,
        active_conns: HashMap::new(),
        closed: false,
    };
    Ok(Value::tcp_server(state))
}

/// Built-in function: tcp_connect(addr) -> tcp_connection
///
/// Returns a `tcp_connection` value for `addr`. The actual TCP connection is
/// established when `conn.start()` is called after the lifecycle handlers are
/// registered.
pub fn builtin_tcp_connect(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    let addr = match &args[0] {
        Value::String(s) => s.as_str().to_string(),
        _ => {
            return Err(RuntimeError::TypeError {
                expected: "string".to_string(),
                got: args[0].type_name().to_string(),
            })
        }
    };

    use super::tcp::TcpConnectionState;
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;

    let state = TcpConnectionState {
        conn_id: 0,
        addr,
        is_client: true,
        cmd_tx: None,
        waker: None,
        shutdown: Arc::new(AtomicBool::new(false)),
        on_connect: None,
        on_message: None,
        on_disconnect: None,
        on_error: None,
        on_timeout: None,
        closed: false,
    };
    Ok(Value::tcp_connection(state))
}

/// Built-in function: udp_bind(addr) -> udp_socket
///
/// Binds a UDP socket on `addr` and returns a `udp_socket` value.
/// The socket is ready to receive datagrams after `sock.listen()` is called.
pub fn builtin_udp_bind(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }
    let addr = match &args[0] {
        Value::String(s) => s.as_str().to_string(),
        _ => {
            return Err(RuntimeError::TypeError {
                expected: "string".to_string(),
                got: args[0].type_name().to_string(),
            })
        }
    };

    use super::udp::UdpSocketState;
    use std::net::UdpSocket;
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;

    let socket = UdpSocket::bind(&addr).map_err(|e| {
        RuntimeError::InvalidOperation(format!("udp_bind: cannot bind {}: {}", addr, e))
    })?;
    socket.set_nonblocking(true).map_err(|e| {
        RuntimeError::InvalidOperation(format!("udp_bind: set_nonblocking failed: {}", e))
    })?;

    let state = UdpSocketState {
        std_socket: Some(socket),
        cmd_tx: None,
        waker: None,
        shutdown: Arc::new(AtomicBool::new(false)),
        on_message: None,
        closed: false,
    };
    Ok(Value::udp_socket(state))
}

/// Built-in function: load_plugin(path)
/// Loads a compiled Rust shared library (.so/.dylib/.dll) and returns a plugin object
pub fn builtin_load_plugin(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::ArityMismatch {
            expected: 1,
            got: args.len(),
        });
    }

    let path = match &args[0] {
        Value::String(s) => s.as_str(),
        other => {
            return Err(RuntimeError::TypeError {
                expected: "string".to_string(),
                got: other.type_name().to_string(),
            });
        }
    };

    let plugin = super::plugin::Plugin::load(path)?;
    Ok(Value::Plugin(Rc::new(plugin)))
}
