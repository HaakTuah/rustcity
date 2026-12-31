use super::*;
#[cfg(feature = "local-scenes")]
use crate::host::Town;
use profile::Header;
use rustcity::RoadTrip;
#[cfg(all(feature = "local-scenes", target_family = "unix"))]
mod street;

#[test]
fn label_byte_limit_precedes_world_and_row_checks() {
    // An unmapped game makes reaching the next check observable. A malformed
    // row by itself would return the same error as too many bytes.
    let game = rustcity::Game::new(8, 17).unwrap();
    let world = game.world();
    assert!(world.map.mapped_name().is_none());
    let mut labels = "é".repeat(262_144);
    assert_eq!(labels.len(), 524_288);
    let read = |s: &str| Catalog::read(s, "", world).err();
    assert_eq!(read(&labels), Some(profile::BAD_JOIN));
    labels.push('x');
    assert_eq!(read(&labels), Some(profile::BAD_DATA));
}

#[test]
fn parent_groups_cannot_move_the_scene_away_from_the_graph() {
    use bevy::ecs::system::SystemState;
    let mut world = World::new();
    let root = world.spawn(Transform::IDENTITY).id();
    let group = world.spawn((ChildOf(root), Transform::IDENTITY)).id();
    let site = world
        .spawn((ChildOf(group), Transform::from_xyz(2., 0., 3.)))
        .id();
    let mut state = SystemState::<Query<(&Transform, Option<&ChildOf>)>>::new(&mut world);
    assert!(scene::aligned(&state.get(&world).unwrap(), site, root).is_ok());
    for moved in [
        Transform::from_xyz(1., 0., 0.),
        Transform::from_rotation(Quat::from_rotation_x(0.1)),
        Transform::from_scale(Vec3::splat(0.1)),
    ] {
        *world.get_mut::<Transform>(group).unwrap() = moved;
        assert!(scene::aligned(&state.get(&world).unwrap(), site, root).is_err());
    }
    *world.get_mut::<Transform>(group).unwrap() = Transform::IDENTITY;
    *world.get_mut::<Transform>(root).unwrap() = Transform::from_xyz(0., 1., 0.);
    assert!(scene::aligned(&state.get(&world).unwrap(), site, root).is_err());
}

#[cfg(feature = "local-scenes")]
fn files(valley: bool) -> crate::inputs::Files {
    crate::inputs::files(valley).unwrap()
}

#[cfg(feature = "local-scenes")]
#[test]
fn assignment_and_surface_labels_follow_the_active_graph() {
    for valley in [false, true] {
        let town = Town::open(valley).unwrap();
        let w = town.0.world();
        let source = files(valley);
        let text = source.labels;
        let data = Catalog::read(text, source.streets, w).unwrap();
        let header = Header::read(text.lines().next().unwrap(), source.city).unwrap();
        assert_eq!(data.sites.len(), header.sites);
        assert_eq!(data.routes.len(), w.residents.len());
        assert_eq!(place_label(valley), Some(header.place));
        let mut assigned = 0;
        let mut empty = 0;
        let mut shares = 0;
        for key in data.sites.keys() {
            let roof = data.roof(key, w, 69).unwrap();
            assigned += roof.homes.len();
            empty += usize::from(roof.homes.is_empty() && roof.job.is_none());
            shares += usize::from(roof.homes.len() > 1);
            assert_eq!(roof.generation, 69);
            assert_eq!(roof.key, *key);
            assert_eq!(roof.tag, data.sites[key].tag);
            for h in roof.homes {
                assert_eq!(w.households[h].home.id, *key);
            }
        }
        assert_eq!(assigned, w.households.len());
        let mut occupancy = std::collections::BTreeMap::new();
        for h in &w.households {
            *occupancy.entry(h.home.id.as_str()).or_insert(0) += 1;
        }
        assert_eq!(shares, occupancy.values().filter(|n| **n > 1).count());
        assert_eq!(empty, header.sites - occupancy.len() - w.workplaces.len());
        let atlas = Atlas {
            catalog: data,
            ..default()
        };
        assert_eq!(atlas.credits(), Some(header.credits));
        check_actual_flags(text, w, &atlas);
    }
}

#[cfg(feature = "local-scenes")]
fn check_actual_flags(text: &str, w: &rustcity::World, atlas: &Atlas) {
    // Re-read the exported descriptions in both directions, independently
    // of the production path joining and sorting code.
    let mut edges = std::collections::BTreeMap::new();
    for row in text.lines().filter_map(|r| r.strip_prefix("E\t")) {
        let values = row
            .split('\t')
            .map(|x| x.parse::<i32>().unwrap())
            .collect::<Vec<_>>();
        let (a, b) = ([values[0], values[1]], [values[2], values[3]]);
        edges.insert([a, b], values[4]);
        edges.insert([b, a], values[4]);
    }
    for id in 0..w.residents.len() {
        let points = &w.road_trip(id).unwrap().points;
        let mut marks = 0;
        for &[a, b] in points[1..points.len() - 1].array_windows::<2>() {
            marks |= edges[&[a, b]];
        }
        assert_eq!(atlas.bridge(id), marks & 1 != 0);
        assert_eq!(atlas.caution(id), marks & 2 != 0);
    }
}

#[cfg(feature = "local-scenes")]
#[test]
fn a_wrong_world_or_type_a_truncated_route_or_duplicate_label_must_fail() {
    let town = Town::open(false).unwrap();
    let world = town.0.world();
    let source = files(false);
    let text = source.labels;
    let id = &world.households[0].home.id;
    let other = if id.starts_with("osm/way/") {
        id.replace("/way/", "/relation/")
    } else {
        id.replace("/relation/", "/way/")
    };
    for malformed in [
        files(true).labels.to_string(),
        String::new(),
        text.replacen("rustcity-land\t2", "rustcity-land\t3", 1),
        text.replace(id, &other),
        text.replacen(id, "../../building", 1),
        text.replacen(id, "<script>", 1),
        text.replacen(id, "osm/way/0", 1),
        text.replacen(id, &"8".repeat(100), 1),
        text.replacen("\nE\t", "\nE\t99999999999999\t", 1),
        text.lines()
            .take_while(|l| !l.starts_with("E\t"))
            .collect::<Vec<_>>()
            .join("\n"),
        format!("{text}{}\n", text.lines().nth(1).unwrap()),
    ] {
        assert!(Catalog::read(&malformed, source.streets, world).is_err());
    }
    assert!(Catalog::read(text, files(true).streets, world).is_err());
}

#[cfg(feature = "local-scenes")]
#[test]
fn exact_graph_and_header_counts_come_from_input() {
    let town = Town::open(false).unwrap();
    let w = town.0.world();
    let source = files(false);
    let text = source.labels;
    let (header, rows) = text.split_once('\n').unwrap();
    for field in [5, 6, 7] {
        let mut fields = header.split('\t').map(str::to_owned).collect::<Vec<_>>();
        fields[field] = (fields[field].parse::<usize>().unwrap() + 1).to_string();
        let changed = format!("{}\n{rows}", fields.join("\t"));
        assert!(Catalog::read(&changed, source.streets, w).is_err());
    }

    // Change a segment that none of today's commuters uses, keeping the
    // number of labels unchanged.
    let mut used = std::collections::BTreeSet::new();
    for id in 0..w.residents.len() {
        for &[a, b] in w.road_trip(id).unwrap().points.array_windows::<2>() {
            used.insert([a.min(b), a.max(b)]);
        }
    }
    let edge = rows
        .lines()
        .find(|r| {
            let Some(segment) = r.strip_prefix("E\t") else {
                return false;
            };
            let n = segment
                .split('\t')
                .take(4)
                .map(|n| n.parse::<i32>().unwrap())
                .collect::<Vec<_>>();
            !used.contains(&[[n[0], n[1]], [n[2], n[3]]])
        })
        .expect("the scene needs at least one non-commuting street");
    let replaced = text.replacen(edge, "E\t0\t0\t1\t1\t1", 1);
    assert!(Catalog::read(&replaced, source.streets, w).is_err());
    // Deliberately offset a place by one unit, below a render float's
    // resolution at some locations. Its authoritative position must win.
    let place = &w.households[0].home;
    let site = rows
        .lines()
        .find(|r| r.split('\t').nth(1) == Some(place.id.as_str()))
        .unwrap();
    let mut parts = site.split('\t').map(str::to_owned).collect::<Vec<_>>();
    parts[3] = format!(
        "{:.4}",
        f64::from(place.east_100um + 1) / f64::from(rustcity::PER_METRE)
    );
    let displaced = text.replacen(site, &parts.join("\t"), 1);
    assert!(Catalog::read(&displaced, source.streets, w).is_err());
}

#[test]
fn the_camera_profile_is_local_and_bounded() {
    let first = "rustcity-land\t2\tTestTown\tHamlet\t© Example\t2\t2\t1\tcombined\t200\t180\t120\t2\t0\t10\t15\t0\t0\t0\t60\t500\t25\t330";
    let view = Header::read(first, "TestTown").unwrap().settings;
    assert_eq!(view.eye, Vec3::new(0., 10., 15.));
    assert_eq!(view.target, Vec3::ZERO);
    assert_eq!(view.fov, 60.0_f32.to_radians());
    assert!(!view.roads);
    assert!(Header::read(first, "Other").is_err());
    assert!(Header::read("", "TestTown").is_err());
    for (i, value) in [
        (1, "1"),
        (1, "3"),
        (3, ""),
        (3, "../name"),
        (3, "<title>"),
        (3, "2"),
        (4, ""),
        (5, "0"),
        (5, "99999999999999999"),
        (6, "two"),
        (7, "-4"),
        (8, "unknown"),
        (9, "0"),
        (10, "210"),
        (11, "1"),
        (12, "-1"),
        (13, "181"),
        (13, "NaN"),
        (14, "inf"),
        (14, "121"),
        (15, "0"),
        (16, "301"),
        (17, "500"),
        (18, "-190"),
        (19, "180"),
        (20, "-1"),
        (21, "-1"),
        (22, "24"),
        (22, "600"),
    ] {
        let mut fields = first.split('\t').collect::<Vec<_>>();
        fields[i] = value;
        assert!(
            Header::read(&fields.join("\t"), "TestTown").is_err(),
            "field {i} accepted {value}"
        );
    }
}

#[test]
fn travel_interpolation_visits_the_bend_and_retraces_it() {
    let road = RoadTrip {
        points: vec![[0, 0], [30000, 0], [30000, 40000]],
        street_100um: 0,
        distance_100um: 70000,
    };
    for (f, p) in [
        (0., [0, 0]),
        (3. / 7., [30000, 0]),
        (0.5, [30000, 5000]),
        (1., [30000, 40000]),
    ] {
        let out = motion::offset(0, 70000, f);
        let back = motion::offset(70000, 0, 1. - f);
        assert_eq!(out, back);
        assert_eq!(road.point_at_100um(out), Some(p));
    }
    assert_eq!(motion::offset(0, (1 << 24) + 1, 1.), (1 << 24) + 1);
}
