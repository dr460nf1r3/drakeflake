use super::*;

const KEY: &str = "nix-community.cachix.org-1:mB9FSh9qf2dCimDSUo8Zy7bkq5CX+/rkCWyvRCYg3Fs=";

#[test]
fn the_same_cache_has_one_address() {
    let address: CacheAddress = " https://cache.nixos.org/ ".parse().unwrap();
    assert_eq!(address.as_str(), "https://cache.nixos.org");

    for text in [
        "",
        "cache.nixos.org",
        "http://cache.nixos.org",
        "https://",
        "https://-o",
        "https://alice@example.org",
        "https://example.org/?trusted=true",
        "https://example.org/a b",
    ] {
        assert!(text.parse::<CacheAddress>().is_err(), "{text}");
    }
}

#[test]
fn a_key_is_a_name_and_32_bytes() {
    assert_eq!(KEY.parse::<CacheKey>().unwrap().as_str(), KEY);

    let short = KEY.replace("mB9F", "");
    let secret = format!("{KEY}{KEY}");

    for text in [
        "",
        "mB9FSh9qf2dCimDSUo8Zy7bkq5CX+/rkCWyvRCYg3Fs=",
        ":mB9FSh9qf2dCimDSUo8Zy7bkq5CX+/rkCWyvRCYg3Fs=",
        &KEY.replace('=', "A"),
        &short,
        &secret,
    ] {
        assert!(text.parse::<CacheKey>().is_err(), "{text}");
    }
}

#[test]
fn a_key_belongs_to_the_host_in_its_name() {
    let matches =
        |address: &str, key: &str| address.parse::<CacheAddress>().unwrap().matches_key(key);

    assert!(matches("https://nix-community.cachix.org", KEY));
    assert!(matches(
        "https://cache.nixos-cuda.org",
        "cache.nixos-cuda.org:x"
    ));
    assert!(!matches("https://cachix.org", KEY));
    assert!(!matches("https://nix-community.cachix.or", KEY));
}
