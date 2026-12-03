mod common;

#[test]
fn fixtures_load() {
    assert_eq!(common::cases("golay24128_encode").len(), 4096);
    assert_eq!(common::cases("golay24128_encode")[1].1.len(), 3);
}
