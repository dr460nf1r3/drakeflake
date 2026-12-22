/// A fixed-seed LCG, so property-style tests stay reproducible without a dependency.
pub fn pick(seed: &mut u64, below: usize) -> usize {
    *seed = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    usize::try_from(*seed >> 33_u32).unwrap() % below
}
