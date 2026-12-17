#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Policy {
    Legacy,
    Modern,
    VictusD,
    VictusS,
    Max,
}

const OMEN: &str = "84DA 84DB 84DC 8572 8573 8575 8600 8601 8602 8603 8604 8605 8606 8607 860A 8746 8747 8748 8749 874A 8786 8787 8788 878A 878B 878C 87B5 886B 886C 88C8 88CB 88D1 88D2 88F4 88F5 88F6 88F7 88FD 88FE 88FF 8900 8901 8902 8912 8917 8918 8949 894A 89EB 8A13 8A14 8A15 8A18 8A42 8A43 8A44 8A4D 8B9D 8B9E 8BAD 8BAF 8BB0 8BAA 8BA9 8BAB 8BCA 8BCD 8C58 8C76 8C77 8C78 8CC0 8CD0 8CD1 8D24 8D26 8D2F 8D40 8D41 8D87 8D88 8DD6 8E10 8E35 8E41 8EEC 8E9F 8E9A 8F5C 8F21";
const VICTUS: &str = "88D9 88DA 88DB 88EC 88ED 88EE 88F8 8A25 8A26 8A3D 8A3E 8B2F 8BBE 8BC2 8BC8 8BD4 8BD5 8C2D 8C2F 8C30 8C3F 8C99 8C9C 8DCD 8DD0 8DD2 8E5E 8E5F";

pub fn gaming_laptop(name: &str) -> bool {
    (name.contains("victus") || name.contains("omen"))
        && !name.contains("desktop")
        && (name.contains("laptop")
            || name.contains("notebook")
            || ["14-", "15-", "16-", "17-"]
                .iter()
                .any(|s| name.contains(s)))
}

impl Policy {
    pub fn detect(board: &str, model: &str, a: &[u8], b: &[u8]) -> Option<Self> {
        if !gaming_laptop(model)
            || a.len() != 128
            || b.len() != 128
            || a[..5] != b[..5]
            || a[..5] == [0; 5]
            || a[3] > 2
        {
            return None;
        }
        if matches!(board, "8574" | "8C3A" | "8C3B" | "8C4D" | "8BB3")
            || model.contains("17-ck2")
            || model.contains("15-dc1")
        {
            return None;
        }
        if board == "8BB1"
            && !((model.contains("omen") && model.contains("17-"))
                || (model.contains("victus") && model.contains("15-fa1")))
        {
            return None;
        }
        if board == "8BCA" && !(model.contains("16-wf") || model.contains("16-xf")) {
            return None;
        }
        let family = if model.contains("victus") {
            VICTUS
        } else {
            OMEN
        };
        if !family.split_whitespace().any(|id| id == board) && board != "8BB1" {
            return None;
        }
        if a[3] == 2 {
            return Some(Self::Max);
        }
        match board {
            "8607" | "8746" | "8747" | "8748" | "8749" | "874A" => Some(Self::Legacy),
            "88F8" | "8A25" => Some(Self::VictusD),
            "8A3D" | "8B2F" | "8BBE" | "8BD4" | "8BD5" | "8C99" | "8C9C" => Some(Self::VictusS),
            _ if a[3] == 0 => Some(Self::Legacy),
            _ => Some(Self::Modern),
        }
    }
    pub fn command(self, mode: usize) -> u8 {
        (match self {
            Self::Legacy => [2, 0, 1, 1],
            Self::VictusD => [3, 0, 1, 1],
            Self::VictusS => [0, 0, 1, 1],
            Self::Modern | Self::Max => [0x50, 0x30, 0x31, 0x31],
        })[mode]
    }
}

#[test]
fn profile_matrix() {
    let report = |version| {
        let mut r = [0u8; 128];
        r[0] = 200;
        r[3] = version;
        r
    };
    for (id, model, version, expected) in [
        ("8E5F", "victus laptop 15-fb3", 1, [80, 48, 49, 49]),
        ("874A", "omen laptop", 1, [2, 0, 1, 1]),
        ("8D87", "omen max laptop", 2, [80, 48, 49, 49]),
        ("88F8", "victus 16-d", 0, [3, 0, 1, 1]),
        ("8BD4", "victus 16-s", 1, [0, 0, 1, 1]),
        ("8BCA", "omen 16-xf", 1, [80, 48, 49, 49]),
    ] {
        let p = Policy::detect(id, model, &report(version), &report(version)).unwrap();
        assert_eq!(expected, std::array::from_fn(|i| p.command(i)));
    }
    for (id, name) in [
        ("8BCA", "omen laptop"),
        ("8D87", "omen desktop"),
        ("8E5F", "omen 15-x"),
        ("FFFF", "victus laptop"),
        ("8574", "omen laptop"),
        ("8BB3", "omen laptop"),
    ] {
        assert!(Policy::detect(id, name, &report(1), &report(1)).is_none());
    }
    for bad in [
        vec![0; 128],
        vec![1; 4],
        report(3).to_vec(),
        report(0).to_vec(),
    ] {
        assert!(Policy::detect("8E5F", "victus laptop", &report(1), &bad).is_none());
    }
}

#[test]
fn every_board_has_a_route() {
    let mut data = [0; 128];
    data[0] = 180;
    data[3] = 1;
    let mut seen = std::collections::HashSet::new();
    for (ids, name) in [
        (OMEN, "omen laptop 16-wf0"),
        (VICTUS, "victus laptop 15-fb3"),
        ("8BB1", "victus laptop 15-fa1"),
    ] {
        for id in ids.split_whitespace() {
            assert!(seen.insert(id));
            assert!(Policy::detect(id, name, &data, &data).is_some(), "{id}");
        }
    }
    println!("{} board IDs", seen.len());
}
