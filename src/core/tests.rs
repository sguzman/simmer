#[test]
fn deterministic_seed_placeholder() {
    let seed = 42u64;
    let run_a = seed;
    let run_b = seed;
    assert_eq!(run_a, run_b);
}
