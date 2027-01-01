//! A complete further choice made in the game, with a two-job refusal after
//! changing homes. The two daily reports come only from the Rust simulation.
use rustcity::{
    play::{Action::*, Session},
    Game, IndoorCache, Stage, WAGE,
};
use std::{fs, io::Write};

fn main() -> Result<(), String> {
    let p = fs::read_to_string("/maps/RustCity.plan").unwrap();
    let g = fs::read_to_string("/maps/RustCity.streets").unwrap();
    let mut s = Session::new(&p, &g, 20261227)?;
    let mut game = Game::routed(&p, &g, 20261227)?;
    game.enable_routines(Stage::Context)?;
    let mut cache = IndoorCache::default();
    for t in 0..=176 {
        if t == 27 {
            s.order(s.request(Select(107)))?;
            s.order(s.request(Bike))?;
            s.order(s.request(OnTime(1)))?;
            game.select(107)?;
            game.buy_bike()?;
            game.on_time(1)?;
        }
        if t == 80 {
            s.order(s.request(Select(10)))?;
            game.select(10)?;
        }
        if t == 123 {
            s.order(s.request(Bike))?;
            game.buy_bike()?;
        }
        assert_eq!(s.world(), game.world());
        assert_eq!(s.game_bytes(), game.save());
        if t == 80 || t == 176 {
            let save = s.save();
            let path = format!("/out/exact/RustCity-choice-{t}.play");
            fs::File::create_new(path)
                .unwrap()
                .write_all(save.as_bytes())
                .unwrap();
            game = Game::load(&game.save())?;
            s = Session::load(&p, &g, &save)?;
            assert_eq!(s.game_bytes(), game.save());
            let d = s.day(s.today()).unwrap();
            let base = s.comparison(s.today())?;
            let last = s.without_last_decision(s.today())?;
            for id in [20, 21, 214, 215, 411, 413] {
                let a = d.trips[id];
                println!("tick={t} id={id} job={} at={:?} order={}/{} from={} wage={}/{}/{} cash={}/{}/{} talk={:?}/{:?}", s.world().residents[id].job,a.arrived,a.rank,a.places,a.start,a.wage,last.trips[id].wage,base.trips[id].wage,d.homes[id/2].cash,last.homes[id/2].cash,base.homes[id/2].cash,d.homes[id/2].talked,last.homes[id/2].talked);
            }
            if t == 80 {
                for (id, job) in [(20, 12), (21, 34)] {
                    let trip = d.trips[id];
                    assert_eq!(s.world().residents[id].job, job);
                    assert_eq!((trip.arrived, trip.wage), (Some(585), 0));
                }
                let tie = d.trips[20];
                assert_eq!((tie.start, tie.rank, tie.places), (259, 2, 1));
                assert_eq!(d.trips[21].places, 0);
                assert_eq!((d.trips[411].rank, d.trips[411].wage), (1, WAGE));
                assert_eq!((d.trips[413].arrived, d.trips[413].wage), (Some(570), WAGE));
                assert_eq!(base.trips[20].wage, WAGE);
                assert_eq!(base.trips[215].wage, 0);
                assert_eq!(d.homes[107].cash - base.homes[107].cash, 1800);
                assert_eq!(
                    (d.homes[107].talked, last.homes[107].talked),
                    (None, Some(455))
                );
                for i in 0..500 {
                    assert_eq!(d.trips[i].wage, last.trips[i].wage);
                }
            } else {
                assert_eq!(d.homes[10].cash - last.homes[10].cash, -4500);
                assert_eq!(d.homes[10].cash - base.homes[10].cash, -10800);
                for i in [20, 21] {
                    assert_eq!(d.trips[i].wage, WAGE);
                    assert_eq!(last.trips[i].wage, WAGE);
                }
            }
        }
        if t < 176 {
            s.tick()?;
            game.tick_planned(&mut cache, None, None)?;
        }
    }
    Ok(())
}
