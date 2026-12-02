use fickle_engine::world::{Params, World, MAX_AMOUNT};

#[test]
fn e2_same_as_reference() {
    for den in [8u64, 1024, 65536] {
        let p = Params {
            width: 48,
            height: 32,
            species: 2,
            den,
            num: vec![den / 8, den / 8],
            seed: 11,
        };
        let mut a = World::new(p).unwrap();
        a.fill_uneven(MAX_AMOUNT as u64).unwrap();
        let mut b = a.clone();
        for step in 0..300 {
            a.advance(3);
            b.advance_reference(3);
            assert_eq!(a.cells, b.cells, "den {} step {}", den, step);
        }
        println!("e2 den {} ok", den);
    }
}

fn small(den: u64, num: u64) -> Result<World, String> {
    World::new(Params { width: 4, height: 4, species: 1, den, num: vec![num], seed: 1 })
}

#[test]
fn e2_refuses_bad_den() {
    assert!(small(1000, 100).is_err());
}

#[test]
fn e2_refuses_big_den() {
    assert!(small(131072, 1).is_err());
}

#[test]
fn e2_refuses_big_amount() {
    let mut w = small(8, 1).unwrap();
    assert!(w.put(0, 0, 0, MAX_AMOUNT + 1).is_err());
}
