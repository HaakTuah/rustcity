//! Private comparison across pointer widths. Observers only, built directly against rustcity.
//! The x86 host runs continuously. Its Wasm peer must repeatedly restore.
use rustcity::{
    play::{Action, Session},
    Activity, Priority,
};
use std::io::Write;

const LOW: u64 = 20_261_227;
const HIGH: u64 = LOW + (1u64 << 48);
const LAST: u32 = 96;
fn inputs(which: u32) -> (&'static str, &'static str, &'static str) {
    let island = include_str!("/pack/RustCity.plan");
    match which {
        0 => (
            island,
            include_str!("/lab/pack/RustCity.streets"),
            include_str!("/lab/evidence/journals/RustCity-reconsider-28.play"),
        ),
        1 => (
            include_str!("/pack/LongyearCity.plan"),
            include_str!("/pack/LongyearCity.streets"),
            include_str!("/lab/evidence/journals/LongyearCity-reconsider-28.play"),
        ),
        2 => (
            island,
            include_str!("/pack/RustCity.streets"),
            include_str!("/prior/RustCity-reconsider-28.play"),
        ),
        _ => unreachable!(),
    }
}
fn issue(s: &mut Session, a: Action) {
    s.order(s.request(a)).unwrap()
}
struct Probe {
    s: Session,
    which: u32,
    variant: u32,
    cash: i64,
    next: u32,
    data: Vec<u8>,
}
impl Probe {
    fn new(which: u32, variant: u32) -> Self {
        assert!(variant < 5);
        let (p, g, _) = inputs(which);
        let seed = if variant == 4 { HIGH } else { LOW };
        let s = Session::new(p, g, seed).unwrap();
        assert_eq!(s.world().seed, seed);
        if seed == HIGH {
            let base = Session::new(p, g, LOW).unwrap();
            assert_eq!(LOW as u32, HIGH as u32);
            assert!(base
                .world()
                .households
                .iter()
                .zip(&s.world().households)
                .any(|(x, y)| x.cash != y.cash));
        }
        Self {
            which,
            variant,
            cash: s.world().total_money(),
            s,
            next: 0,
            data: Vec::new(),
        }
    }
    fn frame(&mut self, restore: bool) {
        let s = &mut self.s;
        let tick = self.next;
        assert!(tick <= LAST);
        if tick != 0 {
            s.tick().unwrap()
        }
        self.next += 1;
        assert_eq!(s.world().tick, tick);
        let (p, g, example) = inputs(self.which);
        let household = if matches!(self.variant, 0 | 4) {
            23
        } else {
            129
        };
        if tick == 27 {
            issue(s, Action::Select(household));
            match self.variant {
                1 => issue(s, Action::Priority(Priority::Together)),
                2 => issue(s, Action::Bike),
                3 => {
                    issue(s, Action::Plan(0, Activity::Breakfast));
                    assert!(s.pending(129).is_some());
                }
                _ => (),
            }
            issue(s, Action::Select(if household == 23 { 33 } else { 106 }));
        }
        if (household == 23 && tick == 28) || (household == 129 && tick == 80) {
            issue(s, Action::Select(household))
        }
        if self.variant == 0 && tick == 28 {
            assert_eq!(s.save(), example)
        }
        if tick == 84 {
            issue(s, Action::Select(249))
        }
        if restore && [1, 27, 28, 31, 34, 55, 79, 95, 96].contains(&tick) {
            let stale = s.request(Action::Select(0));
            let checkpoint = s.save();
            *s = Session::load(p, g, &checkpoint).unwrap();
            assert!(s.order(stale).is_err());
            assert_eq!(s.save(), checkpoint);
        }
        let world = s.world();
        assert_eq!(world.households.len(), 250);
        assert_eq!(world.residents.len(), 500);
        assert_eq!(world.total_money(), self.cash);
        world.audit().unwrap();
        let out = &mut self.data;
        out.clear();
        out.extend_from_slice(&s.game_bytes());
        out.extend_from_slice(s.save().as_bytes());
        writeln!(out, "\norders {:?}", s.orders()).unwrap();
        for h in 0..250 {
            writeln!(out, "{} {:?} {:?}", h, s.pending(h), s.minutes(h)).unwrap();
        }
        for i in 0..500 {
            let trip = world.road_trip(i).unwrap();
            if tick == 0 {
                for (point, distance) in trip.measured_points() {
                    out.extend_from_slice(&point[0].to_le_bytes());
                    out.extend_from_slice(&point[1].to_le_bytes());
                    out.extend_from_slice(&distance.to_le_bytes());
                }
            }
            writeln!(
                out,
                "{} {:?} {:?}",
                i,
                world.road_offset_100um(i),
                world.road_position_100um(i)
            )
            .unwrap();
        }
        let d = s.day(s.today()).unwrap();
        assert_eq!(d.trips.len(), 500);
        assert_eq!(d.homes.len(), 250);
        writeln!(out, "{:?}", d).unwrap();
        if tick == LAST {
            writeln!(out, "previous {:?}", s.day(0).unwrap()).unwrap()
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    assert_eq!(usize::BITS, 64);
    let mut dest = std::io::stdout().lock();
    for town in 0..3 {
        for variant in 0..5 {
            let mut ctx = Probe::new(town, variant);
            for _ in 0..=LAST {
                ctx.frame(false);
                dest.write_all(&(ctx.data.len() as u32).to_le_bytes())
                    .unwrap();
                dest.write_all(&ctx.data).unwrap();
            }
        }
    }
}
#[cfg(target_arch = "wasm32")]
mod wasm {
    use super::*;
    use std::cell::RefCell;
    thread_local! {static LAB:RefCell<Option<Probe>>=const{RefCell::new(None)};}
    #[no_mangle]
    pub extern "C" fn reset(which: u32, variant: u32) {
        assert_eq!(usize::BITS, 32);
        LAB.with(|cell| *cell.borrow_mut() = Some(Probe::new(which, variant)))
    }
    #[no_mangle]
    pub extern "C" fn advance() -> u32 {
        LAB.with(|cell| {
            let mut lab = cell.borrow_mut();
            let p = lab.as_mut().unwrap();
            p.frame(true);
            u32::try_from(p.data.len()).unwrap()
        })
    }
    // The host compares its borrowed view synchronously before the next call.
    #[no_mangle]
    pub extern "C" fn start() -> *const u8 {
        LAB.with(|cell| cell.borrow().as_ref().unwrap().data.as_ptr())
    }
}
