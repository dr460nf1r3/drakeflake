use super::*;

#[test]
fn every_interval_key_reads_back() {
    for interval in Interval::ALL {
        assert_eq!(interval.key().parse::<Interval>(), Ok(interval));
    }

    assert_eq!("unknown".parse::<Interval>(), Err(UnknownInterval));
}
