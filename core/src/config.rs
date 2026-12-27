//! Portable configuration parser.
//!
//! Platform code can feed this parser from a file, menu or test string.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    pub renderer_enabled: bool,
    pub log_level: u8,
    pub trace_frames: u32,
    pub arm_clock_mhz: u32,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            renderer_enabled: false,
            log_level: 1,
            trace_frames: 0,
            arm_clock_mhz: 333,
        }
    }
}

impl Options {
    pub fn parse(input: &[u8]) -> Self {
        let mut options = Self::default();
        for line in input.split(|byte| *byte == b'\n') {
            let line = strip_comment(line);
            let Some((name, value)) = line.split_once(|byte| *byte == b'=') else {
                continue;
            };
            let name = trim(name);
            let value = trim(value);
            match name {
                b"renderer" => {
                    if let Some(number) = parse_number(value) {
                        options.renderer_enabled = number == 1;
                    }
                }
                b"log_level" => {
                    if let Some(number) = parse_number(value) {
                        options.log_level = number.min(u8::MAX as u32) as u8;
                    }
                }
                b"trace_frames" => {
                    if let Some(number) = parse_number(value) {
                        options.trace_frames = number;
                    }
                }
                b"arm_clock_mhz" => {
                    if let Some(number) = parse_number(value) {
                        if matches!(number, 111 | 166 | 222 | 266 | 333 | 444) {
                            options.arm_clock_mhz = number;
                        }
                    }
                }
                _ => {}
            }
        }
        options
    }
}

fn strip_comment(input: &[u8]) -> &[u8] {
    input.split(|byte| *byte == b'#').next().unwrap_or(input)
}

fn trim(mut input: &[u8]) -> &[u8] {
    while let Some((&first, rest)) = input.split_first() {
        if first == b' ' || first == b'\t' || first == b'\r' {
            input = rest;
        } else {
            break;
        }
    }
    while let Some((&last, rest)) = input.split_last() {
        if last == b' ' || last == b'\t' || last == b'\r' {
            input = rest;
        } else {
            break;
        }
    }
    input
}

fn parse_number(input: &[u8]) -> Option<u32> {
    if input.is_empty() {
        return None;
    }
    let mut value = 0u32;
    for byte in input {
        if !byte.is_ascii_digit() {
            return None;
        }
        value = value.checked_mul(10)?.checked_add((*byte - b'0') as u32)?;
    }
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_keep_renderer_disabled() {
        assert!(!Options::default().renderer_enabled);
    }

    #[test]
    fn parser_accepts_comments_and_whitespace() {
        let options = Options::parse(
            b"renderer = 1 # enable\nlog_level=4\ntrace_frames=32\narm_clock_mhz=444\n",
        );
        assert!(options.renderer_enabled);
        assert_eq!(options.log_level, 4);
        assert_eq!(options.trace_frames, 32);
        assert_eq!(options.arm_clock_mhz, 444);
    }

    #[test]
    fn parser_rejects_invalid_clock_and_unknown_values() {
        let options = Options::parse(b"arm_clock_mhz=500\nunknown=1\nrenderer=2\n");
        assert_eq!(options.arm_clock_mhz, 333);
        assert!(!options.renderer_enabled);
    }
}
