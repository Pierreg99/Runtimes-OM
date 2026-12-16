#[derive(Clone, Copy, Debug)]
pub enum Op { Push(i64), Add, Sub, Mul, Halt }
#[derive(Debug, PartialEq, Eq)]
pub enum Error { Budget, StackLimit, Underflow, Overflow, MissingHalt, InvalidResult }

pub fn run(program: &[Op], steps: usize, stack_limit: usize) -> Result<i64, Error> {
    let mut stack: Vec<i64> = Vec::new();
    for (i, op) in program.iter().enumerate() {
        if i >= steps { return Err(Error::Budget); }
        match op {
            Op::Push(v) => {
                if stack.len() >= stack_limit { return Err(Error::StackLimit); }
                stack.push(*v);
            }
            Op::Add | Op::Sub | Op::Mul => {
                let b = stack.pop().ok_or(Error::Underflow)?;
                let a = stack.pop().ok_or(Error::Underflow)?;
                let v = match op { Op::Add => a.checked_add(b), Op::Sub => a.checked_sub(b), _ => a.checked_mul(b) };
                stack.push(v.ok_or(Error::Overflow)?);
            }
            Op::Halt => return if stack.len() == 1 { Ok(stack[0]) } else { Err(Error::InvalidResult) },
        }
    }
    Err(Error::MissingHalt)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn arithmetic() { assert_eq!(run(&[Op::Push(7), Op::Push(2), Op::Sub, Op::Halt], 4, 2), Ok(5)); }
    #[test] fn limits() {
        assert_eq!(run(&[Op::Push(1), Op::Halt], 1, 1), Err(Error::Budget));
        assert_eq!(run(&[Op::Push(1)], 1, 0), Err(Error::StackLimit));
        assert_eq!(run(&[Op::Add], 1, 2), Err(Error::Underflow));
    }
    #[test] fn errors() {
        assert_eq!(run(&[Op::Push(i64::MAX), Op::Push(1), Op::Add], 3, 2), Err(Error::Overflow));
        assert_eq!(run(&[Op::Push(1)], 1, 1), Err(Error::MissingHalt));
        assert_eq!(run(&[Op::Halt], 1, 1), Err(Error::InvalidResult));
    }
}

pub mod wire;
pub mod bytecode;

pub mod abi;
pub mod verifier;
