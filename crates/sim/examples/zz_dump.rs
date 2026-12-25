use benskin_sim::map::Map;
use std::time::Instant;
fn main() {
    let seed = std::env::args().nth(1).map_or(21, |s| s.parse().unwrap());
    let m = Map::of(
        benskin_sim::region::Region::from_key(&std::env::args().nth(2).unwrap()).unwrap(),
        seed,
    );
    macro_rules! t {
        ($n:expr,$e:expr) => {{
            let s = Instant::now();
            let r = $e;
            eprintln!("{} {:?}", $n, s.elapsed());
            r
        }};
    }
    let b = t!("buildings", m.buildings());
    let o = t!("objects", m.objects());
    let v = t!("vehicles", m.vehicles());
    let p = t!("pits", m.pits(&[]));
    let l = t!("lamps", m.lamps());
    let st = t!("stops", m.stops());
    let sp = t!("spots", benskin_sim::spots::Places::of(&m));
    t!("destinations", benskin_sim::destination::Destinations::of(&m));
    t!("waiting", benskin_sim::waiting::WaitingPlaces::of(&m));
    eprintln!(
        "streets {} buildings {} objects {} vehicles {} pits {} lamps {} stops {} spots {}",
        m.streets.len(),
        b.len(),
        o.len(),
        v.len(),
        p.len(),
        l.len(),
        st.len(),
        sp.spots.len()
    );
    for a in &m.ground {
        println!("G {} {} {} {}", a.low.0, a.low.1, a.high.0, a.high.1);
    }
    for s in &m.streets {
        println!("S {} {} {} {} {} {:?}", s.from.0, s.from.1, s.to.0, s.to.1, s.quality, s.life);
    }
    for x in &b {
        print!("B {:?}", x.kind);
        for c in x.area.corners() {
            print!(" {} {}", c.0, c.1);
        }
        println!();
    }
    for x in &v {
        print!("V {:?}", x.kind);
        for c in x.area.corners() {
            print!(" {} {}", c.0, c.1);
        }
        println!();
    }
    for x in &o {
        println!("O {:?} {} {}", x.kind, x.at.0, x.at.1);
    }
    for x in &sp.spots {
        println!("P {} {}", x.at.0, x.at.1);
    }
}
