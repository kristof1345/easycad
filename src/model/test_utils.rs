const TOLERANCE: f64 = 1e-10;

#[track_caller]
pub(super) fn assert_approx_eq(actual: f64, expected: f64) {
    let difference = (expected - actual).abs();

    assert!(difference <= TOLERANCE, "Expected: {expected} \n Actual: {actual} \n Difference: {difference} \n Tolerance: {TOLERANCE}")
}
