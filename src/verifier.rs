use crate::{Op, Error};
#[derive(Debug, PartialEq, Eq)]
pub struct Verified { pub instructions: usize, pub peak_stack: usize }
pub fn verify(program: &[Op], steps: usize, stack_limit: usize) -> Result<Verified, Error> {
    let (mut depth, mut peak) = (0usize, 0usize);
    for (i, op) in program.iter().enumerate() {
        if i >= steps { return Err(Error::Budget); }
        match op {
            Op::Push(_) => {
                if depth >= stack_limit { return Err(Error::StackLimit); }
                depth += 1;
                peak = peak.max(depth);
            }
            Op::Add | Op::Sub | Op::Mul => {
                if depth < 2 { return Err(Error::Underflow); }
                depth -= 1;
            }
            Op::Halt => {
                if depth != 1 || i + 1 != program.len() { return Err(Error::InvalidResult); }
                return Ok(Verified { instructions: i + 1, peak_stack: peak });
            }
        }
    }
    Err(Error::MissingHalt)
}
pub fn run_verified(program: &[Op], steps: usize, stack_limit: usize) -> Result<i64, Error> {
    verify(program, steps, stack_limit)?;
    crate::run(program, steps, stack_limit)
}
pub fn encode(program: &[Op]) -> Result<Vec<u8>, Error> {
    verify(program, 4096, 4096)?;
    let mut out = b"OMBC\x01".to_vec();
    for op in program {
        match op {
            Op::Push(n) => { out.push(1); out.extend_from_slice(&n.to_le_bytes()); }
            Op::Add => out.push(2), Op::Sub => out.push(3), Op::Mul => out.push(4), Op::Halt => out.push(255),
        }
    }
    Ok(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn roundtrip() {
        let p = [Op::Push(7), Op::Push(6), Op::Mul, Op::Halt];
        assert_eq!(verify(&p, 4, 2), Ok(Verified { instructions: 4, peak_stack: 2 }));
        let decoded = crate::bytecode::decode_program(&encode(&p).unwrap()).unwrap();
        assert_eq!(run_verified(&decoded, 4, 2), Ok(42));
    }
    #[test] fn rejects() {
        assert_eq!(verify(&[Op::Add], 1, 2), Err(Error::Underflow));
        assert_eq!(verify(&[Op::Push(1), Op::Halt, Op::Push(2)], 3, 2), Err(Error::InvalidResult));
        assert_eq!(verify(&[Op::Push(1), Op::Halt], 2, 0), Err(Error::StackLimit));
        assert_eq!(verify(&[Op::Push(1), Op::Halt], 1, 1), Err(Error::Budget));
    }
    #[test] fn dynamic_overflow() {
        assert_eq!(run_verified(&[Op::Push(i64::MAX), Op::Push(1), Op::Add, Op::Halt], 4, 2), Err(Error::Overflow));
    }
}
