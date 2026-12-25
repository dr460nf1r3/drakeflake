use super::KNOWN;
use crate::{CacheAddress, CacheKey};

#[test]
fn every_known_cache_passes_the_checks_of_a_typed_one() {
    for known in KNOWN {
        let address: CacheAddress = known.address.parse().unwrap();
        known.key.parse::<CacheKey>().unwrap();

        assert_eq!(address.as_str(), known.address);
        assert!(address.matches_key(known.key), "{}", known.name);
    }
}
