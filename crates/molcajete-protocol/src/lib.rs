use std::fmt;

/// A single Guacamole protocol instruction: `<opcode>,<arg1>,<arg2>,...;`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instruction {
    pub opcode: String,
    pub args: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    InvalidLength,
    UnexpectedEof,
    InvalidDelimiter(char),
    EmptyInstruction,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::InvalidLength => write!(f, "invalid element length"),
            ParseError::UnexpectedEof => write!(f, "unexpected end of input"),
            ParseError::InvalidDelimiter(c) => write!(f, "unexpected delimiter: {c:?}"),
            ParseError::EmptyInstruction => write!(f, "empty instruction"),
        }
    }
}

impl std::error::Error for ParseError {}

impl Instruction {
    pub fn new(opcode: impl Into<String>, args: Vec<String>) -> Self {
        Self {
            opcode: opcode.into(),
            args,
        }
    }

    /// Serialize to Guacamole wire format: `<len>.<val>,<len>.<val>;`
    pub fn encode(&self) -> String {
        let mut out = String::new();
        Self::push_element(&mut out, &self.opcode);
        for arg in &self.args {
            out.push(',');
            Self::push_element(&mut out, arg);
        }
        out.push(';');
        out
    }

    fn push_element(out: &mut String, val: &str) {
        let char_len = val.chars().count();
        out.push_str(&char_len.to_string());
        out.push('.');
        out.push_str(val);
    }

    /// Parse one complete instruction from `input`, returning `(instruction, bytes_consumed)`.
    /// Returns `Ok(None)` if `input` does not yet contain a complete `;`-terminated instruction.
    pub fn parse(input: &str) -> Result<Option<(Self, usize)>, ParseError> {
        let mut pos = 0;
        let mut elements = Vec::new();

        loop {
            let rest = &input[pos..];
            let Some(dot_idx) = rest.find('.') else {
                return Ok(None);
            };

            let len_str = &rest[..dot_idx];
            if len_str.is_empty() || !len_str.bytes().all(|b| b.is_ascii_digit()) {
                return Err(ParseError::InvalidLength);
            }
            let elem_chars: usize = len_str.parse().map_err(|_| ParseError::InvalidLength)?;
            pos += dot_idx + 1;

            // Advance by `elem_chars` Unicode scalar values.
            let val_start = pos;
            let mut count = 0;
            let mut val_end = None;
            for (idx, ch) in input[val_start..].char_indices() {
                if count == elem_chars {
                    val_end = Some(val_start + idx);
                    break;
                }
                count += 1;
                if count == elem_chars {
                    val_end = Some(val_start + idx + ch.len_utf8());
                    break;
                }
            }
            if elem_chars == 0 {
                val_end = Some(val_start);
            }

            let Some(end) = val_end else {
                return Ok(None);
            };
            elements.push(input[val_start..end].to_string());
            pos = end;

            let Some(delim) = input[pos..].chars().next() else {
                return Ok(None);
            };
            pos += delim.len_utf8();

            match delim {
                ',' => continue,
                ';' => break,
                other => return Err(ParseError::InvalidDelimiter(other)),
            }
        }

        if elements.is_empty() {
            return Err(ParseError::EmptyInstruction);
        }
        let opcode = elements.remove(0);
        Ok(Some((Self { opcode, args: elements }, pos)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_select() {
        let inst = Instruction::new("select", vec!["rdp".into()]);
        let wire = inst.encode();
        assert_eq!(wire, "6.select,3.rdp;");
        let (parsed, consumed) = Instruction::parse(&wire).unwrap().unwrap();
        assert_eq!(parsed, inst);
        assert_eq!(consumed, wire.len());
    }

    #[test]
    fn roundtrip_unicode() {
        let inst = Instruction::new("key", vec!["65".into(), "1".into(), "€".into()]);
        let wire = inst.encode();
        assert_eq!(wire, "3.key,2.65,1.1,1.€;");
        let (parsed, consumed) = Instruction::parse(&wire).unwrap().unwrap();
        assert_eq!(parsed, inst);
        assert_eq!(consumed, wire.len());
    }

    #[test]
    fn incomplete_returns_none() {
        assert_eq!(Instruction::parse("6.select,3.rd"), Ok(None));
    }
}
