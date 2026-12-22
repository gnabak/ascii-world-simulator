//! `json_num` keeps the sign of zero, which `==` cannot see (gap left by the
//! PR #19 review). Protected by `contracts.lock`.

use ascii_cli::json_num;

#[test]
fn zero_keeps_its_sign() {
    for v in [0.0, -0.0_f64] {
        let s = json_num(v);
        assert_eq!(s.parse::<f64>().map(f64::to_bits), Ok(v.to_bits()), "{v:?} wrote {s}");
    }
}
