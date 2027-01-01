//! Expected roster colours from direct routed Game runs, with no client.
use rustcity::{Game, IndoorCache, Stage, Phase};
use std::{fs, path::Path};

fn main() -> Result<(), String> {
    let mut cache = IndoorCache::default();
    for city in ["RustCity", "LongyearCity"] {
        let plan = fs::read_to_string(format!("/maps/{city}.plan")).unwrap();
        let streets = fs::read_to_string(format!("/maps/{city}.streets")).unwrap();
        let mut game = Game::routed(&plan,&streets,20261227)?;
        game.enable_routines(Stage::Context)?;
        for tick in 0..=84 {
            if tick == 27 {
                game.select(106)?;
                game.buy_bike()?;
            }
            if [27,32,33,34,35,39,84].contains(&tick) {
                let base=format!("/out/exact/{city}-true-{tick}");
                assert_eq!(game.save(),fs::read(format!("{base}.rct")).unwrap());
                let chars:String=game.world().residents.iter().map(|r| match r.phase {
                    Phase::Working(_) => 'W', Phase::Home => 'H',
                    Phase::Outbound(_) | Phase::Inbound(_) => 'T',
                }).collect();
                let dest=format!("{base}.phase");
                if Path::new(&dest).exists() {assert_eq!(fs::read_to_string(&dest).unwrap(),chars)}
                else {fs::write(&dest,&chars).unwrap()}
                println!("{city} {tick} counts H/W/T {:?}",['H','W','T'].map(|c|chars.matches(c).count()));
            }
            game.tick_planned(&mut cache,None,None)?;
        }
    }
    Ok(())
}
