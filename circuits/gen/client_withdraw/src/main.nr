use stellar_confidential_lib::{
    commit, derive_spend_r, domain, ecdh, encrypt_balance, H, scalar_mul, sponge_squeeze_3,
    vk_from_sk,
};
use std::embedded_curve_ops::EmbeddedCurvePoint;

unconstrained fn main(inputs: [Field; 9]) -> pub [Field; 20] {
    let sk = inputs[0];
    let v = inputs[1];
    let r = inputs[2];
    let a = inputs[3];
    let r_e = inputs[4];
    let k_aud_s = EmbeddedCurvePoint { x: inputs[5], y: inputs[6], is_infinite: false };
    let addr_f = inputs[7];
    let sigma = inputs[8];
    let c_spend = commit(v, r);
    let y = scalar_mul(sk, H);
    let v_new = v - a;
    let vk = vk_from_sk(sk, addr_f);
    let r_new = derive_spend_r(vk, sigma);
    let c_spend_new = commit(v_new, r_new);
    let b_tilde = encrypt_balance(v_new, vk, sigma);
    let r_e_pt = scalar_mul(r_e, H);
    let m_s = sponge_squeeze_3(domain::AUDITOR_SENDER, ecdh(r_e, k_aud_s), sigma);
    [
        sk, v, r, r_e, c_spend.x, c_spend.y, y.x, y.y, addr_f, k_aud_s.x, k_aud_s.y, a,
        c_spend_new.x, c_spend_new.y, sigma, b_tilde, r_e_pt.x, r_e_pt.y, v_new + m_s[1],
        r_new + m_s[2],
    ]
}
