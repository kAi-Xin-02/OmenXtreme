pub type Rgb = [u8; 3];
pub type Palette = [Rgb; 4];

pub fn zone_count(kind: u8) -> Option<usize> {
    match kind {
        1 | 2 => Some(4),
        4 | 5 => Some(1),
        _ => None,
    }
}
pub fn decode(table: &[u8]) -> Palette {
    std::array::from_fn(|i| {
        let n = 25 + i * 3;
        [table[n], table[n + 1], table[n + 2]]
    })
}
pub fn encode(table: &[u8], colors: Palette, count: usize) -> Vec<u8> {
    let mut payload = table.to_vec();
    for (dest, src) in payload[25..37].chunks_exact_mut(3).zip(colors).take(count) {
        dest.copy_from_slice(&src);
    }
    payload
}
#[test]
fn hp_layouts() {
    for kind in [1, 2] {
        assert_eq!(zone_count(kind), Some(4));
    }
    for kind in [4, 5] {
        assert_eq!(zone_count(kind), Some(1));
    }
    for kind in [0, 3, 6, 255] {
        assert_eq!(zone_count(kind), None);
    }
    let orig: Vec<u8> = (0..128).collect();
    let colors = [[1, 2, 3], [4, 5, 6], [7, 8, 9], [10, 11, 12]];
    let single = encode(&orig, colors, 1);
    assert_eq!(&single[28..], &orig[28..]);
    let four = encode(&orig, colors, 4);
    assert_eq!(&four[..25], &orig[..25]);
    assert_eq!(&four[37..], &orig[37..]);
    assert_eq!(decode(&four), colors);
}
