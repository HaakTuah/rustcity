//! Shared typography, spacing and control states for the game journal.
use super::*;
use bevy::{picking::hover::Hovered, text::FontWeight};

pub(super) const MARGIN: f32 = 16.;
pub(super) const NIGHT: Color = Color::srgba_u8(12, 39, 44, 247);
pub(super) const INK: Color = Color::srgb_u8(14, 44, 47);
pub(super) const PAPER: Color = Color::srgb_u8(255, 247, 223);
pub(super) const MIST: Color = Color::srgb_u8(191, 218, 213);
pub(super) const WARM: Color = Color::srgb_u8(255, 196, 82);
pub(super) const WARN: Color = Color::srgb_u8(255, 150, 113);
pub(super) const OCEAN: Color = Color::srgb_u8(32, 92, 92);
pub(super) const RUST: Color = Color::srgb_u8(159, 60, 36);
pub(super) const DIVIDER: Color = Color::srgb_u8(60, 94, 96);
pub(super) const THREAD: Color = Color::srgb_u8(211, 200, 173);

#[cfg_attr(test, derive(Default))]
#[derive(Resource)]
pub(super) struct Fonts {
    display: Handle<Font>,
    body: Handle<Font>,
}

pub(super) fn fonts(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(Fonts {
        display: assets.load("embedded://rustcity_window/fonts/Jersey10-Regular.ttf"),
        body: assets.load("embedded://rustcity_window/fonts/DMSans.ttf"),
    });
}

pub(super) fn scale(window: Single<&Window>, mut scale: ResMut<UiScale>, book: Res<Book>) {
    let target = text_scale(window.size(), book.larger);
    if scale.0 != target {
        scale.0 = target;
    }
}

fn text_scale(size: Vec2, large: bool) -> f32 {
    let fit = (size.x / 748.).min(size.y / 700.);
    let target = if large {
        fit.min(1.65)
    } else {
        fit.min((size.y / 920.).clamp(1., 1.35))
    };
    target.max(0.1)
}

#[test]
fn reading_size_keeps_body_type_and_targets_on_small_desktops() {
    for size in [
        Vec2::new(748., 700.),
        Vec2::new(768., 900.),
        Vec2::new(1152., 720.),
        Vec2::new(1920., 1080.),
    ] {
        for large in [false, true] {
            let scale = text_scale(size, large);
            assert!(scale >= 1.);
            let logical = size / scale;
            assert!(logical.x >= 747.99 && logical.y >= 699.99);
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Type {
    Brand,
    Title,
    ClockFace,
    Heading,
    Body,
    Strong,
    Small,
}
pub(super) use Type::*;
impl Type {
    fn font(self, f: &Fonts) -> TextFont {
        let (size, face, weight) = match self {
            Brand => (38., &f.display, 400),
            Title => (40., &f.display, 400),
            ClockFace => (34., &f.display, 400),
            Heading => (19., &f.body, 720),
            Body => (16., &f.body, 480),
            Strong => (16., &f.body, 720),
            Small => (14., &f.body, 600),
        };
        TextFont {
            font: face.clone().into(),
            font_size: FontSize::Px(size),
            weight: FontWeight(weight),
            ..default()
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Skin {
    Primary,
    Dark,
    Sand,
    ActiveTab,
    Danger,
}
pub(super) use Skin::*;
impl Skin {
    fn fill(self, over: bool) -> Color {
        match (self, over) {
            (Primary, true) => Color::srgb_u8(255, 216, 131),
            (Primary, false) => WARM,
            (Dark, true) => Color::srgb_u8(50, 103, 105),
            (Dark, false) => Color::srgb_u8(29, 67, 72),
            (ActiveTab, true) => Color::srgb_u8(59, 124, 121),
            (ActiveTab, false) => OCEAN,
            (Sand, true) => Color::srgb_u8(218, 205, 173),
            (Sand, false) => Color::srgb_u8(238, 226, 196),
            (Danger, true) => Color::srgb_u8(126, 42, 26),
            (Danger, false) => RUST,
        }
    }
    fn ink(self) -> Color {
        if matches!(self, Primary | Sand) {
            INK
        } else {
            PAPER
        }
    }
    fn edge(self) -> Color {
        match self {
            Sand => Color::srgb_u8(162, 146, 112),
            Dark => Color::srgb_u8(93, 133, 132),
            ActiveTab => MIST,
            _ => Color::NONE,
        }
    }
}

#[derive(Component)]
pub(super) struct Control {
    pub(super) index: usize,
    pub(super) action: Choice,
    pub(super) primary: bool,
    pub(super) revision: (u64, u32, usize),
    pub(super) page: Page,
    pub(super) roof: Option<String>,
    skin: Skin,
}

pub(super) fn feedback(
    input: Res<controls::Input>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut buttons: Query<(
        Entity,
        &Control,
        &Hovered,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
) {
    for (id, control, over, mut fill, mut line) in &mut buttons {
        let skin = control.skin;
        let focused = input.focused(control);
        let pressed = input.down == Some(id) && mouse.pressed(MouseButton::Left);
        let edge = if focused || pressed {
            if matches!(skin, Primary | Sand) {
                INK
            } else {
                WARM
            }
        } else {
            skin.edge()
        };
        fill.set_if_neq(BackgroundColor(skin.fill(over.get() || focused)));
        line.set_if_neq(BorderColor::all(edge));
    }
}

#[test]
fn midnight_cannot_turn_comparison_focus_into_a_commute_order() {
    let mut button = Control {
        index: 8,
        action: Open(Page::Journal(0, Leaf::Compare(default()))),
        primary: false,
        revision: (1, 95, 3),
        page: Page::Live,
        roof: None,
        skin: Dark,
    };
    let mut input = controls::Input::default();
    input.tab = Some((&button).into());
    assert!(input.focused(&button));
    button.revision.1 = 96;
    button.action = Send(Intent::Order(Action::OnTime(0)));
    assert!(!input.focused(&button));
    button.action = FromRoof(4);
    button.roof = Some("osm/way/12".into());
    input.tab = Some((&button).into());
    button.roof = Some("osm/relation/12".into());
    assert!(!input.focused(&button));
}

fn rect([x, y, w, h]: [f32; 4], radius: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(x),
        top: px(y),
        width: px(w),
        height: px(h),
        border_radius: BorderRadius::all(px(radius)),
        ..default()
    }
}

pub(super) struct Sheet<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    fonts: &'a Fonts,
    pub(super) root: Entity,
    panel: Entity,
    order: usize,
    pub(super) w: f32,
    pub(super) h: f32,
    revision: (u64, u32, usize),
    page: Page,
    roof: Option<String>,
    live: bool,
    modal: bool,
}
impl<'a, 'w, 's> Sheet<'a, 'w, 's> {
    pub(super) fn new(
        commands: &'a mut Commands<'w, 's>,
        fonts: &'a Fonts,
        size: Vec2,
        stamp: &Printed,
    ) -> Self {
        let root = commands
            .spawn((
                HudRoot,
                Node {
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        Self {
            commands,
            fonts,
            root,
            panel: root,
            w: size.x,
            h: size.y,
            order: 0,
            modal: false,
            live: stamp.page == Page::Live,
            revision: (stamp.generation, stamp.tick, stamp.sequence),
            page: stamp.page,
            roof: stamp.roof.clone(),
        }
    }
    pub(super) fn box_at(&mut self, at: [f32; 4], fill: Color) {
        self.panel = self
            .commands
            .spawn((ChildOf(self.root), rect(at, 12.), BackgroundColor(fill)))
            .id();
    }
    pub(super) fn compact(&self) -> bool {
        self.w < 1080.
    }
    pub(super) fn bottom_clearance(&self) -> f32 {
        if self.w < 1010. { 61. } else { 0. }
    }
    pub(super) fn modal(&mut self) {
        self.commands.spawn((
            Modal,
            ChildOf(self.root),
            rect([0., 0., self.w, self.h], 0.),
            BackgroundColor(Color::srgba_u8(6, 23, 26, 148)),
        ));
        self.modal = true;
    }
    pub(super) fn bar(&mut self, at: [f32; 4], fill: Color) {
        self.commands.spawn((
            ChildOf(self.panel),
            rect(at, 1.),
            BackgroundColor(fill),
            Pickable::IGNORE,
        ));
    }
    pub(super) fn portraits(&mut self, at: [f32; 4], image: Handle<Image>, selected: usize) {
        use crate::landscape::roster::{COLUMNS, ROWS};
        let grid = self
            .commands
            .spawn((
                ChildOf(self.panel),
                rect(at, 0.),
                ImageNode::new(image),
                Pickable::IGNORE,
            ))
            .id();
        let w = at[2] / COLUMNS as f32;
        let h = at[3] / ROWS as f32;
        for i in 0..COLUMNS * ROWS {
            let mut cell = rect(
                [(i % COLUMNS) as f32 * w, (i / COLUMNS) as f32 * h, w, h],
                2.,
            );
            let chosen = i == selected;
            cell.border = UiRect::all(px(if chosen { 2. } else { 0.5 }));
            self.commands.spawn((
                ChildOf(grid),
                cell,
                residents::Pair {
                    h: i,
                    generation: self.revision.0,
                },
                BorderColor::all(if chosen { WARM } else { DIVIDER }),
            ));
        }
    }

    pub(super) fn line(
        &mut self,
        [x, y]: [f32; 2],
        kind: Type,
        colour: Color,
        value: impl Into<String>,
    ) {
        self.commands.spawn((
            ChildOf(self.panel),
            Node {
                position_type: PositionType::Absolute,
                left: px(x),
                top: px(y),
                ..default()
            },
            Text::new(value),
            kind.font(self.fonts),
            TextColor(colour),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ));
    }
    pub(super) fn paragraph(
        &mut self,
        [x, y, w]: [f32; 3],
        colour: Color,
        value: impl Into<String>,
    ) {
        self.commands.spawn((
            ChildOf(self.panel),
            Node {
                position_type: PositionType::Absolute,
                left: px(x),
                top: px(y),
                width: px(w),
                ..default()
            },
            Text::new(value),
            Body.font(self.fonts),
            TextColor(colour),
            Pickable::IGNORE,
        ));
    }
    pub(super) fn counter(&mut self, at: [f32; 4], label: String) {
        let mut node = rect(at, 0.);
        node.justify_content = JustifyContent::Center;
        node.align_items = AlignItems::Center;
        self.commands
            .spawn((ChildOf(self.panel), node, Pickable::IGNORE))
            .with_child((
                Text::new(label),
                Small.font(self.fonts),
                TextColor(OCEAN),
                TextLayout::no_wrap().with_justify(Justify::Center),
                Pickable::IGNORE,
            ));
    }
    pub(super) fn button(
        &mut self,
        at: [f32; 4],
        skin: Skin,
        caption: impl Into<String>,
        action: Choice,
    ) {
        let mut node = rect(at, 7.);
        node.justify_content = JustifyContent::Center;
        node.align_items = AlignItems::Center;
        node.border = UiRect::all(px(2));
        let disabled = action == Disabled;
        let mut button = self.commands.spawn((
            ChildOf(self.panel),
            node,
            BackgroundColor(if disabled { DIVIDER } else { skin.fill(false) }),
            BorderColor::all(if disabled { Color::NONE } else { skin.edge() }),
        ));
        if !disabled && (self.live || self.modal) {
            button.insert((
                Control {
                    index: self.order,
                    action,
                    primary: skin == Primary,
                    revision: self.revision,
                    page: self.page,
                    roof: if matches!(action, FromRoof(_)) {
                        self.roof.clone()
                    } else {
                        None
                    },
                    skin,
                },
                Hovered::default(),
            ));
            self.order += 1;
        }
        button.with_child((
            Text::new(caption),
            Strong.font(self.fonts),
            TextLayout::no_wrap(),
            TextColor(if disabled { MIST } else { skin.ink() }),
            Pickable::IGNORE,
        ));
    }
}
