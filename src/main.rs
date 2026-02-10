use std::collections::HashMap;
use std::fs::File;
use std::io;
use std::io::BufReader;
use std::io::Error;
use std::io::prelude::*;

fn print_temp(temp: &Vec<u8>) {
    match std::str::from_utf8(temp) {
        Ok(s) => println!("{s}"),
        Err(e) => println!("Invalid UTF-8: {e}"),
    }
}

enum ParseResult {
    Done(usize),
    NeedMore,
}
// fn contains_sequence(haystack: &[u8], needle: &[u8]) -> bool {
//     haystack.windows(needle.len()).any(|w| w == needle)
// }
#[derive(Eq, PartialEq, Debug)]
enum Value {
    Number(i32),
    Text(String),
    Bool(bool),
    Object(HashMap<String, Value>),
    Array(Vec<Value>),
    Null,
    None,
}

fn get_bool(temp: &[u8]) -> Option<Value> {
    match temp {
        b"true" => Some(Value::Bool(true)),
        b"false" => Some(Value::Bool(false)),
        _ => None,
    }
}

fn invalid_data(str: &str) -> std::io::Error {
    Error::new(io::ErrorKind::InvalidData, str)
}

fn parse_float(buf: &[u8]) -> Result<(), std::io::Error> {
    Err(invalid_data("parse_num not implemented"))
}

fn parse_num(buf: &[u8]) -> Result<(Value, usize), std::io::Error> {
    let mut consumed: usize = 0;
    if buf.is_empty() {
        return Err(invalid_data("parse_num passed empty buf"));
    }
    let mut value: i32 = 0;

    for &b in buf {
        if b == b'.' {
            parse_float(&buf)?;
        }
        if !b.is_ascii_digit() {
            return Err(invalid_data("non-digit"));
        }
        value = value.checked_mul(10).ok_or(invalid_data("overflow"))? + (b - b'0') as i32;
        consumed += 1;
    }

    Ok((Value::Number(value), consumed))
}

fn parse(buf: &[u8]) -> Result<ParseResult, std::io::Error> {
    let mut i = 0;
    let mut string_started = false;
    let mut temp: Vec<u8> = Vec::new();
    let mut map: HashMap<String, Value> = HashMap::new();
    let mut current_key: Option<String> = None;
    let mut number_started = false;

    while i < buf.len() {
        match buf[i] {
            b'/' => {
                if buf[i] == b'/' && i + 1 < buf.len() && buf[i + 1] == b'/' {
                    return Err(invalid_data(
                        "Invalid Syntax: JSON does not support comments (//)",
                    ));
                }
                i += 1;
            }

            b'{' => {
                println!("Object Started");
                i += 1;
            }
            b':' => {
                // println!("Seperator");
                i += 1;
            }
            b',' => {
                // println!("Comma");
                if number_started {
                    print_temp(&temp);
                    let (num, consumed) = parse_num(&temp)?;
                    i += consumed;
                    println!("num = {:?}", num);
                    map.insert(current_key.take().unwrap(), num);
                    current_key = None;
                    temp.clear();
                    number_started = false;
                }
                i += 1;
            }
            b'}' => {
                println!("Object Ended");
                i += 1;
            }
            b' ' => {
                if number_started {
                    print_temp(&temp);
                    let (num, consumed) = parse_num(&temp)?;
                    i += consumed;
                    println!("num = {:?}", num);
                    map.insert(current_key.take().unwrap(), num);
                    current_key = None;

                    temp.clear();
                    number_started = false;
                }
                i += 1;
            }
            b'\n' | b'\r' | b'\t' => {
                i += 1;
            }
            b'1' | b'2' | b'3' | b'4' | b'5' | b'6' | b'7' | b'8' | b'9' | b'0' => {
                if !number_started && buf[i] == b'0' && i < buf.len() - 1 && !buf[i + 1] == b'.' {
                    return Err(Error::new(
                        io::ErrorKind::InvalidData,
                        "Invalid Syntax: Starts with 0",
                    ));
                } else {
                    temp.push(buf[i]);
                    number_started = true;
                }
                i += 1;
            }
            b'"' => {
                if string_started {
                    // string just ended

                    if let Ok(s) = std::str::from_utf8(&temp) {
                        if current_key.is_none() {
                            current_key = Some(s.to_string());
                        } else {
                            map.insert(current_key.take().unwrap(), Value::Text(s.to_string()));
                            current_key = None;
                        }
                    } else {
                        println!("Invalid UTF-8");
                    }
                    temp.clear();
                    string_started = false;
                } else {
                    string_started = true;
                }

                i += 1;
            }

            _ => {
                // Stop if you need more context / data
                temp.push(buf[i]);
                if let Some(v) = get_bool(&temp) {
                    map.insert(current_key.take().unwrap(), v);
                    current_key = None;
                    temp.clear();
                }

                // print_temp(&temp);
                i += 1;
            }
        }
    }

    println!("map {map:?}");

    Ok(ParseResult::Done(i))
}
fn main() -> io::Result<()> {
    let f = File::open("test/test.json")?;
    let mut reader = BufReader::new(f);
    loop {
        let (result, consumed_if_more) = {
            let buf = reader.fill_buf()?;

            if buf.is_empty() {
                return Ok(()); // EOF
            }

            (parse(buf)?, buf.len())
        }; // buf is dropped here

        match result {
            ParseResult::Done(n) => {
                reader.consume(n);
                break;
            }
            ParseResult::NeedMore => {
                reader.consume(consumed_if_more);
            }
        }
    }

    Ok(())
}
