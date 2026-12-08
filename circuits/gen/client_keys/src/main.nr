use stellar_confidential_lib::{domain, H, poseidon_with_domain, pvk_from_vk, scalar_mul, vk_from_sk};

unconstrained fn main(inputs: [Field; 4]) -> pub [Field; 6] {
    let sk = inputs[0];
    let addr_f = inputs[1];
    let y = scalar_mul(sk, H);
    let vk = vk_from_sk(sk, addr_f);
    let pvk = pvk_from_vk(vk);
    let acct_f = poseidon_with_domain(domain::ADDRESS, [inputs[2], inputs[3]]);
    [y.x, y.y, vk, pvk.x, pvk.y, acct_f]
}
