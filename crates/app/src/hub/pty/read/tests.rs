use super::*;

#[test]
fn split_utf8_waits_for_the_rest() {
    let mut bytes = "aé".as_bytes().to_vec();
    let last = bytes.pop().unwrap();

    assert_eq!(take_decoded(&mut bytes), Some("a".to_owned()));
    assert_eq!(bytes.len(), 1);
    bytes.push(last);
    assert_eq!(take_decoded(&mut bytes), Some("é".to_owned()));
    assert_eq!(take_decoded(&mut bytes), None);
}

#[test]
fn decoding_does_not_depend_on_where_the_bytes_are_split() {
    for text in ["plain", "aé", "€ and 😀", "ñ\u{1b}[1m✓\n", "😀😀"] {
        let bytes = text.as_bytes();

        for first in 0..=bytes.len() {
            for second in first..=bytes.len() {
                let mut pending = Vec::new();
                let mut decoded = String::new();

                for part in [&bytes[..first], &bytes[first..second], &bytes[second..]] {
                    pending.extend_from_slice(part);
                    decoded.extend(take_decoded(&mut pending));
                }

                assert_eq!(decoded, text, "{text:?} split at {first} and {second}");
                assert!(pending.is_empty(), "{text:?} split at {first} and {second}");
            }
        }
    }
}
