use stellar_confidential_lib::{commit, derive_spend_r, encrypt_balance};

unconstrained fn main(inputs: [Field; 3]) -> pub [Field; 4] {
    let vk = inputs[0];
    let sigma = inputs[1];
    let v = inputs[2] - encrypt_balance(0, vk, sigma);
    let r = derive_spend_r(vk, sigma);
    let c = commit(v, r);
    [v, r, c.x, c.y]
}
