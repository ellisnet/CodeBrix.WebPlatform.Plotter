//! A small, strict XML reader for the SVG writer's tests (no XML library is a dependency of the
//! crate): it accepts an optional XML declaration, elements with double- or single-quoted
//! attributes (each name once), text with the five predefined entities and character references,
//! and exactly one root element - and refuses everything else with a message. It returns the
//! element tree, entities decoded, for the tests to look into.

/// An element read back.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Element {
    pub(crate) name: String,
    pub(crate) attributes: Vec<(String, String)>,
    pub(crate) children: Vec<Node>,
}

/// A child of an element.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Node {
    Element(Element),
    Text(String),
}

impl Element {
    /// The value of an attribute.
    pub(crate) fn attr(&self, name: &str) -> Option<&str> {
        self.attributes.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
    }

    /// Every element below this one (and this one), in document order.
    pub(crate) fn descendants(&self) -> Vec<&Element> {
        let mut out = vec![self];
        for child in &self.children {
            if let Node::Element(e) = child {
                out.extend(e.descendants());
            }
        }
        out
    }

    /// The elements of a name below this one.
    pub(crate) fn find_all(&self, name: &str) -> Vec<&Element> {
        self.descendants().into_iter().filter(|e| e.name == name).collect()
    }

    /// The text directly inside this element.
    pub(crate) fn text(&self) -> String {
        self.children.iter().filter_map(|c| if let Node::Text(t) = c { Some(t.as_str()) } else { None }).collect()
    }
}

struct Reader<'a> {
    s: &'a str,
    i: usize,
}

fn is_name_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_' || c == ':' || (!c.is_ascii() && c.is_alphabetic())
}

fn is_name_char(c: char) -> bool {
    is_name_start(c) || c.is_ascii_digit() || c == '-' || c == '.'
}

impl<'a> Reader<'a> {
    fn rest(&self) -> &'a str {
        &self.s[self.i..]
    }

    fn err<T>(&self, what: &str) -> Result<T, String> {
        let around: String = self.rest().chars().take(40).collect();
        Err(format!("{what} at byte {} (\"{around}\")", self.i))
    }

    fn skip_space(&mut self) {
        while let Some(c) = self.rest().chars().next() {
            if c == ' ' || c == '\t' || c == '\n' || c == '\r' {
                self.i += 1;
            } else {
                break;
            }
        }
    }

    fn name(&mut self) -> Result<String, String> {
        let mut chars = self.rest().char_indices();
        match chars.next() {
            Some((_, c)) if is_name_start(c) => {}
            _ => return self.err("a name was expected"),
        }
        let end = self.rest().char_indices().find(|(_, c)| !is_name_char(*c)).map(|(k, _)| k).unwrap_or(self.rest().len());
        let name = self.rest()[..end].to_string();
        self.i += end;
        Ok(name)
    }

    /// Decodes entities of text or an attribute value; a bare `&` or `<` is an error.
    fn decode(&self, raw: &str, in_attribute: bool) -> Result<String, String> {
        let mut out = String::with_capacity(raw.len());
        let mut rest = raw;
        while let Some(k) = rest.find(['&', '<']) {
            out.push_str(&rest[..k]);
            if rest[k..].starts_with('<') {
                return Err(format!("a '<' inside {} (\"{raw}\")", if in_attribute { "an attribute value" } else { "text" }));
            }
            let Some(end) = rest[k..].find(';') else { return Err(format!("an '&' without ';' in \"{raw}\"")) };
            let entity = &rest[k + 1..k + end];
            let c = match entity {
                "amp" => '&',
                "lt" => '<',
                "gt" => '>',
                "quot" => '"',
                "apos" => '\'',
                e if e.starts_with("#x") => u32::from_str_radix(&e[2..], 16).ok().and_then(char::from_u32).ok_or(format!("a bad character reference &{e};"))?,
                e if e.starts_with('#') => e[1..].parse::<u32>().ok().and_then(char::from_u32).ok_or(format!("a bad character reference &{e};"))?,
                e => return Err(format!("an unknown entity &{e};")),
            };
            out.push(c);
            rest = &rest[k + end + 1..];
        }
        out.push_str(rest);
        if let Some(bad) = out.chars().find(|c| matches!(*c as u32, 0..=8 | 11 | 12 | 14..=31 | 0xFFFE | 0xFFFF)) {
            return Err(format!("the character U+{:04X} XML does not allow", bad as u32));
        }
        Ok(out)
    }

    fn element(&mut self) -> Result<Element, String> {
        if !self.rest().starts_with('<') {
            return self.err("'<' was expected");
        }
        self.i += 1;
        let name = self.name()?;
        let mut attributes: Vec<(String, String)> = Vec::new();
        loop {
            let before = self.i;
            self.skip_space();
            if self.rest().starts_with("/>") {
                self.i += 2;
                return Ok(Element { name, attributes, children: Vec::new() });
            }
            if self.rest().starts_with('>') {
                self.i += 1;
                break;
            }
            if self.i == before {
                return self.err("a space was expected before an attribute");
            }
            let attribute = self.name()?;
            self.skip_space();
            if !self.rest().starts_with('=') {
                return self.err("'=' was expected");
            }
            self.i += 1;
            self.skip_space();
            let Some(quote) = self.rest().chars().next().filter(|c| *c == '"' || *c == '\'') else { return self.err("a quoted value was expected") };
            self.i += 1;
            let Some(end) = self.rest().find(quote) else { return self.err("an unclosed attribute value") };
            let raw = &self.rest()[..end];
            let value = self.decode(raw, true)?;
            self.i += end + 1;
            if attributes.iter().any(|(n, _)| *n == attribute) {
                return Err(format!("the attribute {attribute} twice on <{name}>"));
            }
            attributes.push((attribute, value));
        }
        let mut children = Vec::new();
        loop {
            if self.rest().is_empty() {
                return Err(format!("<{name}> is never closed"));
            }
            if self.rest().starts_with("</") {
                self.i += 2;
                let closing = self.name()?;
                if closing != name {
                    return Err(format!("</{closing}> closes <{name}>"));
                }
                self.skip_space();
                if !self.rest().starts_with('>') {
                    return self.err("'>' was expected");
                }
                self.i += 1;
                return Ok(Element { name, attributes, children });
            }
            if self.rest().starts_with("<!--") {
                let Some(end) = self.rest().find("-->") else { return self.err("an unclosed comment") };
                self.i += end + 3;
                continue;
            }
            if self.rest().starts_with('<') {
                children.push(Node::Element(self.element()?));
                continue;
            }
            let end = self.rest().find('<').unwrap_or(self.rest().len());
            let raw = &self.rest()[..end];
            let text = self.decode(raw, false)?;
            self.i += end;
            if !text.is_empty() {
                children.push(Node::Text(text));
            }
        }
    }
}

/// Reads a whole document strictly (see the module's text): the root element.
pub(crate) fn parse(document: &str) -> Result<Element, String> {
    let mut r = Reader { s: document, i: 0 };
    if r.rest().starts_with("<?xml") {
        let Some(end) = r.rest().find("?>") else { return r.err("an unclosed XML declaration") };
        r.i += end + 2;
    }
    r.skip_space();
    let root = r.element()?;
    r.skip_space();
    if !r.rest().is_empty() {
        return r.err("something after the root element");
    }
    Ok(root)
}

#[test]
fn the_checker_refuses_what_is_not_well_formed() {
    assert!(parse("<a><b/></a>").is_ok());
    assert!(parse("<?xml version=\"1.0\"?>\n<a x=\"1 &amp; 2\">t &lt; u</a>").is_ok());
    for bad in ["<a><b></a>", "<a x=1/>", "<a x=\"1\" x=\"2\"/>", "<a>&</a>", "<a>&nope;</a>", "<a x=\"<\"/>", "<a/><b/>", "<a>", "<a\u{1}/>", "<a>\u{1}</a>"] {
        assert!(parse(bad).is_err(), "{bad:?} must be refused");
    }
    let e = parse("<a x='&quot;&#65;&#x42;'><b>c</b></a>").unwrap();
    assert_eq!(e.attr("x"), Some("\"AB"));
    assert_eq!(e.find_all("b")[0].text(), "c");
}
