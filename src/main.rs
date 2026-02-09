use std::collections::HashMap;
use std::fs::File;
use std::io;
use std::io::BufReader;
use std::io::prelude::*;

// fn print_temp(temp: &Vec<u8>) {
//     match std::str::from_utf8(temp) {
//         Ok(s) => println!("{s}"),
//         Err(e) => println!("Invalid UTF-8: {e}"),
//     }
// }

// fn contains_sequence(haystack: &[u8], needle: &[u8]) -> bool {
//     haystack.windows(needle.len()).any(|w| w == needle)
// }
#[derive(Hash, Eq, PartialEq, Debug)]
enum Value {
    // Number(i32),
    Text(String),
    Bool(bool),
    // Null,
    // None,
}

fn get_bool(temp: &[u8]) -> Option<Value> {
    match temp {
        b"true" => Some(Value::Bool(true)),
        b"false" => Some(Value::Bool(false)),
        _ => None,
    }
}

fn parse_some(buf: &[u8]) -> usize {
    let mut i = 0;
    let mut string_started = false;
    let mut temp: Vec<u8> = Vec::new();
    let mut map: HashMap<String, Value> = HashMap::new();
    let mut current_key: Option<String> = None;

    while i < buf.len() {
        match buf[i] {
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
                i += 1;
            }
            b'}' => {
                println!("Object Ended");
                i += 1;
            }
            b' ' | b'\n' | b'\r' | b'\t' => {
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

    i
}
fn main() -> io::Result<()> {
    let f = File::open("test/test.json")?;
    let mut reader = BufReader::new(f);
    loop {
        let buf = reader.fill_buf()?;

        if buf.is_empty() {
            break; // EOF
        }

        let n = parse_some(buf);

        reader.consume(n);
    }
    Ok(())
}
