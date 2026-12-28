//! A small JSON reader for model headers and region settings.
pub enum Json {
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    List(Vec<Json>),
    Map(Vec<(String, Json)>),
}
impl Json {
    pub fn parse(text: &str) -> Result<Json, String> {
        let mut p = Parser { text, at: 0 };
        let value = p.value(0)?;
        // The chunk is padded with spaces.
        if p.peek().is_some() {
            return Err(p.error());
        }
        Ok(value)
    }
    pub fn get(&self, key: &str) -> &Json {
        match self {
            Json::Map(m) => m
                .iter()
                .find(|(k, _)| k == key)
                .map_or(&Json::Null, |(_, v)| v),
            _ => &Json::Null,
        }
    }
    pub fn list(&self) -> &[Json] {
        match self {
            Json::List(v) => v,
            _ => &[],
        }
    }
    pub fn at(&self, i: usize) -> &Json {
        self.list().get(i).unwrap_or(&Json::Null)
    }
    pub fn index(&self) -> Result<usize, String> {
        match self {
            Json::Number(n) if *n >= 0. && n.fract() == 0. && *n < 4e9 => Ok(*n as usize),
            _ => Err("expected a whole number".into()),
        }
    }
    pub fn number(&self) -> Result<f32, String> {
        match self {
            Json::Number(n) => Ok(*n as f32),
            _ => Err("expected a number".into()),
        }
    }
    pub fn text(&self) -> Result<&str, String> {
        match self {
            Json::Text(t) => Ok(t),
            _ => Err("expected text".into()),
        }
    }
    pub fn floats(&self) -> Vec<f32> {
        self.list()
            .iter()
            .filter_map(|v| match v {
                Json::Number(n) => Some(*n as f32),
                _ => None,
            })
            .collect()
    }
}

struct Parser<'a> {
    text: &'a str,
    at: usize,
}
impl Parser<'_> {
    fn error(&self) -> String {
        format!("bad JSON near byte {}", self.at)
    }
    fn peek(&mut self) -> Option<u8> {
        let rest = &self.text.as_bytes()[self.at..];
        self.at += rest.iter().take_while(|b| b.is_ascii_whitespace()).count();
        self.text.as_bytes().get(self.at).copied()
    }
    fn eat(&mut self, c: u8) -> bool {
        let found = self.peek() == Some(c);
        self.at += usize::from(found);
        found
    }
    fn expect(&mut self, c: u8) -> Result<(), String> {
        if self.eat(c) {
            Ok(())
        } else {
            Err(self.error())
        }
    }
    fn value(&mut self, depth: u32) -> Result<Json, String> {
        if depth > 64 {
            return Err("JSON is nested too deeply".into());
        }
        match self.peek().ok_or("the JSON ends early")? {
            b'{' => {
                self.at += 1;
                let mut map = vec![];
                while !self.eat(b'}') {
                    if !map.is_empty() {
                        self.expect(b',')?;
                    }
                    let key = self.string()?;
                    self.expect(b':')?;
                    map.push((key, self.value(depth + 1)?));
                }
                Ok(Json::Map(map))
            }
            b'[' => {
                self.at += 1;
                let mut list = vec![];
                while !self.eat(b']') {
                    if !list.is_empty() {
                        self.expect(b',')?;
                    }
                    list.push(self.value(depth + 1)?);
                }
                Ok(Json::List(list))
            }
            b'"' => Ok(Json::Text(self.string()?)),
            _ => {
                let rest = &self.text[self.at..];
                let end = rest
                    .find(|c: char| c == ',' || c == ']' || c == '}' || c.is_whitespace())
                    .unwrap_or(rest.len());
                let value = match &rest[..end] {
                    "null" => Json::Null,
                    "true" => Json::Bool(true),
                    "false" => Json::Bool(false),
                    number => Json::Number(number.parse().map_err(|_| self.error())?),
                };
                self.at += end;
                Ok(value)
            }
        }
    }
    /// Names are only compared with known keys, so escapes stay as written.
    fn string(&mut self) -> Result<String, String> {
        self.expect(b'"')?;
        let start = self.at;
        let bytes = self.text.as_bytes();
        while let Some(&c) = bytes.get(self.at) {
            if c == b'"' {
                self.at += 1;
                return Ok(self.text[start..self.at - 1].into());
            }
            self.at += if c == b'\\' { 2 } else { 1 };
        }
        Err("a string never ends".into())
    }
}
