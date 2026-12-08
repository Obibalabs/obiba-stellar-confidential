use stellar_confidential_lib::commit;

unconstrained fn main(inputs: [Field; 2]) -> pub [Field; 2] {
    let c = commit(inputs[0], inputs[1]);
    [c.x, c.y]
}
