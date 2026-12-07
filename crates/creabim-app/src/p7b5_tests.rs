//! P-7 fase B-5 (docs/prestazioni/p7-piano.md, B-5; DF-5): the plan's
//! linework and fills drawn by the graphics card from the drawing kept in
//! its own coordinates, at every zoom and pan as at rest.
//!
//! The card cannot be read here (no GPU in the tests; the shader itself is
//! tried in `plangpu_tests`): what the plan asks it to draw is recorded
//! (`plangpu::SEEN`), with everything else the frame paints, and compared
//! frame against frame: in motion and at rest at the same view, and kept
//! (what changed only sent again) against made afresh.

use super::b2::checking;
use super::equivalenza::up_to_last;
use super::riferimenti::{clicks_to_finish, POINTS};
use super::*;
use crate::commands::Command;
use crate::plangpu::{self, Seen};

/// What a frame painted, in order: the card's triangles (each corner as
/// sent, with the view they were placed by) and every other shape.
#[derive(PartialEq)]
pub(super) enum Token {
    Card { view: Vec<u8>, corners: Vec<u8> },
    Shape(egui::epaint::ClippedShape),
}

pub(super) struct Painted {
    pub(super) tokens: Vec<Token>,
    seen: Vec<Seen>,
}

impl Painted {
    /// The kept batches the card drew from.
    fn batches(&self) -> Vec<u64> {
        let mut v: Vec<u64> = self.seen.iter().map(|s| s.batch.id).collect();
        v.dedup();
        v
    }
    fn dynamic(&self) -> usize {
        self.seen
            .iter()
            .filter_map(|s| s.dynamic.as_ref())
            .map(|d| d.vertices.len())
            .max()
            .unwrap_or(0)
    }
    fn triangles(&self) -> usize {
        self.tokens
            .iter()
            .map(|t| match t {
                Token::Card { corners, .. } => {
                    corners.len() / std::mem::size_of::<plangpu::Vertex>() / 3
                }
                _ => 0,
            })
            .sum()
    }
    /// What was painted, the shapes clipped to `panel` left out.
    fn without(self, panel: egui::Rect) -> Painted {
        let tokens = self
            .tokens
            .into_iter()
            .filter(|t| !matches!(t, Token::Shape(s) if panel.contains_rect(s.clip_rect)))
            .collect();
        Painted {
            tokens,
            seen: self.seen,
        }
    }
    fn first_difference(&self, other: &Painted) -> String {
        if self.tokens.len() != other.tokens.len() {
            return format!(
                "{} pieces against {}",
                self.tokens.len(),
                other.tokens.len()
            );
        }
        for (i, (a, b)) in self.tokens.iter().zip(&other.tokens).enumerate() {
            if a != b {
                return match (a, b) {
                    (
                        Token::Card {
                            view: va,
                            corners: ca,
                        },
                        Token::Card {
                            view: vb,
                            corners: cb,
                        },
                    ) => format!(
                        "piece {i}: the card's, views same {}, {} bytes against {}",
                        va == vb,
                        ca.len(),
                        cb.len()
                    ),
                    (Token::Shape(a), Token::Shape(b)) => {
                        format!("piece {i}: {:?}\nagainst {:?}", a.shape, b.shape)
                    }
                    _ => format!("piece {i}: the card's against egui's"),
                };
            }
        }
        "none".into()
    }
}

/// A frame with `events`, and what it painted.
/// Where the bench's properties column (the right panel) was laid out.
fn properties_rect(b: &Bench) -> egui::Rect {
    let r = egui::containers::panel::PanelState::load(&b.ctx, egui::Id::new("properties"))
        .expect("the properties column laid out")
        .outer_rect;
    // a column beside the plan, not over it
    assert!(
        r.width() < b.rect.width() / 3.0,
        "the properties column: {r:?}"
    );
    r
}

pub(super) fn painted(b: &mut Bench, events: Vec<egui::Event>) -> Painted {
    plangpu::SEEN.with(|s| s.borrow_mut().clear());
    KEPT.with(|k| *k.borrow_mut() = Some(vec![]));
    b.frame(events);
    let shapes = KEPT.with(|k| k.borrow_mut().take()).unwrap_or_default();
    let seen = plangpu::SEEN.with(|s| std::mem::take(&mut *s.borrow_mut()));
    let mut next = seen.iter();
    let mut tokens = vec![];
    for s in shapes {
        if let egui::Shape::Callback(_) = &s.shape {
            let p = next.next().expect("a card's draw for each callback");
            let mut corners = vec![];
            for d in &p.draws {
                let g = if d.dynamic {
                    p.dynamic.as_deref().expect("the frame's own geometry")
                } else {
                    &p.batch.geometry
                };
                for i in d.indices.clone() {
                    let v = &g.vertices[g.indices[i as usize] as usize];
                    corners.extend_from_slice(bytemuck::bytes_of(v));
                }
            }
            tokens.push(Token::Card {
                view: bytemuck::bytes_of(&p.view).to_vec(),
                corners,
            });
        } else {
            tokens.push(Token::Shape(s));
        }
    }
    assert!(
        next.next().is_none(),
        "every draw of the card in a callback"
    );
    Painted { tokens, seen }
}

/// B-5 on for this thread's frames until dropped.
pub(super) struct On;
impl On {
    pub(super) fn new(on: bool) -> Self {
        plangpu::TEST_ON.with(|t| t.set(Some(on)));
        On
    }
}
impl Drop for On {
    fn drop(&mut self) {
        plangpu::TEST_ON.with(|t| t.set(None));
    }
}

/// The projects tried: drafted lines, a house with its hatches, texts,
/// dimensions and tags, and one with walls of many layers.
fn projects() -> Vec<(&'static str, Bench)> {
    let mut lines = Bench::new(creabim_core::starter::starter_house());
    add_lines(&mut lines.app, 1000);
    vec![
        ("CAD 1000 lines", lines),
        (
            "BIM house",
            Bench::new(creabim_core::starter::starter_house()),
        ),
        (
            "BIM layered walls",
            Bench::new(creabim_core::sample::layered_house()),
        ),
    ]
}

/// The motions tried, frame by frame (each: the events of a frame).
fn motions(p0: egui::Pos2) -> Vec<(&'static str, Vec<Vec<egui::Event>>)> {
    let wheel = |n: f32| {
        vec![
            egui::Event::PointerMoved(p0),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Line,
                delta: egui::vec2(0.0, n),
                modifiers: Default::default(),
                phase: egui::TouchPhase::Move,
            },
        ]
    };
    let middle = |pressed: bool, at: egui::Pos2| {
        vec![egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Middle,
            pressed,
            modifiers: Default::default(),
        }]
    };
    let pan = |step: f32| {
        let mut f = vec![middle(true, p0)];
        let mut at = p0;
        for k in 0..8 {
            at += egui::vec2(step, step * 0.4 * if k % 2 == 0 { 1.0 } else { -0.5 });
            f.push(vec![egui::Event::PointerMoved(at)]);
        }
        f
    };
    vec![
        (
            "slow zoom in",
            (0..4).flat_map(|_| [wheel(1.0), vec![], vec![]]).collect(),
        ),
        ("fast zoom out", (0..4).map(|_| wheel(-3.0)).collect()),
        ("fast zoom in", (0..4).map(|_| wheel(3.0)).collect()),
        ("slow pan", pan(3.0)),
        ("fast pan", pan(37.0)),
    ]
}

/// DF-5: zoomed and panned, slowly and fast, every frame the plan paints
/// what it paints at rest at that view: the same triangles on the card
/// (hatches, fills, soft edges, line weights, dashes) and the same texts,
/// dimensions and symbols; and the drawing kept on the card is not made
/// again while the view moves.
#[test]
fn in_motion_the_plan_is_drawn_as_at_rest() {
    checking();
    let _on = On::new(true);
    let p0 = egui::Pos2::new(700.0, 450.0);
    for (name, mut b) in projects() {
        let view = b.app.active_view.unwrap();
        b.hover(p0);
        let rest = painted(&mut b, vec![]);
        assert!(rest.triangles() > 1000, "{name}: the card draws the plan");
        let kept = rest.batches();
        assert_eq!(kept.len(), 1, "{name}: one drawing kept on the card");
        for (what, frames) in motions(p0) {
            let cam = b.app.plan.cameras[&view];
            let n = frames.len();
            let mut last = None;
            for (k, events) in frames.into_iter().enumerate() {
                let p = painted(&mut b, events);
                assert_eq!(
                    p.batches(),
                    kept,
                    "{name}, {what}, frame {k}: the kept drawing drawn, not made again"
                );
                assert_eq!(
                    p.dynamic(),
                    0,
                    "{name}, {what}, frame {k}: nothing sent but the view"
                );
                if k + 1 == n {
                    last = Some(p);
                }
            }
            let moving = last.unwrap();
            assert_ne!(
                b.app.plan.cameras[&view], cam,
                "{name}, {what}: the view moved"
            );
            // the motion over (a moment later, the pointer still)
            let was = b.app.plan.cameras[&view];
            if what.contains("pan") {
                let at = b.ctx.input(|i| i.pointer.latest_pos()).unwrap();
                b.frame(vec![egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Middle,
                    pressed: false,
                    modifiers: Default::default(),
                }]);
                assert_eq!(
                    b.app.plan.cameras[&view], was,
                    "{name}, {what}: released where it was"
                );
                // that frame was still a motion's: the same again, at rest
                b.t += 0.5;
                let released = painted(&mut b, vec![]);
                b.t += 0.5;
                let still = painted(&mut b, vec![]);
                assert!(
                    released.tokens == still.tokens,
                    "{name}, {what}: the last moving frame is not as at rest: {}",
                    released.first_difference(&still)
                );
                continue;
            }
            b.t += 0.5;
            let still = painted(&mut b, vec![]);
            assert_eq!(
                b.app.plan.cameras[&view], was,
                "{name}, {what}: at rest where it stopped"
            );
            assert!(
                moving.tokens == still.tokens,
                "{name}, {what}: the last moving frame is not as at rest: {}",
                moving.first_difference(&still)
            );
            assert_eq!(
                still.batches(),
                kept,
                "{name}, {what}: at rest, the same drawing kept"
            );
        }
    }
}

/// The card puts the point under the cursor back under it after a zoom,
/// to a hundredth of a pixel (the camera's own anchoring is tested in
/// `gesture_tests`; this is the card's placing of the drawing).
#[test]
fn the_card_zooms_about_the_cursor() {
    checking();
    let _on = On::new(true);
    let mut b = Bench::new(creabim_core::starter::starter_house());
    let p0 = egui::Pos2::new(713.3, 431.7);
    b.hover(p0);
    for notches in [1.0, 3.0, -2.0, -3.0, 1.0] {
        let w = b.in_model(p0);
        let p = painted(
            &mut b,
            vec![
                egui::Event::PointerMoved(p0),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Line,
                    delta: egui::vec2(0.0, notches),
                    modifiers: Default::default(),
                    phase: egui::TouchPhase::Move,
                },
            ],
        );
        let view = p.seen[0].view;
        let at = plangpu::screen_of(w, &view);
        assert!(
            (at - p0).length() < 1e-2,
            "{notches} notches: the point under the cursor drawn at {at:?}, the cursor at {p0:?}"
        );
    }
}

/// What a command shows while it runs (the moved elements' preview) is
/// drawn as a drawing made afresh would be: only what changed sent to the
/// card when little changed, the kept drawing for the rest; and once
/// confirmed, the same again.
#[test]
fn what_a_command_moves_is_drawn_as_made_afresh() {
    for p6 in [true, false] {
        crate::planview::TEST_SAME_FRAME.with(|t| t.set(Some(p6)));
        what_a_command_moves_is_drawn_as_made_afresh_with(p6);
    }
    crate::planview::TEST_SAME_FRAME.with(|t| t.set(None));
}

fn what_a_command_moves_is_drawn_as_made_afresh_with(p6: bool) {
    checking();
    let _on = On::new(true);
    let c = Command::Move;
    let stages = clicks_to_finish(c);
    let at = POINTS[stages - 1];
    let few = |b: &Bench| -> Vec<ElementId> {
        b.app
            .doc
            .model()
            .iter()
            .filter(|e| e.name == "Bench line")
            .map(|e| e.id)
            .collect()
    };
    for (name, lines, moved) in [
        ("1 line of 3", 3usize, 1..2),
        ("160 lines of 200", 200, 20..180),
        ("1000 lines of 1000", 1000, 0..1000),
        ("a wall of the house", 0, 0..1),
    ] {
        let mut b = Bench::new(creabim_core::starter::starter_house());
        if lines > 0 {
            add_lines(&mut b.app, lines);
        }
        let ids: Vec<ElementId> = if lines > 0 {
            few(&b)[moved.clone()].to_vec()
        } else {
            vec![
                b.app
                    .doc
                    .model()
                    .iter()
                    .find(|e| matches!(e.kind, creabim_core::ElementKind::Wall(_)))
                    .unwrap()
                    .id,
            ]
        };
        up_to_last(&mut b, &ids, c, stages, at);
        for (k, d) in [(23.0, -17.0), (-41.0, 35.0), (66.0, 12.0)]
            .iter()
            .enumerate()
        {
            let p = at + egui::vec2(d.0, d.1);
            // what fades in and out on screen (the command's prompt) settled
            b.t += 2.0;
            let before = painted(&mut b, vec![]);
            let moving = painted(&mut b, vec![egui::Event::PointerMoved(p)]);
            // with P-6 the frame the pointer moved in shows the preview at
            // p, drawn from the kept drawing of the frame before; without,
            // the plan follows a frame late: the next one shows it, drawn
            // from the drawing kept in the frame the pointer moved in
            let (kept, shown) = if p6 {
                (before, moving)
            } else {
                (moving, painted(&mut b, vec![]))
            };
            if ids.len() < 100 {
                assert_eq!(
                    shown.batches(),
                    kept.batches(),
                    "{name}, frame {k}, P-6 {p6}: the kept drawing, not made again"
                );
                assert!(shown.dynamic() > 0, "{name}, frame {k}: what moved sent");
                // (a wall moved takes the walls it joins, its openings and
                // dimensions with it: in the small house a quarter of it)
                let whole = shown.seen[0].batch.geometry.vertices.len();
                assert!(
                    shown.dynamic() * 2 < whole,
                    "{name}, frame {k}: only what moved sent ({} corners of {whole})",
                    shown.dynamic(),
                );
            }
            // with P-6, the frame after too (the whole window: the
            // properties beside the plan, laid out before it, show the
            // preview of a frame before, P-6 or not)
            let next = p6.then(|| painted(&mut b, vec![]));
            b.app.plan.card.clear();
            let afresh = painted(&mut b, vec![]);
            if let Some(next) = &next {
                assert!(
                    next.tokens == afresh.tokens,
                    "{name}, frame {k}, the frame after: not as made afresh: {}",
                    next.first_difference(&afresh)
                );
            }
            let (shown, afresh) = if p6 {
                let panel = properties_rect(&b);
                (shown.without(panel), afresh.without(panel))
            } else {
                (shown, afresh)
            };
            assert!(
                shown.tokens == afresh.tokens,
                "{name}, frame {k}, P-6 {p6}: not as made afresh: {}",
                shown.first_difference(&afresh)
            );
        }
        b.click(at + egui::vec2(66.0, 12.0));
        assert!(b.app.plan.modal.is_none(), "{name}: confirmed");
        b.frame(vec![]);
        b.t += 2.0;
        b.frame(vec![]);
        let shown = painted(&mut b, vec![]);
        assert_eq!(
            shown.dynamic(),
            0,
            "{name}: confirmed, the drawing kept again whole"
        );
        b.app.plan.card.clear();
        let afresh = painted(&mut b, vec![]);
        assert!(
            shown.tokens == afresh.tokens,
            "{name}, confirmed: not as made afresh: {}",
            shown.first_difference(&afresh)
        );
    }
}

/// A selection, large or small: the plan drawn as made afresh.
#[test]
fn selections_are_drawn_as_made_afresh() {
    checking();
    let _on = On::new(true);
    let mut b = Bench::new(creabim_core::starter::starter_house());
    let ids = add_lines(&mut b.app, 1000);
    b.hover(egui::Pos2::new(540.0, 450.0));
    let all: Vec<ElementId> = b.app.doc.model().iter().map(|e| e.id).collect();
    for (what, sel) in [
        ("one line", ids[..1].to_vec()),
        ("every element", all),
        ("none", vec![]),
    ] {
        b.select(&sel);
        b.frame(vec![]);
        // what fades in and out on screen (tooltips) settled
        b.t += 2.0;
        b.frame(vec![]);
        let shown = painted(&mut b, vec![]);
        b.app.plan.card.clear();
        let afresh = painted(&mut b, vec![]);
        assert!(
            shown.tokens == afresh.tokens,
            "{what} selected: not as made afresh: {}",
            shown.first_difference(&afresh)
        );
    }
}
