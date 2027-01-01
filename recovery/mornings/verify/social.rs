//! Direct social decision, persisted pending while a different household is active.
use rustcity::{Activity::Talk, Game, IndoorCache, Stage, play::{Action::*, PlanOutcome, Session}};
use std::fs;
fn main()->Result<(),String>{
 for city in ["RustCity","LongyearCity"]{
    let plan=fs::read_to_string(format!("/maps/{city}.plan")).unwrap();
    let streets=fs::read_to_string(format!("/maps/{city}.streets")).unwrap();
    let mut base=Session::new(&plan,&streets,20261227)?;
    let mut direct=Game::routed(&plan,&streets,20261227)?;
    direct.enable_routines(Stage::Context)?;
    for _ in 0..27 {direct.tick()?;base.tick()?;}
    let mut ordinary=Session::load(&plan,&streets,&base.save())?;
    for _ in 27..84 {ordinary.tick()?;}
    let mut example=None;
    for h in 0..250 {
        if ordinary.day(0).unwrap().homes[h].talked.is_some(){continue;}
        direct.select(h)?;
        let Ok(choice)=direct.plan(1,Talk) else{continue;};
        if choice.opens()>=416 {continue;}
        let mut s=Session::load(&plan,&streets,&base.save())?;
        s.order(s.request(Select(h)))?;
        s.order(s.request(Plan(1,Talk)))?;
        for _ in 0..2{s.tick()?;}
        let outcome=s.day(0).unwrap();let compare=s.comparison(0)?;
        let starts=outcome.homes[h].talked;
        if starts.is_some() && compare.homes[h].talked.is_none(){
            println!("{city} first qualifying household {h} ordered 405 planned {} completed {starts:?}",choice.opens());
            example=Some(h);
            break;
        }
    }
    let h=example.expect("a home where the conversation makes a difference");
    let mut s=base;
    s.order(s.request(Select(h)))?;
    direct.select(h)?;
    let mut request=Some(direct.plan(1,Talk)?);
    let mut cache=IndoorCache::default();
    s.order(s.request(Plan(1,Talk)))?;
    assert_eq!(s.orders().last().unwrap().outcome(),Some(PlanOutcome::Pending));
    assert_eq!(s.pending(h),request.as_ref());
    let second=106;
    assert_ne!(h,second);
    s.order(s.request(Select(second)))?;
    direct.select(second)?;
    for tick in 27..=84 {
        if tick==29 {s.order(s.request(Select(h)))?;direct.select(h)?;}
        assert_eq!(s.world(),direct.world());
        assert!(s.game_bytes()==direct.save());
        if [27,28,29,30,84].contains(&tick) {
            let bytes=s.save();
            let restored=Session::load(&plan,&streets,&bytes)?;
            assert!(restored.save()==bytes && restored.world()==s.world());
            assert_eq!(restored.orders(),s.orders());
            assert_eq!(restored.pending(h),s.pending(h));
            assert_eq!(restored.minutes(h),s.minutes(h));
            assert_eq!(restored.day(0),s.day(0));
            s=restored;
            let base=s.comparison(0)?;
            let day=s.day(0).unwrap();
            for i in [h*2,h*2+1]{
               let a=day.trips[i];let b=base.trips[i];
               println!("{city} tick={tick} home={h} resident={i} active={} order={:?} played={:?} ordinary={:?} wages={}/{} cash={}/{}",
                   s.active(),s.orders()[1].outcome(),a.mind.bond,b.mind.bond,a.wage,b.wage,day.homes[h].cash,base.homes[h].cash);
               if tick>=29 {assert!(a.mind.bond.meetings>b.mind.bond.meetings);}
            }
            fs::write(format!("/out/social/{city}-{h}-{tick}.play"),bytes).unwrap();
        }
        if tick==84 {break;}
        s.tick()?;
        direct.tick_planned(&mut cache,request.as_mut(),None)?;
        if request.as_ref().is_some_and(|q|q.expired(tick+1)) {request=None;}
    }
 }
 Ok(())
}
