//! A small JSON value, writer and reader (the lab has no dependencies).

#[derive(Clone, Debug)]
pub enum J {
    Null,
    B(bool),
    N(f64),
    S(String),
    A(Vec<J>),
    O(Vec<(String, J)>),
}

impl J {
    pub fn get(&self, k: &str) -> &J {
        match self {
            J::O(v) => v.iter().find(|p| p.0 == k).map(|p| &p.1).unwrap_or(&J::Null),
            _ => &J::Null,
        }
    }
    pub fn f(&self) -> f64 {
        match self {
            J::N(x) => *x,
            _ => f64::NAN,
        }
    }
    pub fn s(&self) -> String {
        match self {
            J::S(x) => x.clone(),
            J::N(x) => format!("{}", x),
            _ => String::new(),
        }
    }
    pub fn a(&self) -> &[J] {
        match self {
            J::A(v) => v,
            _ => &[],
        }
    }
    pub fn nums(&self) -> Vec<f64> {
        self.a().iter().map(|x| x.f()).collect()
    }
    pub fn write(&self, out: &mut String) {
        match self {
            J::Null => out.push_str("null"),
            J::B(b) => out.push_str(if *b { "true" } else { "false" }),
            J::N(x) => {
                if x.is_finite() {
                    // Shortest form that reads back to the same number.
                    out.push_str(&format!("{}", x));
                } else {
                    out.push_str("null");
                }
            }
            J::S(s) => {
                out.push('"');
                for c in s.chars() {
                    match c {
                        '"' => out.push_str("\\\""),
                        '\\' => out.push_str("\\\\"),
                        '\n' => out.push_str("\\n"),
                        '\r' => out.push_str("\\r"),
                        '\t' => out.push_str("\\t"),
                        c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
                        c => out.push(c),
                    }
                }
                out.push('"');
            }
            J::A(v) => {
                out.push('[');
                for (i, x) in v.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    x.write(out);
                }
                out.push(']');
            }
            J::O(v) => {
                out.push('{');
                for (i, (k, x)) in v.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    J::S(k.clone()).write(out);
                    out.push(':');
                    x.write(out);
                }
                out.push('}');
            }
        }
    }
    pub fn text(&self) -> String {
        let mut s = String::new();
        self.write(&mut s);
        s
    }
}

pub fn n(x: f64) -> J {
    J::N(x)
}
pub fn s(x: &str) -> J {
    J::S(x.to_string())
}
pub fn arr(v: &[f64]) -> J {
    J::A(v.iter().map(|x| J::N(*x)).collect())
}
pub fn obj(v: Vec<(&str, J)>) -> J {
    J::O(v.into_iter().map(|(k, x)| (k.to_string(), x)).collect())
}

pub fn parse(t: &str) -> Result<J, String> {
    let b = t.as_bytes();
    let mut i = 0;
    let v = val(b, &mut i)?;
    Ok(v)
}

fn ws(b: &[u8], i: &mut usize) {
    while *i < b.len() && (b[*i] as char).is_whitespace() {
        *i += 1;
    }
}

fn val(b: &[u8], i: &mut usize) -> Result<J, String> {
    ws(b, i);
    if *i >= b.len() {
        return Err("end of input".into());
    }
    match b[*i] {
        b'{' => {
            *i += 1;
            let mut v = Vec::new();
            loop {
                ws(b, i);
                if b[*i] == b'}' {
                    *i += 1;
                    break;
                }
                let k = match val(b, i)? {
                    J::S(s) => s,
                    _ => return Err("key".into()),
                };
                ws(b, i);
                *i += 1; // ':'
                let x = val(b, i)?;
                v.push((k, x));
                ws(b, i);
                if b[*i] == b',' {
                    *i += 1;
                }
            }
            Ok(J::O(v))
        }
        b'[' => {
            *i += 1;
            let mut v = Vec::new();
            loop {
                ws(b, i);
                if b[*i] == b']' {
                    *i += 1;
                    break;
                }
                v.push(val(b, i)?);
                ws(b, i);
                if b[*i] == b',' {
                    *i += 1;
                }
            }
            Ok(J::A(v))
        }
        b'"' => {
            *i += 1;
            let mut s = String::new();
            let start = *i;
            let mut bytes = Vec::new();
            let _ = start;
            while b[*i] != b'"' {
                if b[*i] == b'\\' {
                    *i += 1;
                    match b[*i] {
                        b'n' => bytes.push(b'\n'),
                        b'r' => bytes.push(b'\r'),
                        b't' => bytes.push(b'\t'),
                        b'u' => {
                            let h = std::str::from_utf8(&b[*i + 1..*i + 5]).unwrap();
                            let c = char::from_u32(u32::from_str_radix(h, 16).unwrap()).unwrap_or('?');
                            let mut buf = [0u8; 4];
                            bytes.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
                            *i += 4;
                        }
                        c => bytes.push(c),
                    }
                } else {
                    bytes.push(b[*i]);
                }
                *i += 1;
            }
            *i += 1;
            s.push_str(&String::from_utf8_lossy(&bytes));
            Ok(J::S(s))
        }
        b't' => {
            *i += 4;
            Ok(J::B(true))
        }
        b'f' => {
            *i += 5;
            Ok(J::B(false))
        }
        b'n' => {
            *i += 4;
            Ok(J::Null)
        }
        _ => {
            let st = *i;
            while *i < b.len() && (b[*i] == b'-' || b[*i] == b'+' || b[*i] == b'.' || b[*i] == b'e' || b[*i] == b'E' || b[*i].is_ascii_digit()) {
                *i += 1;
            }
            let t = std::str::from_utf8(&b[st..*i]).unwrap();
            t.parse::<f64>().map(J::N).map_err(|e| format!("number {}: {}", t, e))
        }
    }
}
