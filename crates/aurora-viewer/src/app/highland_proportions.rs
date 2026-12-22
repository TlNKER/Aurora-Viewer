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

#[derive(Default)]
pub(super) struct ProportionsUi {
    pub open: bool,
    stage: crate::ui::object_stage::StageUi,
    body: Option<(std::time::Instant, bool)>,
    /// Female (false) or male (true); None: as the shape is.
    sex: Option<bool>,
    /// Slim, Sporty, Normal, Chubby, Overweight.
    build: usize,
}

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

/// The sliders: Body, Torso, Legs.
const SLIDERS: [(&str, &[i32]); 3] = [
    ("body", &[33, 34, 637, 682]),
    ("torso", &[649, 678, 683, 36, 38, 693, 675, 676, 157]),
    ("legs", &[652, 692, 37, 795, 841, 515]),
];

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
    fn of(rig: &crate::scene::anim::Rig, rest: &[Mat4], floor: f32) -> Option<Body> {
        let joints: Vec<Option<Vec3>> = NAMES
            .iter()
            .map(|name| rig.names.get(*name).and_then(|&j| rest.get(j)).map(|m| m.w_axis.truncate()))
            .collect();
        let (head, skull) = (joints[HEAD]?, joints[SKULL]?);
        joints[PELVIS]?;
        // LLAvatarAppearance::computeBodySize takes the skull's offset √2
        // times: the top of the head
        let top = skull.z + (std::f32::consts::SQRT_2 - 1.0) * (skull.z - head.z);
        (top - floor > 0.3).then_some(Body { floor, top, joints })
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
            self.joints[HEAD].map(|head| self.top - (head.z - 0.05 * h)),
            dist(self.side(LEFT, SHOULDER), self.side(RIGHT, SHOULDER)).map(|d| d + 0.07 * h),
            shoulder_z.zip(crotch).map(|(s, c)| s + 0.01 * h - c),
            crotch.map(|c| c - self.floor),
            self.both(|s| dist(self.side(s, SHOULDER), self.side(s, ELBOW))),
            self.both(|s| dist(self.side(s, ELBOW), self.side(s, WRIST))),
            self.both(|s| dist(self.side(s, WRIST), self.side(s, FINGER))).map(|d| d + 0.012 * h),
            self.both(|s| {
                let (ankle, toe) = (self.side(s, ANKLE)?, self.side(s, TOE)?);
                Some((toe - ankle).truncate().length() + 0.05 * h)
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
        4 => 1.25,
        _ => 1.0,
    }
}

fn param(id: i32) -> Option<&'static catalog::Param> {
    catalog::PARAMS.iter().find(|p| p.id == id)
}

impl App {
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
            stage.stage.update(w, &self.scene, &roots, group, Place::Worn(own), ctx, now);
            stage.worn = true;
            stage.single = true;
            stage.picking = false;
            stage.bar_face = false;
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
        let editable = self
            .shape_ui
            .draft
            .as_ref()
            .is_some_and(|d| d.pending.is_none() && d.can_modify(&self.world));
        let model = self.highland_proportions.stage.stage.model().ok().cloned();
        let measured = model.as_ref().and_then(|m| {
            let floor = m.frame(None, m.still()).low;
            Body::of(&self.world.avatar_lib.rig, m.highland_rest(), floor)
        });

        let ui_state = &mut self.highland_proportions;
        let male = ui_state.sex.unwrap_or(shape_male);
        let guide = if male { &MALE } else { &FEMALE };
        let guides = [
            guide.head,
            guide.shoulders,
            guide.torso,
            guide.leg,
            guide.upper_arm,
            guide.forearm,
            guide.hand,
            guide.foot,
        ];
        let lengths = measured.as_ref().map(|b| b.lengths()).unwrap_or([None; 8]);
        let offs: Vec<Option<f32>> = lengths
            .iter()
            .zip(guides)
            .map(|(yours, g)| {
                let h = measured.as_ref()?.height();
                Some((yours.as_ref()? / (g * h) - 1.0) * 100.0)
            })
            .collect();
        let off = |i: usize| offs[i].is_some_and(|o| o.abs() > OFF);
        // the slider that changes each length
        let flagged: Vec<i32> = [
            (0, 682),
            (1, 36),
            (2, 38),
            (3, 692),
            (4, 693),
            (5, 693),
            (6, 675),
            (7, 515),
        ]
        .iter()
        .filter(|(i, _)| off(*i))
        .map(|(_, id)| *id)
        .collect();

        let mut open = true;
        let mut changes: Vec<(i32, f32)> = Vec::new();
        let mut edit_shape = false;
        let mut save = false;
        let dirty = self.shape_ui.draft.as_ref().is_some_and(|d| d.dirty());
        let sex_shown = if male { 2 } else { 1 };
        let mut floater = crate::ui::widgets::Floater::new(
            WINDOW,
            aurora_i18n::tr!("highland-proportions-title"),
            egui::pos2(120.0, 80.0),
            Vec2::new(1040.0, 660.0),
        )
        .help(aurora_i18n::tr!("highland-proportions-help"));
        floater.min_size = Vec2::new(820.0, 480.0);
        floater.show(ctx, p, &mut open, |ui| {
            let full = ui.available_rect_before_wrap();
            ui.allocate_rect(full, egui::Sense::hover());
            let left = Rect::from_min_size(full.min, Vec2::new(250.0, full.height()));
            let right = Rect::from_min_max(egui::pos2(full.right() - 250.0, full.top()), full.max);
            let middle = Rect::from_min_max(egui::pos2(left.right() + 8.0, full.top()), egui::pos2(right.left() - 8.0, full.bottom()));

            // the sliders
            let mut column = ui.new_child(egui::UiBuilder::new().max_rect(left).layout(egui::Layout::top_down(egui::Align::Min)));
            if !editable {
                let text = if self.shape_ui.draft.is_some() {
                    aurora_i18n::tr!("highland-proportions-readonly")
                } else {
                    aurora_i18n::tr!("highland-proportions-edit-hint")
                };
                column.label(RichText::new(text).size(11.5).color(p.muted));
                if self.shape_ui.draft.is_none()
                    && crate::ui::widgets::primary_button_sized(
                        &mut column,
                        p,
                        aurora_i18n::tr!("highland-proportions-edit"),
                        Vec2::new(left.width() - 8.0, 28.0),
                    )
                    .clicked()
                {
                    edit_shape = true;
                }
                column.add_space(4.0);
            } else if crate::ui::widgets::primary_button_sized(
                &mut column,
                p,
                aurora_i18n::tr!("highland-proportions-save"),
                Vec2::new(left.width() - 8.0, 28.0),
            )
            .on_hover_text(aurora_i18n::tr!("highland-proportions-save-tip"))
            .clicked()
                && dirty
            {
                save = true;
            }
            crate::ui::scroll_area::ScrollArea::vertical()
                .id_salt("highland_proportions_sliders")
                .auto_shrink([false, false])
                .show(&mut column, |ui| {
                    ui.add_enabled_ui(editable, |ui| {
                        for (group, ids) in SLIDERS {
                            let title = match group {
                                "body" => aurora_i18n::tr!("highland-proportions-body"),
                                "torso" => aurora_i18n::tr!("highland-proportions-torso"),
                                _ => aurora_i18n::tr!("highland-proportions-legs"),
                            };
                            ui.add_space(6.0);
                            ui.label(RichText::new(title.to_uppercase()).size(11.0).strong().color(p.muted));
                            for id in ids.iter().copied() {
                                let Some(param) = param(id).filter(|param| param.sex & sex_shown != 0) else {
                                    continue;
                                };
                                let value = weights.get(&id).copied().unwrap_or(param.default).clamp(param.min, param.max);
                                let marked = flagged.contains(&id);
                                let mut percent = (value - param.min) / (param.max - param.min) * 100.0;
                                ui.horizontal(|ui| {
                                    let label = RichText::new(param.labels().0).size(12.0);
                                    let label = if marked { label.color(CYAN).strong() } else { label.color(p.ink) };
                                    ui.add_sized(Vec2::new(96.0, 18.0), egui::Label::new(label).truncate());
                                    ui.spacing_mut().slider_width = (ui.available_width() - 44.0).max(60.0);
                                    let r = ui.add(egui::Slider::new(&mut percent, 0.0..=100.0).show_value(false));
                                    ui.label(
                                        RichText::new(format!("{percent:.0}"))
                                            .size(11.5)
                                            .color(if marked { CYAN } else { p.muted }),
                                    );
                                    if r.changed() {
                                        changes.push((id, param.min + (param.max - param.min) * percent / 100.0));
                                    }
                                });
                            }
                        }
                    });
                });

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
            let ui = &mut panel;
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
            ui.label(
                RichText::new(aurora_i18n::tr!(
                    "highland-proportions-sl-height",
                    value = aurora_i18n::number(sl_height as f64, 2)
                ))
                .size(11.0)
                .color(p.muted),
            );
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
                    (aurora_i18n::tr!("highland-proportions-overweight"), true),
                ],
            );
            ui.add_space(10.0);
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
                        ui.label(RichText::new(text).size(11.5).strong().color(color));
                        ui.end_row();
                    }
                });
            ui.add_space(8.0);
            ui.label(RichText::new(aurora_i18n::tr!("highland-proportions-note")).size(10.5).color(p.muted));
        });
        self.highland_proportions.stage.highland_fixed = None;
        if !open {
            self.highland_proportions.open = false;
        }
        if !changes.is_empty()
            && let Some(draft) = &mut self.shape_ui.draft
        {
            for (id, value) in changes {
                if let Some(param) = param(id) {
                    draft.set(param, value);
                }
            }
            self.shape_ui.changed(&mut self.world);
        }
        if save {
            self.shape_action(ui::shape::Action::Save(None));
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
