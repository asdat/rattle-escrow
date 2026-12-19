include!("build/lib.rs");
fn main() {
    for b in 0..=24 {
        for s in 0..=24 {
            for x in 0..=25 {
                let out = step(b, s, 0, 0, 0, 1, 1, 1, 0, x);
                if x == 0 || x > b {
                    assert_eq!(out, (b, s, 0, 0, 0, 0));
                    continue;
                }
                assert_eq!(out, (b - x, s, x, 1, 1, 1));
                for (k, actor) in [(2, 1), (3, 2)] {
                    let settled = step(b - x, s, x, 1, 1, 2, k, actor, 1, 0);
                    assert_eq!(
                        settled,
                        if k == 2 {
                            (b - x, s + x, 0, 0, 2, 1)
                        } else {
                            (b, s, 0, 0, 2, 1)
                        }
                    );
                    assert_eq!(step(b - x, s, x, 1, 1, 2, k, 3 - actor, 1, 0).5, 0);
                    assert_eq!(step(b - x, s, x, 1, 1, 2, k, actor, 2, 0).5, 0);
                    assert_eq!(step(b - x, s, x, 1, 1, 1, k, actor, 1, 0).5, 0);
                    assert_eq!(step(settled.0, settled.1, 0, 0, 2, 3, k, actor, 1, 0).5, 0);
                }
            }
        }
    }
    assert_eq!(step(10, u64::MAX, 0, 0, 0, 1, 1, 1, 0, 1).5, 0);
    assert_eq!(step(u64::MAX, 0, 0, 0, 0, 1, 1, 1, 0, u64::MAX).2, u64::MAX);
}
