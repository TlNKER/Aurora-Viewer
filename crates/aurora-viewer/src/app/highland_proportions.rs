//! Highland: the Proportions floater. Our own avatar, as Inspect shows it
//! (`object_stage`), from the front and from the side at rest, with a guide
//! of a human body's proportions drawn over it in cyan, the body sliders of
//! Edit Shape beside it (they edit Edit Shape's draft, which saves it) and a
//! table of the guide's lengths against ours, measured from our skeleton.
use super::*;
use crate::object_stage::Place;
use crate::shape_editor::catalog;
use egui::{Color32, Pos2, Rect, RichText, Stroke, Vec2};
use glam::{Mat4, Vec3};

pub(super) const WINDOW: &str = "highland_proportions";
const CYAN: Color32 = Color32::from_rgb(0x2f, 0xe6, 0xff);
/// How far off a length may be before it is marked.
const OFF: f32 = 3.0;

pub(super) struct ProportionsUi {
    pub open: bool,
    stage: crate::ui::object_stage::StageUi,
    body: Option<(std::time::Instant, bool)>,
    /// Female (false) or male (true); None: as the shape is.
    sex: Option<bool>,
    /// Slim, Sporty, Normal, Chubby.
    build: usize,
    /// Our widths and depths (`GIRTHS`, then `ARMS`), measured on the
    /// model, and what they were measured for: the model, the sex, the
    /// height in mm.
    girths: Option<((usize, bool, i32), [Option<(f32, f32)>; GIRTH_ROWS])>,
}

impl Default for ProportionsUi {
    fn default() -> Self {
        ProportionsUi {
            open: false,
            stage: Default::default(),
            body: None,
            sex: None,
            build: NORMAL,
            girths: None,
        }
    }
}

const NORMAL: usize = 2;
const GIRTH_ROWS: usize = 11;

/// Fractions of the height, female then male.
struct Guide {
    head: f32,
    shoulders: f32,
    torso: f32,
    leg: f32,
    upper_arm: f32,
    forearm: f32,
    hand: f32,
    foot: f32,
}

const FEMALE: Guide = Guide {
    head: 0.134,
    shoulders: 0.266,
    torso: 0.367,
    leg: 0.455,
    upper_arm: 0.183,
    forearm: 0.146,
    hand: 0.111,
    foot: 0.147,
};
const MALE: Guide = Guide {
    head: 0.132,
    shoulders: 0.282,
    torso: 0.373,
    leg: 0.449,
    upper_arm: 0.185,
    forearm: 0.149,
    hand: 0.115,
    foot: 0.151,
};

/// The body's widths and depths in percent of the height, female then male,
/// at heights (fractions of the height; the neck and shoulders are placed
/// from the guide itself).
struct Girth {
    level: Level,
    female: (f32, f32),
    male: (f32, f32),
}

#[derive(Clone, Copy, PartialEq)]
enum Level {
    Neck,
    Shoulders,
    At(f32),
    Leg(f32),
    Waist,
}

const GIRTHS: [Girth; 9] = [
    Girth { level: Level::Neck, female: (7.5, 7.5), male: (8.5, 8.5) },
    Girth { level: Level::Shoulders, female: (26.6, 13.0), male: (28.2, 14.0) },
    Girth { level: Level::At(0.72), female: (21.2, 16.6), male: (21.0, 16.5) },
    Girth { level: Level::Waist, female: (18.0, 13.0), male: (19.3, 13.6) },
    Girth { level: Level::At(0.50), female: (24.0, 17.4), male: (21.3, 16.2) },
    Girth { level: Level::Leg(0.42), female: (12.0, 11.0), male: (11.5, 11.0) },
    Girth { level: Level::Leg(0.285), female: (6.0, 7.0), male: (6.5, 7.5) },
    Girth { level: Level::Leg(0.20), female: (7.5, 8.0), male: (7.5, 8.0) },
    Girth { level: Level::Leg(0.045), female: (4.5, 5.5), male: (5.0, 6.0) },
];
/// Upper arm and forearm, width then depth.
const ARMS: [((f32, f32), (f32, f32)); 2] = [((5.3, 5.6), (6.0, 6.3)), ((4.5, 4.8), (5.0, 5.3))];

/// Our skeleton at rest, in the stage's space.
struct Body {
    floor: f32,
    top: f32,
    joints: Vec<Option<Vec3>>,
}

const NAMES: [&str; 22] = [
    "mPelvis",
    "mTorso",
    "mChest",
    "mNeck",
    "mHead",
    "mSkull",
    "mShoulderLeft",
    "mElbowLeft",
    "mWristLeft",
    "mHandMiddle3Left",
    "mHipLeft",
    "mKneeLeft",
    "mAnkleLeft",
    "mToeLeft",
    "mShoulderRight",
    "mElbowRight",
    "mWristRight",
    "mHandMiddle3Right",
    "mHipRight",
    "mKneeRight",
    "mAnkleRight",
    "mToeRight",
];
const PELVIS: usize = 0;
const TORSO: usize = 1;
const CHEST: usize = 2;
const NECK: usize = 3;
const HEAD: usize = 4;
const SKULL: usize = 5;
/// Shoulder, elbow, wrist, middle finger, hip, knee, ankle, toe of a side.
const LEFT: usize = 6;
const RIGHT: usize = 14;
const SHOULDER: usize = 0;
const ELBOW: usize = 1;
const WRIST: usize = 2;
const FINGER: usize = 3;
const HIP: usize = 4;
const KNEE: usize = 5;
const ANKLE: usize = 6;
const TOE: usize = 7;

impl Body {
    /// `height` is Edit Shape's, standing on the floor: the skull joint
    /// sits well below a mesh head's top, so the skeleton can't give it.
    fn of(rig: &crate::scene::anim::Rig, rest: &[Mat4], floor: f32, height: f32) -> Option<Body> {
        let joints: Vec<Option<Vec3>> = NAMES
            .iter()
            .map(|name| rig.names.get(*name).and_then(|&j| rest.get(j)).map(|m| m.w_axis.truncate()))
            .collect();
        joints[HEAD]?;
        joints[SKULL]?;
        joints[PELVIS]?;
        (height > 0.3).then_some(Body { floor, top: floor + height, joints })
    }

    fn height(&self) -> f32 {
        self.top - self.floor
    }

    fn side(&self, side: usize, joint: usize) -> Option<Vec3> {
        self.joints[side + joint]
    }

    /// The mean of what both sides measure.
    fn both(&self, f: impl Fn(usize) -> Option<f32>) -> Option<f32> {
        match (f(LEFT), f(RIGHT)) {
            (Some(a), Some(b)) => Some((a + b) * 0.5),
            (a, b) => a.or(b),
        }
    }

    fn crotch(&self) -> Option<f32> {
        let h = self.height();
        self.both(|s| Some(self.side(s, HIP)?.z)).map(|z| z - 0.045 * h)
    }

    /// Our lengths, as the guide's (`Guide`'s order).
    fn lengths(&self) -> [Option<f32>; 8] {
        let h = self.height();
        let dist = |a: Option<Vec3>, b: Option<Vec3>| Some(a?.distance(b?));
        let shoulder_z = self.both(|s| Some(self.side(s, SHOULDER)?.z));
        let crotch = self.crotch();
        [
            self.joints[HEAD].map(|head| self.top - (head.z - 0.03 * h)),
            dist(self.side(LEFT, SHOULDER), self.side(RIGHT, SHOULDER)).map(|d| d + 0.07 * h),
            shoulder_z.zip(crotch).map(|(s, c)| s + 0.01 * h - c),
            crotch.map(|c| c - self.floor),
            self.both(|s| dist(self.side(s, SHOULDER), self.side(s, ELBOW))),
            self.both(|s| dist(self.side(s, ELBOW), self.side(s, WRIST))),
            self.both(|s| dist(self.side(s, WRIST), self.side(s, FINGER))).map(|d| d + 0.012 * h),
            self.both(|s| {
                let (ankle, toe) = (self.side(s, ANKLE)?, self.side(s, TOE)?);
                Some((toe - ankle).truncate().length() + 0.035 * h)
            }),
        ]
    }

    /// The spine's middle at a height.
    fn spine(&self, z: f32) -> Vec3 {
        let points: Vec<Vec3> = [PELVIS, TORSO, CHEST, NECK, HEAD].iter().filter_map(|&j| self.joints[j]).collect();
        along(&points, z)
    }

    /// The middle of a leg at a height.
    fn leg(&self, side: usize, z: f32) -> Option<Vec3> {
        let points: Vec<Vec3> = [HIP, KNEE, ANKLE].iter().filter_map(|&j| self.side(side, j)).collect();
        (points.len() >= 2).then(|| along(&points, z))
    }
}

/// The point of a chain at height `z`, its x and y between the joints around it.
fn along(points: &[Vec3], z: f32) -> Vec3 {
    let mut sorted = points.to_vec();
    sorted.sort_by(|a, b| a.z.total_cmp(&b.z));
    let Some(first) = sorted.first().copied() else {
        return Vec3::new(0.0, 0.0, z);
    };
    let last = *sorted.last().unwrap_or(&first);
    let at = if z <= first.z {
        first
    } else if z >= last.z {
        last
    } else {
        sorted
            .windows(2)
            .find(|w| z >= w[0].z && z <= w[1].z)
            .map(|w| w[0].lerp(w[1], (z - w[0].z) / (w[1].z - w[0].z).max(1e-5)))
            .unwrap_or(first)
    };
    Vec3::new(at.x, at.y, z)
}

/// How a build widens a girth.
fn widened(build: usize, level: Level) -> f32 {
    match build {
        0 => 0.9,
        1 => match level {
            Level::Shoulders => 1.05,
            Level::Waist => 0.95,
            _ => 1.0,
        },
        3 => 1.12,
        _ => 1.0,
    }
}

/// The height of a girth on a body of our height.
fn girth_z(body: &Body, guide: &Guide, level: Level) -> f32 {
    let h = body.height();
    let chin = body.top - guide.head * h;
    let shoulders = body.floor + (guide.leg + guide.torso) * h;
    match level {
        Level::Neck => (chin + shoulders) * 0.5,
        Level::Shoulders => shoulders,
        Level::Waist => body.floor + 0.62 * h,
        Level::At(f) | Level::Leg(f) => body.floor + f * h,
    }
}

/// How far the corners reach either way of `center` without a gap wider
/// than `gap`, kept within `low..high`; None when none is near it.
fn reach(values: &mut [f32], center: f32, gap: f32, low: f32, high: f32) -> Option<f32> {
    values.sort_by(f32::total_cmp);
    let inside = |v: f32| v >= low && v <= high;
    values.iter().any(|&v| inside(v) && (v - center).abs() <= gap).then_some(())?;
    let mut top = center;
    for &v in values.iter().filter(|&&v| v >= center && inside(v)) {
        if v - top > gap {
            break;
        }
        top = v;
    }
    let mut bottom = center;
    for &v in values.iter().rev().filter(|&&v| v <= center && inside(v)) {
        if bottom - v > gap {
            break;
        }
        bottom = v;
    }
    Some(top - bottom)
}

/// Our widths and depths at the guide's girths, measured on the model's
/// corners at rest: a thin slice at each height (across the middle of an arm
/// for the arms), the stretch around the body's (or the limb's) middle
/// without a gap, so the arms hanging beside the body are not counted.
/// The shoulders' width is the skeleton's (the arms go on from it).
fn measure_girths(points: &[Vec3], body: &Body, guide: &Guide) -> [Option<(f32, f32)>; GIRTH_ROWS] {
    let h = body.height();
    let band = 0.012 * h;
    let gap = 0.02 * h;
    let pelvis = body.joints[PELVIS].unwrap_or(Vec3::ZERO);
    let mut out = [None; GIRTH_ROWS];
    let mean = |a: Option<(f32, f32)>, b: Option<(f32, f32)>| match (a, b) {
        (Some(a), Some(b)) => Some(((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5)),
        (a, b) => a.or(b),
    };
    for (row, girth) in GIRTHS.iter().enumerate() {
        let z = girth_z(body, guide, girth.level);
        let slice: Vec<Vec3> = points.iter().filter(|p| (p.z - z).abs() < band).copied().collect();
        let across = |middle: Vec3, low: f32, high: f32, strip: f32| {
            let mut ys: Vec<f32> = slice.iter().filter(|p| (p.x - middle.x).abs() < 0.25 * h).map(|p| p.y).collect();
            let mut xs: Vec<f32> = slice.iter().filter(|p| (p.y - middle.y).abs() < strip).map(|p| p.x).collect();
            let width = reach(&mut ys, middle.y, gap, low, high)?;
            let depth = reach(&mut xs, middle.x, gap, f32::MIN, f32::MAX)?;
            Some((width, depth))
        };
        out[row] = if let Level::Leg(_) = girth.level {
            // each leg on its own side of the middle
            let leg = |side: usize| {
                let middle = body.leg(side, z)?;
                let (low, high) = if middle.y >= pelvis.y { (pelvis.y, f32::MAX) } else { (f32::MIN, pelvis.y) };
                across(middle, low, high, 0.03 * h)
            };
            mean(leg(LEFT), leg(RIGHT))
        } else {
            let middle = body.spine(z);
            let measured = across(middle, f32::MIN, f32::MAX, 0.04 * h);
            if girth.level == Level::Shoulders {
                let depth = measured.map(|m| m.1);
                body.lengths()[1].zip(depth)
            } else {
                measured
            }
        };
    }
    // the arms: across the middle of the upper arm and of the forearm
    for (i, (from, to)) in [(SHOULDER, ELBOW), (ELBOW, WRIST)].into_iter().enumerate() {
        let side = |side: usize| {
            let (a, b) = (body.side(side, from)?, body.side(side, to)?);
            let dir = (b - a).normalize_or_zero();
            if dir == Vec3::ZERO {
                return None;
            }
            let middle = (a + b) * 0.5;
            let up = dir.cross(Vec3::X).normalize_or(Vec3::Z);
            let out_of = up.cross(dir).normalize_or(Vec3::X);
            let mut ws = Vec::new();
            let mut ds = Vec::new();
            for p in points {
                let d = *p - middle;
                let along = d.dot(dir);
                if along.abs() < band && (d - dir * along).length() < 0.08 * h {
                    ws.push(d.dot(up));
                    ds.push(d.dot(out_of));
                }
            }
            Some((reach(&mut ws, 0.0, gap, f32::MIN, f32::MAX)?, reach(&mut ds, 0.0, gap, f32::MIN, f32::MAX)?))
        };
        out[GIRTHS.len() + i] = mean(side(LEFT), side(RIGHT));
    }
    out
}

fn param(id: i32) -> Option<&'static catalog::Param> {
    catalog::PARAMS.iter().find(|p| p.id == id)
}

impl App {
    /// Whether Edit Shape is drawn inside the Proportions floater this frame
    /// (and not in its own).
    pub(super) fn highland_proportions_hosts_shape(&self) -> bool {
        self.highland_proportions.open && self.shape_ui.open && self.in_world()
    }

    pub(super) fn highland_proportions_window(&mut self, ctx: &egui::Context, p: &crate::theme::Palette) {
        if !self.highland_proportions.open || !self.in_world() {
            if self.highland_proportions.stage.stage.model().is_ok() {
                self.highland_proportions.stage.stage.clear(&self.scene);
                self.highland_proportions.stage.restart();
            }
            if !self.in_world() {
                self.highland_proportions.open = false;
            }
            return;
        }
        // our outfit at rest, as Inspect and the AO preview show it
        let now = std::time::Instant::now();
        let mut body = self.highland_proportions.body;
        if let Some((own, roots)) = self.own_outfit_roots(now, &mut body) {
            let w = &self.world;
            let group = |root: &uuid::Uuid| super::inspect::stage_group(w, root);
            let stage = &mut self.highland_proportions.stage;
            // follow Edit Shape's sliders closely
            stage.stage.highland_look_again = Some(std::time::Duration::from_millis(100));
            stage.stage.update(w, &self.scene, &roots, group, Place::Worn(own), ctx, now);
            stage.worn = true;
            stage.single = true;
            stage.picking = false;
            stage.own_bar = false;
            stage.player = false;
            stage.upright = true;
            stage.light = self.settings.stage_light;
        }
        self.highland_proportions.body = body;

        // the shape: Edit Shape's draft while it is open, otherwise what we wear
        let edited = self.shape_ui.draft.as_ref().map(|d| d.edited.params.clone()).unwrap_or_default();
        let values = self
            .world
            .visual_params(&self.world.agent_id)
            .unwrap_or(self.world.server_visual_params())
            .to_vec();
        let weights = self.world.avatar_lib.shape_params.weights_with(&values, &edited);
        let shape_male = weights.get(&80).copied().unwrap_or(0.0) > 0.5;
        let sl_height = {
            let shape = self.world.avatar_lib.shape_params.shape_weights(&weights, &self.world.avatar_lib.rig);
            crate::scene::shape::body_size(&self.world.avatar_lib.rig, &shape.local_pos, &shape.scale).1 + 0.195
        };
        let model = self.highland_proportions.stage.stage.model().ok().cloned();
        let measured = model.as_ref().and_then(|m| {
            let floor = m.frame(None, m.still()).low;
            Body::of(&self.world.avatar_lib.rig, m.highland_rest(), floor, sl_height)
        });

        let ui_state = &mut self.highland_proportions;
        let male = ui_state.sex.unwrap_or(shape_male);
        let guide = if male { &MALE } else { &FEMALE };
        let guides = [
            guide.head,
            // the only width among the lengths: the build widens it
            guide.shoulders * widened(ui_state.build, Level::Shoulders),
            guide.torso,
            guide.leg,
            guide.upper_arm,
            guide.forearm,
            guide.hand,
            guide.foot,
        ];
        let lengths = measured.as_ref().map(|b| b.lengths()).unwrap_or([None; 8]);
        if let (Some(m), Some(body)) = (&model, &measured) {
            let key = (Arc::as_ptr(m) as usize, male, (body.height() * 1000.0).round() as i32);
            if ui_state.girths.as_ref().is_none_or(|g| g.0 != key) {
                let points = m.highland_points(m.still());
                ui_state.girths = Some((key, measure_girths(&points, body, guide)));
            }
        }
        let offs: Vec<Option<f32>> = lengths
            .iter()
            .zip(guides)
            .map(|(yours, g)| {
                let h = measured.as_ref()?.height();
                Some((yours.as_ref()? / (g * h) - 1.0) * 100.0)
            })
            .collect();
        // the slider that changes each length
        const SLIDER: [i32; 8] = [682, 36, 38, 692, 693, 693, 675, 515];

        let mut open = true;
        let mut edit_shape = false;
        let mut shape_out: Option<(Vec<ui::shape::Action>, Vec<i32>)> = None;
        let shape_open = self.shape_ui.open;
        let shape_controls: ui::shape::AppearanceControls = (&self.settings).into();
        let mut floater = crate::ui::widgets::Floater::new(
            WINDOW,
            aurora_i18n::tr!("highland-proportions-title"),
            egui::pos2(120.0, 80.0),
            Vec2::new(1360.0, 740.0),
        )
        .help(aurora_i18n::tr!("highland-proportions-help"));
        floater.min_size = Vec2::new(1060.0, 520.0);
        floater.show(ctx, p, &mut open, |ui| {
            let full = ui.available_rect_before_wrap();
            ui.allocate_rect(full, egui::Sense::hover());
            let left = Rect::from_min_size(full.min, Vec2::new(400.0, full.height()));
            let right = Rect::from_min_max(egui::pos2(full.right() - 310.0, full.top()), full.max);
            let middle = Rect::from_min_max(egui::pos2(left.right() + 8.0, full.top()), egui::pos2(right.left() - 8.0, full.bottom()));

            // Edit Shape itself, drawn here: the views follow its sliders
            let mut column = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(left)
                    .id_salt("shape")
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            if shape_open {
                shape_out = Some(ui::shape::show_in(
                    Some(&mut column),
                    ctx,
                    p,
                    &mut self.world,
                    &mut self.shape_ui,
                    shape_controls,
                ));
            } else {
                column.label(RichText::new(aurora_i18n::tr!("highland-proportions-edit-hint")).size(11.5).color(p.muted));
                column.add_space(4.0);
                if crate::ui::widgets::primary_button_sized(
                    &mut column,
                    p,
                    aurora_i18n::tr!("highland-proportions-edit"),
                    Vec2::new(left.width() - 8.0, 28.0),
                )
                .clicked()
                {
                    edit_shape = true;
                }
            }

            // the two views and the guide over them
            let half = (middle.width() - 8.0) * 0.5;
            let front = Rect::from_min_size(middle.min, Vec2::new(half, middle.height()));
            let side = Rect::from_min_max(egui::pos2(front.right() + 8.0, middle.top()), middle.max);
            for (rect, yaw, is_front) in [(front, 0.0, true), (side, -std::f32::consts::FRAC_PI_2, false)] {
                let mut view = ui.new_child(egui::UiBuilder::new().max_rect(rect).id_salt(if is_front { "front" } else { "side" }));
                ui_state.stage.highland_fixed = Some((yaw, 0.0));
                view.painter().rect_filled(rect, 6.0, ui_state.stage.ground(p));
                ui_state.stage.show(&mut view, p, rect, 22.0, Default::default(), "", &|_| None);
                view.painter().text(
                    rect.left_top() + Vec2::new(10.0, 6.0),
                    egui::Align2::LEFT_TOP,
                    if is_front {
                        aurora_i18n::tr!("highland-proportions-front")
                    } else {
                        aurora_i18n::tr!("highland-proportions-side")
                    },
                    egui::FontId::proportional(11.0),
                    ui_state.stage.muted(p),
                );
                if let Some(body) = &measured {
                    let painter = view.painter().with_clip_rect(rect);
                    overlay(&painter, &ui_state.stage, body, guide, male, ui_state.build, is_front);
                }
            }

            // height, sex, build and the lengths
            let mut panel = ui.new_child(egui::UiBuilder::new().max_rect(right).layout(egui::Layout::top_down(egui::Align::Min)));
            crate::ui::scroll_area::ScrollArea::vertical()
                .id_salt("highland_proportions_panel")
                .auto_shrink([false, false])
                .show(&mut panel, |ui| {
            ui.label(RichText::new(aurora_i18n::tr!("highland-proportions-height")).size(11.0).strong().color(p.muted));
            match &measured {
                Some(body) => {
                    let h = body.height();
                    let inches = (h / 0.0254).round() as i32;
                    ui.label(
                        RichText::new(format!("{:.0} cm  ·  {}′{}″", h * 100.0, inches / 12, inches % 12))
                            .size(20.0)
                            .strong()
                            .color(p.ink),
                    );
                }
                None => {
                    ui.label(RichText::new(aurora_i18n::tr!("highland-proportions-loading")).color(p.muted));
                }
            }
            ui.add_space(8.0);
            let mut chosen = male;
            ui.horizontal(|ui| {
                crate::ui::widgets::radio_value(ui, p, &mut chosen, false, aurora_i18n::tr!("shape-female"));
                crate::ui::widgets::radio_value(ui, p, &mut chosen, true, aurora_i18n::tr!("shape-male"));
            });
            if chosen != male {
                ui_state.sex = (chosen != shape_male).then_some(chosen);
            }
            ui.add_space(6.0);
            ui.label(RichText::new(aurora_i18n::tr!("highland-proportions-build")).size(11.0).strong().color(p.muted));
            crate::ui::widgets::stretched_tabs(
                ui,
                p,
                &mut ui_state.build,
                &[
                    (aurora_i18n::tr!("highland-proportions-slim"), true),
                    (aurora_i18n::tr!("highland-proportions-sporty"), true),
                    (aurora_i18n::tr!("highland-proportions-normal"), true),
                    (aurora_i18n::tr!("highland-proportions-chubby"), true),
                ],
            );
            ui.add_space(10.0);
            ui.label(RichText::new(aurora_i18n::tr!("highland-proportions-lengths")).size(11.0).strong().color(p.muted));
            let names = [
                aurora_i18n::tr!("highland-proportions-head"),
                aurora_i18n::tr!("highland-proportions-shoulders"),
                aurora_i18n::tr!("highland-proportions-torso-length"),
                aurora_i18n::tr!("highland-proportions-inside-leg"),
                aurora_i18n::tr!("highland-proportions-upper-arm"),
                aurora_i18n::tr!("highland-proportions-forearm"),
                aurora_i18n::tr!("highland-proportions-hand"),
                aurora_i18n::tr!("highland-proportions-foot"),
            ];
            egui::Grid::new("highland_proportions_lengths")
                .num_columns(4)
                .spacing(Vec2::new(10.0, 5.0))
                .show(ui, |ui| {
                    for text in [
                        "",
                        aurora_i18n::tr!("highland-proportions-guide"),
                        aurora_i18n::tr!("highland-proportions-yours"),
                        aurora_i18n::tr!("highland-proportions-off"),
                    ] {
                        ui.label(RichText::new(text).size(10.5).strong().color(p.muted));
                    }
                    ui.end_row();
                    let h = measured.as_ref().map(|b| b.height());
                    for (i, name) in names.iter().enumerate() {
                        ui.label(RichText::new(*name).size(11.5).color(p.ink));
                        let cm = |v: Option<f32>| v.map_or("–".to_owned(), |v| format!("{:.0}", v * 100.0));
                        ui.label(RichText::new(cm(h.map(|h| guides[i] * h))).size(11.5).color(CYAN));
                        ui.label(RichText::new(cm(lengths[i])).size(11.5).color(p.ink));
                        let (text, color) = match offs[i] {
                            Some(o) if o.abs() > OFF => (format!("{o:+.0}%"), CYAN),
                            Some(o) => (format!("{o:+.0}%"), p.success),
                            None => ("–".to_owned(), p.muted),
                        };
                        let r = ui.label(RichText::new(text).size(11.5).strong().color(color));
                        if let Some(slider) = param(SLIDER[i]) {
                            r.on_hover_text(aurora_i18n::tr!("highland-proportions-slider", name = slider.labels().0));
                        }
                        ui.end_row();
                    }
                });
            // the widths and depths the overlay draws, as the build makes them
            ui.add_space(12.0);
            ui.label(RichText::new(aurora_i18n::tr!("highland-proportions-widths")).size(11.0).strong().color(p.muted));
            let girth_names = [
                aurora_i18n::tr!("highland-proportions-neck"),
                aurora_i18n::tr!("highland-proportions-shoulders"),
                aurora_i18n::tr!("highland-proportions-chest"),
                aurora_i18n::tr!("highland-proportions-waist"),
                aurora_i18n::tr!("highland-proportions-hips"),
                aurora_i18n::tr!("highland-proportions-thigh"),
                aurora_i18n::tr!("highland-proportions-knee"),
                aurora_i18n::tr!("highland-proportions-calf"),
                aurora_i18n::tr!("highland-proportions-ankle"),
            ];
            let arm_names = [
                aurora_i18n::tr!("highland-proportions-upper-arm"),
                aurora_i18n::tr!("highland-proportions-forearm"),
            ];
            let mut rows: Vec<(&str, (f32, f32), f32)> = GIRTHS
                .iter()
                .zip(girth_names)
                .map(|(g, name)| (name, if male { g.male } else { g.female }, widened(ui_state.build, g.level)))
                .collect();
            for (i, name) in arm_names.into_iter().enumerate() {
                let (female, male_size) = ARMS[i];
                rows.push((name, if male { male_size } else { female }, widened(ui_state.build, Level::At(0.0))));
            }
            let yours = ui_state.girths.as_ref().map(|g| g.1).unwrap_or([None; GIRTH_ROWS]);
            egui::Grid::new("highland_proportions_widths")
                .num_columns(4)
                .spacing(Vec2::new(10.0, 5.0))
                .show(ui, |ui| {
                    for text in [
                        "",
                        aurora_i18n::tr!("highland-proportions-guide"),
                        aurora_i18n::tr!("highland-proportions-yours"),
                        aurora_i18n::tr!("highland-proportions-off"),
                    ] {
                        ui.label(RichText::new(text).size(10.5).strong().color(p.muted));
                    }
                    ui.end_row();
                    let h = measured.as_ref().map(|b| b.height());
                    let pair = |w: f32, d: f32| format!("{:.0} × {:.0}", w * 100.0, d * 100.0);
                    for (row, (name, (width, depth), factor)) in rows.into_iter().enumerate() {
                        ui.label(RichText::new(name).size(11.5).color(p.ink));
                        let guide = h.map(|h| (width / 100.0 * factor * h, depth / 100.0 * factor * h));
                        ui.label(RichText::new(guide.map_or("–".to_owned(), |g| pair(g.0, g.1))).size(11.5).color(CYAN));
                        ui.label(RichText::new(yours[row].map_or("–".to_owned(), |y| pair(y.0, y.1))).size(11.5).color(p.ink));
                        let (text, color) = match guide.zip(yours[row]) {
                            Some((g, y)) => {
                                let (ow, od) = ((y.0 / g.0 - 1.0) * 100.0, (y.1 / g.1 - 1.0) * 100.0);
                                let color = if ow.abs() > OFF || od.abs() > OFF { CYAN } else { p.success };
                                (format!("{ow:+.0} / {od:+.0}%"), color)
                            }
                            None => ("–".to_owned(), p.muted),
                        };
                        ui.label(RichText::new(text).size(11.5).strong().color(color));
                        ui.end_row();
                    }
                });
            ui.add_space(8.0);
            ui.label(RichText::new(aurora_i18n::tr!("highland-proportions-note")).size(10.5).color(p.muted));
                });
        });
        self.highland_proportions.stage.highland_fixed = None;
        if !open {
            self.highland_proportions.open = false;
        }
        if let Some((actions, visible)) = shape_out {
            // as app.rs does after Edit Shape's own floater
            if (self.shape_ui.hints, self.shape_ui.feet) != (self.settings.shape_show_hints, self.settings.shape_height_feet) {
                self.settings.shape_show_hints = self.shape_ui.hints;
                self.settings.shape_height_feet = self.shape_ui.feet;
                self.settings.save();
            }
            self.shape_ui.request_hints(&self.world, &self.scene.jobs, ctx, &visible);
            for action in actions {
                self.shape_action(action);
            }
        }
        if edit_shape && let Some(item) = crate::shape_editor::worn_shape(&self.world) {
            self.open_shape_editor(item);
        }
    }
}

/// The guide over a view of `stage`: lines at the heights of a body of our
/// height, its widths (front) or depths (side), and the arms' lengths along
/// our arms.
fn overlay(
    painter: &egui::Painter,
    stage: &crate::ui::object_stage::StageUi,
    body: &Body,
    guide: &Guide,
    male: bool,
    build: usize,
    front: bool,
) {
    let h = body.height();
    let floor = body.floor;
    let at = |fraction: f32| floor + fraction * h;
    let project = |v: Vec3| stage.highland_project(v);
    let line = |a: Vec3, b: Vec3, stroke: Stroke| {
        if let (Some(a), Some(b)) = (project(a), project(b)) {
            painter.line_segment([a, b], stroke);
        }
    };
    let faint = Stroke::new(1.0, CYAN.gamma_multiply(0.55));
    let bright = Stroke::new(2.0, CYAN);
    let pelvis = body.joints[PELVIS].unwrap_or(Vec3::ZERO);
    // across the view: y in front, x from the side
    let across = if front { Vec3::Y } else { Vec3::X };
    let chin = body.top - guide.head * h;
    let crotch = at(guide.leg);
    let shoulders = crotch + guide.torso * h;
    let levels = [
        (body.top, aurora_i18n::tr!("highland-proportions-line-top")),
        (chin, aurora_i18n::tr!("highland-proportions-line-chin")),
        (shoulders, aurora_i18n::tr!("highland-proportions-line-shoulders")),
        (crotch, aurora_i18n::tr!("highland-proportions-line-crotch")),
        (at(0.285), aurora_i18n::tr!("highland-proportions-line-knee")),
        (floor, aurora_i18n::tr!("highland-proportions-line-floor")),
    ];
    for (z, name) in levels {
        let middle = Vec3::new(pelvis.x, pelvis.y, z);
        let (a, b) = (middle - across * 0.3 * h, middle + across * 0.3 * h);
        line(a, b, faint);
        // the name at its right end on screen
        if let (Some(pa), Some(pb)) = (project(a), project(b)) {
            let end: Pos2 = if pa.x > pb.x { pa } else { pb };
            painter.text(
                end + Vec2::new(-2.0, -2.0),
                egui::Align2::RIGHT_BOTTOM,
                name,
                egui::FontId::proportional(10.0),
                CYAN.gamma_multiply(0.85),
            );
        }
    }
    // the girths, capped
    let cap = |middle: Vec3, along: Vec3, width: f32| {
        let (a, b) = (middle - along * width * 0.5, middle + along * width * 0.5);
        line(a, b, bright);
        let tick = Vec3::Z * 0.012 * h;
        for end in [a, b] {
            line(end - tick, end + tick, bright);
        }
    };
    let neck = (chin + shoulders) * 0.5;
    for girth in &GIRTHS {
        let (width, depth) = if male { girth.male } else { girth.female };
        let size = (if front { width } else { depth }) / 100.0 * h * widened(build, girth.level);
        let z = match girth.level {
            Level::Neck => neck,
            Level::Shoulders => shoulders,
            Level::Waist => at(0.62),
            Level::At(f) | Level::Leg(f) => at(f),
        };
        if let Level::Leg(_) = girth.level {
            // each leg; from the side (the camera on our right), the nearer one
            let sides: &[usize] = if front { &[LEFT, RIGHT] } else { &[RIGHT] };
            for &side in sides {
                if let Some(middle) = body.leg(side, z) {
                    cap(middle, across, size);
                }
            }
        } else {
            cap(body.spine(z), across, size);
        }
    }
    if front {
        // the arms' lengths along our arms, and their widths
        for side in [LEFT, RIGHT] {
            let (Some(shoulder), Some(elbow), Some(wrist)) = (body.side(side, SHOULDER), body.side(side, ELBOW), body.side(side, WRIST))
            else {
                continue;
            };
            let upper = (elbow - shoulder).normalize_or(Vec3::NEG_Z);
            let lower = (wrist - elbow).normalize_or(upper);
            let g_elbow = shoulder + upper * guide.upper_arm * h;
            let g_wrist = g_elbow + lower * guide.forearm * h;
            let g_tip = g_wrist + lower * guide.hand * h;
            line(shoulder, g_elbow, faint);
            line(g_elbow, g_wrist, faint);
            line(g_wrist, g_tip, faint);
            for point in [g_elbow, g_wrist, g_tip] {
                if let Some(at) = project(point) {
                    painter.circle_filled(at, 3.0, CYAN);
                }
            }
            for (i, (a, b, dir)) in [(shoulder, g_elbow, upper), (g_elbow, g_wrist, lower)].into_iter().enumerate() {
                let (female, male_size) = ARMS[i];
                let width = if male { male_size.0 } else { female.0 } / 100.0 * h * widened(build, Level::At(0.0));
                // across the arm, in the view's plane
                let normal = dir.cross(Vec3::X).normalize_or(Vec3::Z);
                cap((a + b) * 0.5, normal, width);
            }
        }
    } else {
        // the foot's length on the floor, the ankle a quarter of it from the heel
        if let Some(ankle) = body.side(RIGHT, ANKLE) {
            let length = guide.foot * h;
            let toe = body.side(RIGHT, TOE).unwrap_or(ankle + Vec3::X);
            let forward = Vec3::new((toe - ankle).x.signum(), 0.0, 0.0);
            let heel = Vec3::new(ankle.x, ankle.y, floor) - forward * 0.22 * length;
            cap(heel + forward * 0.5 * length, forward, length);
        }
    }
}
