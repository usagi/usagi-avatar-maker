//! A small reader of JSON, for the species files (`species.rs`).
//!
//! It keeps what a species file needs and nothing else: objects, arrays,
//! strings and numbers. A number is kept as its text and turned into an `f32`
//! directly from that text, so that a value written as the shortest decimal
//! that names an `f32` comes back as exactly that `f32`; going through an
//! `f64` first could round twice. `true`, `false` and `null` are refused: a
//! species file has no yes-or-no values and no missing ones. So are escapes
//! in strings other than `\"` and `\\`.
//!
//! `Fields` reads an object strictly: every key has to be asked for by name,
//! and `done` fails if any key is left over, so a file can neither leave a
//! value out nor carry one that nothing reads.

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Number(String),
    Text(String),
    Array(Vec<Value>),
    Object(Vec<(String, Value)>),
}

pub fn parse(text: &str) -> Result<Value, String> {
    let mut reader = Reader { bytes: text.as_bytes(), at: 0 };
    let value = reader.value()?;
    reader.space();
    if reader.at != reader.bytes.len() {
        return Err(reader.fail("text after the end"));
    }
    Ok(value)
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}
impl Reader<'_> {
    fn fail(&self, what: &str) -> String {
        let line = 1 + self.bytes[..self.at.min(self.bytes.len())].iter().filter(|&&b| b == b'\n').count();
        format!("line {line}: {what}")
    }
    fn space(&mut self) {
        while self.at < self.bytes.len() && matches!(self.bytes[self.at], b' ' | b'\n' | b'\r' | b'\t') {
            self.at += 1;
        }
    }
    fn peek(&mut self) -> Option<u8> {
        self.space();
        self.bytes.get(self.at).copied()
    }
    fn expect(&mut self, byte: u8) -> Result<(), String> {
        if self.peek() == Some(byte) {
            self.at += 1;
            Ok(())
        } else {
            Err(self.fail(&format!("expected '{}'", byte as char)))
        }
    }
    fn value(&mut self) -> Result<Value, String> {
        match self.peek() {
            Some(b'{') => {
                self.at += 1;
                let mut fields: Vec<(String, Value)> = Vec::new();
                if self.peek() == Some(b'}') {
                    self.at += 1;
                    return Ok(Value::Object(fields));
                }
                loop {
                    self.space();
                    let key = self.text()?;
                    if fields.iter().any(|(k, _)| *k == key) {
                        return Err(self.fail(&format!("\"{key}\" twice")));
                    }
                    self.expect(b':')?;
                    fields.push((key, self.value()?));
                    if self.peek() == Some(b',') { self.at += 1; } else { break; }
                }
                self.expect(b'}')?;
                Ok(Value::Object(fields))
            }
            Some(b'[') => {
                self.at += 1;
                let mut items = Vec::new();
                if self.peek() == Some(b']') {
                    self.at += 1;
                    return Ok(Value::Array(items));
                }
                loop {
                    items.push(self.value()?);
                    if self.peek() == Some(b',') { self.at += 1; } else { break; }
                }
                self.expect(b']')?;
                Ok(Value::Array(items))
            }
            Some(b'"') => Ok(Value::Text(self.text()?)),
            Some(b'-' | b'0'..=b'9') => {
                let start = self.at;
                while self.at < self.bytes.len() && matches!(self.bytes[self.at], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9') {
                    self.at += 1;
                }
                let number = std::str::from_utf8(&self.bytes[start..self.at]).unwrap();
                match number.parse::<f32>() {
                    Ok(value) if value.is_finite() => Ok(Value::Number(number.to_string())),
                    _ => Err(self.fail("not a number")),
                }
            }
            _ => Err(self.fail("expected an object, an array, a string or a number")),
        }
    }
    fn text(&mut self) -> Result<String, String> {
        if self.bytes.get(self.at) != Some(&b'"') {
            return Err(self.fail("expected a string"));
        }
        self.at += 1;
        let mut out = Vec::new();
        loop {
            match self.bytes.get(self.at) {
                Some(b'"') => break,
                Some(b'\\') if matches!(self.bytes.get(self.at + 1), Some(b'"' | b'\\')) => {
                    out.push(self.bytes[self.at + 1]);
                    self.at += 2;
                }
                Some(b'\\') | None => return Err(self.fail("a string that does not end, or an escape other than \\\" and \\\\")),
                Some(&byte) => {
                    out.push(byte);
                    self.at += 1;
                }
            }
        }
        self.at += 1;
        String::from_utf8(out).map_err(|_| self.fail("text that is not UTF-8"))
    }
}

/// A string as JSON.
pub fn quote(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

/// The fields of an object, each to be taken once by name.
pub struct Fields {
    /// Where the object is in the file, for messages.
    path: String,
    left: Vec<(String, Value)>,
}
impl Fields {
    pub fn of(value: Value, path: &str) -> Result<Self, String> {
        match value {
            Value::Object(left) => Ok(Self { path: path.to_string(), left }),
            _ => Err(format!("{path}: expected an object")),
        }
    }
    fn at(&self, key: &str) -> String {
        if self.path.is_empty() { key.to_string() } else { format!("{}.{key}", self.path) }
    }
    pub fn take(&mut self, key: &str) -> Result<Value, String> {
        let place = self.left.iter().position(|(k, _)| k == key).ok_or_else(|| format!("{}: missing", self.at(key)))?;
        Ok(self.left.remove(place).1)
    }
    pub fn optional_number(&mut self, key: &str) -> Result<Option<f32>, String> {
        if self.left.iter().any(|(name, _)| name == key) {
            self.number(key).map(Some)
        } else {
            Ok(None)
        }
    }
    pub fn number(&mut self, key: &str) -> Result<f32, String> {
        number(&self.take(key)?, &self.at(key))
    }
    pub fn text(&mut self, key: &str) -> Result<String, String> {
        match self.take(key)? {
            Value::Text(text) => Ok(text),
            _ => Err(format!("{}: expected a string", self.at(key))),
        }
    }
    pub fn object(&mut self, key: &str) -> Result<Fields, String> {
        Fields::of(self.take(key)?, &self.at(key))
    }
    pub fn array(&mut self, key: &str) -> Result<Vec<Value>, String> {
        match self.take(key)? {
            Value::Array(items) => Ok(items),
            _ => Err(format!("{}: expected an array", self.at(key))),
        }
    }
    /// An array of exactly `N` numbers.
    pub fn row<const N: usize>(&mut self, key: &str) -> Result<[f32; N], String> {
        row(&Value::Array(self.array(key)?), &self.at(key))
    }
    /// Fails if a field was never taken.
    pub fn done(self) -> Result<(), String> {
        match self.left.first() {
            Some((key, _)) => Err(format!("{}: not a value of a species file", self.at(key))),
            None => Ok(()),
        }
    }
}

pub fn number(value: &Value, path: &str) -> Result<f32, String> {
    match value {
        Value::Number(text) => Ok(text.parse().unwrap()),
        _ => Err(format!("{path}: expected a number")),
    }
}

pub fn row<const N: usize>(value: &Value, path: &str) -> Result<[f32; N], String> {
    let Value::Array(items) = value else { return Err(format!("{path}: expected an array")) };
    if items.len() != N {
        return Err(format!("{path}: expected {N} numbers, found {}", items.len()));
    }
    let mut out = [0.; N];
    for (i, item) in items.iter().enumerate() {
        out[i] = number(item, path)?;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_a_species_file_holds() {
        let value = parse("{\"a\": [1, -0.25, 3e-2], \"b\": {\"c\": \"う \\\"さ\\\" ぎ\"}}\r\n").unwrap();
        let mut fields = Fields::of(value, "").unwrap();
        assert_eq!(fields.row::<3>("a").unwrap(), [1., -0.25, 0.03]);
        assert_eq!(fields.object("b").unwrap().text("c").unwrap(), "う \"さ\" ぎ");
        fields.done().unwrap();
    }

    #[test]
    fn refuses_what_it_should() {
        for text in ["{\"a\": true}", "{\"a\": 1, \"a\": 2}", "{\"a\": 1} x", "[1,]", "{\"a\": \"\\n\"}", "{\"a\": 1e99}"] {
            assert!(parse(text).is_err(), "{text}");
        }
        let mut fields = Fields::of(parse("{\"a\": 1, \"b\": 2}").unwrap(), "top").unwrap();
        assert!(fields.number("c").unwrap_err().contains("top.c"));
        assert!(fields.row::<2>("a").is_err());
        assert!(fields.done().unwrap_err().contains("top.b"));
    }

    /// Every `f32` written the short way is read back as itself.
    #[test]
    fn numbers_come_back_exactly() {
        let mut bits = 0x3c00_0000_u32;
        for _ in 0..20_000 {
            bits = bits.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let value = f32::from_bits(bits);
            if !value.is_finite() || value.abs() > 1e30 || value.abs() < 1e-30 { continue; }
            assert_eq!(number(&parse(&format!("{value}")).unwrap(), "").unwrap().to_bits(), value.to_bits());
        }
    }
}
