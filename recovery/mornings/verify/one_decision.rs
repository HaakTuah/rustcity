//! Verify the observed first decision independently through the direct Rust API.
use rustcity::{Game, IndoorCache, Stage, play::{Session, Action::*}};
use std::{fs, io::Write};
fn main() -> Result<(), String> {
    for city in ["RustCity", "LongyearCity"] {
        let plan = fs::read_to_string(format!("/maps/{city}.plan")).unwrap();
        let streets = fs::read_to_string(format!("/maps/{city}.streets")).unwrap();
        for bike in [false, true] {
            let mut s = Session::new(&plan, &streets, 20261227)?;
            let mut direct = Game::routed(&plan, &streets, 20261227)?;
            direct.enable_routines(Stage::Context)?;
            let mut cache = IndoorCache::default();
            for tick in 0..=84 {
                if tick == 27 {
                    s.order(s.request(Select(106)))?;
                    direct.select(106)?;
                    if bike {
                        s.order(s.request(Bike))?;
                        direct.buy_bike()?;
                    }
                }
                assert_eq!(s.world(),direct.world());
                assert_eq!(s.game_bytes(),direct.save());
                if [27,28,32,33,34,35,38,39,67,70,80,84].contains(&tick) {
                    let save=s.save();
                    let resumed=Session::load(&plan,&streets,&save)?;
                    assert_eq!(resumed.save(),save);
                    assert_eq!(resumed.game_bytes(),direct.save());
                    assert_eq!(resumed.day(0),s.day(0));
                    let base = format!("/out/exact/{city}-{bike}-{tick}");
                    fs::File::create_new(format!("{base}.play")).unwrap().write_all(save.as_bytes()).unwrap();
                    fs::File::create_new(format!("{base}.rct")).unwrap().write_all(&direct.save()).unwrap();
                    if bike && city == "RustCity" && [80,84].contains(&tick) {
                        let mut visit = resumed;
                        let mut reference = Game::load(&direct.save())?;
                        reference.select(56)?;
                        visit.order(visit.request(Select(56)))?;
                        assert_eq!(visit.game_bytes(),reference.save());
                        reference.tick_planned(&mut IndoorCache::default(),None,None)?;
                        visit.tick()?;
                        reference.select(106)?;
                        visit.order(visit.request(Select(106)))?;
                        assert_eq!(visit.game_bytes(),reference.save());
                        let path=format!("/out/exact/{city}-visit-{}.play",tick+1);
                        fs::File::create_new(path).unwrap().write_all(visit.save().as_bytes()).unwrap();
                    }
                }
                if tick==84 { break; }
                s.tick()?;
                direct.tick_planned(&mut cache,None,None)?;
            }
            let day=s.day(0).unwrap();
            let no=s.comparison(0)?;
            let world=s.world();
            println!("{city} bike={bike} total={} home106={}/{} meetings={}",world.total_money(),day.homes[106].cash,no.homes[106].cash,world.routines().unwrap().counts.meetings);
            assert_eq!(day.homes.len(),250);assert_eq!(day.trips.len(),500);
            for (id,t) in day.trips.iter().enumerate() {
                let h=id/2;
                if t.won()!=no.trips[id].won() || h==106 {
                    println!("resident={id} home={h} job={} departure={:?} arrival={:?} rank={} start={} places={} paid={:?} wages={}/{} balance={}/{} talks={}/{}",world.residents[id].job,t.departed,t.arrived,t.rank,t.start,t.places,t.paid,t.wage,no.trips[id].wage,day.homes[h].cash,no.homes[h].cash,t.mind.bond.meetings,no.trips[id].mind.bond.meetings);
                }
            }
        }
    }
    Ok(())
}
