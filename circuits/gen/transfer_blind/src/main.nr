use stellar_confidential_lib::{derive_transfer_blind, ecdh};
use std::embedded_curve_ops::EmbeddedCurvePoint;

unconstrained fn main(inputs: [Field; 4]) -> pub [Field; 1] {
    let pvk_b = EmbeddedCurvePoint { x: inputs[1], y: inputs[2], is_infinite: false };
    [derive_transfer_blind(ecdh(inputs[0], pvk_b), inputs[3])]
}
