use super::{percent_decode, percent_encode};

#[test]
fn encoded_bytes_come_back() {
    let bytes: Vec<u8> = (0..=u8::MAX).collect();

    assert_eq!(percent_decode(&percent_encode(&bytes, b"/-._~")), bytes);
}

#[test]
fn only_the_plain_bytes_stay() {
    assert_eq!(percent_encode(b"/a b#%", b"/"), "/a%20b%23%25");
    assert_eq!(percent_encode(b"/a", b""), "%2Fa");
}

#[test]
fn a_broken_escape_stays_and_does_not_hide_the_next_one() {
    assert_eq!(percent_decode("%"), b"%");
    assert_eq!(percent_decode("%5"), b"%5");
    assert_eq!(percent_decode("%+5"), b"%+5");
    assert_eq!(percent_decode("%%41"), b"%A");
}
