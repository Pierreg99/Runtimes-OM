use runtimes_om::{run, Op};
fn main() {
    println!("{:?}", run(&[Op::Push(6), Op::Push(7), Op::Mul, Op::Halt], 4, 2));
}
