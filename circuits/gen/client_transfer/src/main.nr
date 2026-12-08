use stellar_confidential_lib::{
    commit, derive_spend_r, derive_transfer_blind, domain, ecdh, encrypt_amount, encrypt_balance,
    H, scalar_mul, sponge_squeeze_2, sponge_squeeze_3, vk_from_sk,
};
use std::embedded_curve_ops::EmbeddedCurvePoint;

fn point(x: Field, y: Field) -> EmbeddedCurvePoint {
    EmbeddedCurvePoint { x, y, is_infinite: false }
}

unconstrained fn main(inputs: [Field; 13]) -> pub [Field; 30] {
    let sk = inputs[0];
    let v = inputs[1];
    let r = inputs[2];
    let v_transfer = inputs[3];
    let r_e = inputs[4];
    let pvk_b = point(inputs[5], inputs[6]);
    let k_aud_r = point(inputs[7], inputs[8]);
    let k_aud_s = point(inputs[9], inputs[10]);
    let addr_f = inputs[11];
    let sigma = inputs[12];
    let c_spend = commit(v, r);
    let y = scalar_mul(sk, H);
    let r_e_pt = scalar_mul(r_e, H);
    let vk = vk_from_sk(sk, addr_f);
    let v_new = v - v_transfer;
    let s = ecdh(r_e, pvk_b);
    let r_transfer = derive_transfer_blind(s, sigma);
    let c_transfer = commit(v_transfer, r_transfer);
    let v_tilde = encrypt_amount(v_transfer, s, sigma);
    let r_new = derive_spend_r(vk, sigma);
    let c_spend_new = commit(v_new, r_new);
    let b_tilde = encrypt_balance(v_new, vk, sigma);
    let m_r = sponge_squeeze_2(domain::AUDITOR_RECIPIENT, ecdh(r_e, k_aud_r), sigma);
    let m_s = sponge_squeeze_3(domain::AUDITOR_SENDER, ecdh(r_e, k_aud_s), sigma);
    [
        sk, v, r, v_transfer, r_e, c_spend.x, c_spend.y, y.x, y.y, pvk_b.x, pvk_b.y, addr_f,
        k_aud_r.x, k_aud_r.y, k_aud_s.x, k_aud_s.y, c_spend_new.x, c_spend_new.y,
        c_transfer.x, c_transfer.y, r_e_pt.x, r_e_pt.y, v_tilde, b_tilde, sigma,
        v_transfer + m_r[0], r_transfer + m_r[1], v_transfer + m_s[0], v_new + m_s[1],
        r_new + m_s[2],
    ]
}
