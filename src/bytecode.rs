//! OMBC v1: magic, version byte, opcodes; Push uses signed LE i64.
use crate::Op;
#[derive(Debug, PartialEq, Eq)]
pub enum DecodeError { Header, Truncated, Opcode, Limit, Halt }
pub fn decode_program(bytes: &[u8]) -> Result<Vec<Op>, DecodeError> {
    if !bytes.starts_with(b"OMBC\x01") { return Err(DecodeError::Header); }
    if bytes.len() > 65536 { return Err(DecodeError::Limit); }
    let mut pos = 5;
    let mut out = Vec::new();
    while pos < bytes.len() {
        if out.len() >= 4096 { return Err(DecodeError::Limit); }
        let opcode = bytes[pos];
        pos += 1;
        let op = match opcode {
            1 => {
                let raw: [u8; 8] = bytes.get(pos..pos+8).ok_or(DecodeError::Truncated)?.try_into().map_err(|_| DecodeError::Truncated)?;
                pos += 8;
                Op::Push(i64::from_le_bytes(raw))
            }
            2 => Op::Add, 3 => Op::Sub, 4 => Op::Mul,
            255 => {
                if pos != bytes.len() { return Err(DecodeError::Halt); }
                out.push(Op::Halt);
                return Ok(out);
            }
            _ => return Err(DecodeError::Opcode),
        };
        out.push(op);
    }
    Err(DecodeError::Halt)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn execute() {
        let mut b = b"OMBC\x01\x01".to_vec();
        b.extend_from_slice(&42i64.to_le_bytes());
        b.push(255);
        assert_eq!(crate::run(&decode_program(&b).unwrap(), 2, 1), Ok(42));
    }
    #[test] fn rejects() {
        assert!(matches!(decode_program(b"OMBC\x01\x01"), Err(DecodeError::Truncated)));
        assert!(matches!(decode_program(b"OMBC\x01\xff\x00"), Err(DecodeError::Halt)));
        assert!(matches!(decode_program(b"OMBC\x01\x00"), Err(DecodeError::Opcode)));
    }
}
