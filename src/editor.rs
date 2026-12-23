//! Interface: the scope (the wave that goes in, the one that comes out, the gain) with the curve and
//! the figures beside it, then the goals and the controls.

use crate::compress::{self, Settings};
use crate::goals::{self, Goal, GOALS};
use crate::i18n::{Lang, Strings};
use crate::scope::{Advice, Picture, Scope, Slice, Stats, Step, PER_SECOND, WHOLE};
use crate::{Meters, ReliefParams, StyleParam, SyncParam};
use nih_plug::prelude::{Editor, Enum, EnumParam, Param, ParamSetter};
use nih_plug_egui::create_egui_editor;
use nih_plug_egui::egui::{
    self, pos2, vec2, Align2, Color32, FontId, Mesh, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Vec2,
};
use std::f32::consts::PI;
use std::sync::atomic::Ordering;
use std::sync::Arc;

pub const WIDTH: u32 = 1000;
pub const HEIGHT: u32 = 664;

const HEADER: f32 = 46.0;
const MARGIN: f32 = 16.0;
const SCOPE_BOTTOM: f32 = 346.0;
const SIDE: f32 = 198.0;
const GOALS_TOP: f32 = 351.0;
const GOAL_HEIGHT: f32 = 24.0;
const KNOBS: f32 = 470.0;
const ROW: f32 = 558.0;
const HINTS: f32 = 26.0;

const FACE: Color32 = Color32::from_rgb(23, 25, 31);
const WELL: Color32 = Color32::from_rgb(14, 16, 21);
const CARD: Color32 = Color32::from_rgb(31, 34, 42);
const LINE: Color32 = Color32::from_rgb(44, 48, 58);
const TEXT: Color32 = Color32::from_rgb(226, 230, 238);
const TEXT_DIM: Color32 = Color32::from_rgb(134, 143, 158);
const BUTTON: Color32 = Color32::from_rgb(48, 53, 64);
const BUTTON_HOVER: Color32 = Color32::from_rgb(63, 69, 83);
/// The wave that goes in, the one that comes out, the gain taken off, the gain given, the threshold.
const INPUT: Color32 = Color32::from_rgb(92, 100, 120);
const OUTPUT: Color32 = Color32::from_rgb(84, 198, 226);
const REDUCTION: Color32 = Color32::from_rgb(255, 138, 92);
const LIFT: Color32 = Color32::from_rgb(126, 214, 140);
const THRESHOLD: Color32 = Color32::from_rgb(244, 208, 104);
const CLIP: Color32 = Color32::from_rgb(240, 84, 72);
const ACCENT_INK: Color32 = Color32::from_rgb(8, 30, 38);

/// Bottom of the scope and of the curve, in decibels, and what the gain strips span.
const SCOPE_FLOOR_DB: f32 = 60.0;
const REDUCTION_SPAN_DB: f32 = 24.0;
const LIFT_SPAN_DB: f32 = 12.0;
/// Seconds a meter holds its extreme, and between two measures of the figures.
const HOLD_SECONDS: f64 = 1.5;
const STATS_EVERY: f64 = 0.25;

struct State {
    params: Arc<ReliefParams>,
    meters: Arc<Meters>,
    scope: Arc<Scope>,
    text: &'static Strings,
    /// The input the scope works from, oldest first, with its run-up; kept as it is while frozen.
    trace: Vec<Step>,
    /// How many steps had been written when it was read.
    written: u64,
    /// What the compressor makes of it with the controls as they are now: what the scope shows.
    picture: Picture,
    frozen: bool,
    stats: Option<Stats>,
    measured: f64,
    measured_for: Option<Settings>,
    /// Deepest reduction lately and when, then the same for the peaks in and out (in decibels).
    reduction_hold: (f32, f64),
    peak_holds: [(f32, f64); 2],
    /// The reduction the bar shows, falling back steadily.
    reduction_bar: f32,
}

fn stroke(width: f32, color: Color32) -> Stroke {
    Stroke::new(width, color)
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let channel = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t.clamp(0.0, 1.0)).round() as u8;
    Color32::from_rgb(channel(a.r(), b.r()), channel(a.g(), b.g()), channel(a.b(), b.b()))
}

fn faded(color: Color32, alpha: f32) -> Color32 {
    color.gamma_multiply(alpha)
}

fn polar(center: Pos2, radius: f32, angle: f32) -> Pos2 {
    center + radius * vec2(angle.cos(), angle.sin())
}

fn arc(center: Pos2, radius: f32, from: f32, to: f32) -> Vec<Pos2> {
    let steps = (((to - from).abs() * radius / 3.0).ceil() as usize).max(2);
    (0..=steps)
        .map(|step| polar(center, radius, from + (to - from) * step as f32 / steps as f32))
        .collect()
}

fn set<P: Param>(setter: &ParamSetter, param: &P, value: P::Plain) {
    setter.begin_set_parameter(param);
    setter.set_parameter(param, value);
    setter.end_set_parameter(param);
}

/// A figure to the half decibel, without a sign of its own.
fn halves(db: f32) -> String {
    format!("{:.1}", (db * 2.0).round() / 2.0 + 0.0)
}

fn decibels(amplitude: f32) -> f32 {
    20.0 * amplitude.max(1e-6).log10()
}

/// A level as it is written: half a decibel is as fine as a reading needs to be.
/// What is said in the scope when the valleys are pulled down.
fn advice_text(text: &Strings, advice: Advice) -> String {
    match advice {
        Advice::ThresholdTooLow { reduction, suggested } => text
            .threshold_too_low
            .replace("{reduction}", &signed(reduction))
            .replace("{suggested}", &signed(suggested)),
        Advice::GainStaysDown { reduction } => text.gain_stays_down.replace("{reduction}", &signed(reduction)),
        Advice::NeverUnder { suggested } => text.never_under.replace("{suggested}", &signed(suggested)),
    }
}

fn signed(db: f32) -> String {
    let rounded = (db * 2.0).round() / 2.0;
    if rounded > 0.0 {
        format!("+{rounded:.1}")
    } else {
        format!("{:.1}", rounded + 0.0)
    }
}

pub fn create(params: Arc<ReliefParams>, meters: Arc<Meters>, scope: Arc<Scope>) -> Option<Box<dyn Editor>> {
    create_egui_editor(
        params.editor_state.clone(),
        State {
            params,
            meters,
            scope,
            text: Lang::system().strings(),
            trace: Vec::new(),
            written: 0,
            picture: Picture::default(),
            frozen: false,
            stats: None,
            measured: f64::MIN,
            measured_for: None,
            reduction_hold: (0.0, 0.0),
            peak_holds: [(-120.0, 0.0); 2],
            reduction_bar: 0.0,
        },
        |ctx, _| {
            let mut visuals = egui::Visuals::dark();
            visuals.panel_fill = FACE;
            visuals.window_fill = CARD;
            visuals.window_stroke = stroke(1.0, LINE);
            visuals.override_text_color = Some(TEXT);
            ctx.set_visuals(visuals);
        },
        move |ctx, setter, state| {
            let now = ctx.input(|input| input.time);
            state.text = Lang::from_setting(&state.params.language.read()).strings();
            // Everything there is is read, whatever the zoom: what is not shown settles the gain
            // before the left edge, however long the release, and the zoom still has it to show
            // while frozen.
            if !state.frozen || state.trace.is_empty() {
                state.written = state.scope.read(WHOLE, &mut state.trace);
            }
            let shown = (state.params.zoom.value().seconds() * PER_SECOND) as usize;
            let run_up = state.trace.len().saturating_sub(shown);
            let trace = &state.trace[..];
            // The picture is worked out from the input and the controls as they are: turning one
            // redraws the whole wave at once, frozen or not.
            let settings = state.params.settings(state.meters.bpm.load(Ordering::Relaxed));
            state.picture.update(&settings, trace, state.written, run_up);
            // Measured again at once when a control moves, a few times per second otherwise.
            if now - state.measured >= STATS_EVERY || state.measured_for != Some(settings) {
                state.measured = now;
                state.measured_for = Some(settings);
                state.stats = Stats::of(&state.picture.slices);
            }
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(FACE))
                .show(ctx, |ui| {
                    let full = ui.max_rect();
                    let (left, top) = (full.left(), full.top());
                    let header_rect = Rect::from_min_max(full.min, pos2(full.right(), top + HEADER));
                    let scope_rect = Rect::from_min_max(
                        pos2(left + MARGIN, top + HEADER + 10.0),
                        pos2(full.right() - MARGIN - SIDE - 16.0, top + SCOPE_BOTTOM),
                    );
                    let curve_rect =
                        Rect::from_min_size(pos2(scope_rect.right() + 16.0, scope_rect.top()), Vec2::splat(SIDE));
                    let stats_rect = Rect::from_min_max(
                        pos2(curve_rect.left(), curve_rect.bottom() + 10.0),
                        pos2(curve_rect.right(), scope_rect.bottom()),
                    );
                    header(ui, setter, state, header_rect);
                    draw_scope(ui, setter, state, scope_rect);
                    draw_curve(ui, state, curve_rect);
                    draw_stats(ui, state, stats_rect);
                    goals(ui, setter, state, pos2(left + MARGIN, top + GOALS_TOP));
                    controls(ui, setter, state, full, now, ctx.input(|input| input.stable_dt));
                    ui.painter().text(
                        pos2(full.center().x, full.bottom() - HINTS / 2.0 - 3.0),
                        Align2::CENTER_CENTER,
                        state.text.hints,
                        FontId::proportional(11.0),
                        mix(TEXT_DIM, FACE, 0.25),
                    );
                });
            // The scope scrolls: there is always something new to draw.
            ctx.request_repaint();
        },
    )
}

/// Two peaks with the threshold drawn across, as in `docs/logo.svg`.
fn draw_logo(painter: &egui::Painter, center: Pos2, size: f32) {
    let at = |x: f32, y: f32| center + vec2(x, y) * size;
    for points in [
        [at(-1.1, 0.9), at(-0.35, -0.9), at(0.4, 0.9)],
        [at(-0.1, 0.9), at(0.55, -0.35), at(1.2, 0.9)],
    ] {
        painter.add(Shape::convex_polygon(points.to_vec(), OUTPUT, Stroke::NONE));
    }
    painter.line_segment([at(-1.3, -0.1), at(1.4, -0.1)], stroke(size * 0.2, THRESHOLD));
}

/// A button; lit while `on` is true.
fn button(ui: &mut egui::Ui, rect: Rect, id: &str, label: &str, on: bool) -> egui::Response {
    let response = ui.interact(rect, ui.id().with(id), Sense::click());
    let fill = match (on, response.hovered()) {
        (true, false) => OUTPUT,
        (true, true) => mix(OUTPUT, Color32::WHITE, 0.15),
        (false, true) => BUTTON_HOVER,
        (false, false) => BUTTON,
    };
    ui.painter().rect_filled(rect, 6.0, fill);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(12.5),
        if on { ACCENT_INK } else { TEXT },
    );
    response
}

/// A row of buttons for a parameter with a few choices.
fn selector<E: Enum + PartialEq + 'static>(
    ui: &mut egui::Ui,
    setter: &ParamSetter,
    param: &EnumParam<E>,
    rect: Rect,
    labels: &[&str],
    tips: &[&str],
) {
    ui.painter().rect_filled(rect, 7.0, WELL);
    let current = param.value().to_index();
    let width = rect.width() / labels.len() as f32;
    for (index, label) in labels.iter().enumerate() {
        let cell =
            Rect::from_min_size(rect.min + vec2(index as f32 * width, 0.0), vec2(width, rect.height())).shrink(2.5);
        let response = ui
            .interact(
                cell,
                ui.id().with((labels[0], rect.left() as i32, index)),
                Sense::click(),
            )
            .on_hover_text(tips[index.min(tips.len() - 1)]);
        let on = index == current;
        if on {
            ui.painter().rect_filled(cell, 5.0, OUTPUT);
        } else if response.hovered() {
            ui.painter().rect_filled(cell, 5.0, BUTTON);
        }
        ui.painter().text(
            cell.center(),
            Align2::CENTER_CENTER,
            *label,
            FontId::proportional(12.5),
            if on { ACCENT_INK } else { TEXT },
        );
        if response.clicked() && !on {
            set(setter, param, E::from_index(index));
        }
    }
}

fn header(ui: &mut egui::Ui, setter: &ParamSetter, state: &mut State, rect: Rect) {
    let text = state.text;
    let painter = ui.painter().clone();
    let middle = rect.center().y + 2.0;
    draw_logo(&painter, pos2(rect.left() + 31.0, middle), 9.0);
    let name = painter.text(
        pos2(rect.left() + 52.0, middle),
        Align2::LEFT_CENTER,
        "Relief",
        FontId::proportional(19.0),
        TEXT,
    );
    painter.text(
        pos2(name.right() + 10.0, middle + 2.0),
        Align2::LEFT_CENTER,
        text.subtitle,
        FontId::proportional(12.0),
        TEXT_DIM,
    );

    let top = middle - 13.0;
    let style_rect = Rect::from_min_size(pos2(rect.left() + 300.0, top), vec2(264.0, 26.0));
    selector(
        ui,
        setter,
        &state.params.style,
        style_rect,
        &text.styles,
        &text.style_tips,
    );

    let language_rect = Rect::from_min_size(pos2(rect.right() - MARGIN - 40.0, top), vec2(40.0, 26.0));
    let language = Lang::from_setting(&state.params.language.read());
    if button(ui, language_rect, "language", &language.code().to_uppercase(), false)
        .on_hover_text(text.language_tip)
        .clicked()
    {
        *state.params.language.write() = language.next().code().to_owned();
    }
    let freeze_rect = Rect::from_min_size(pos2(language_rect.left() - 80.0, top), vec2(70.0, 26.0));
    if button(ui, freeze_rect, "freeze", text.freeze, state.frozen)
        .on_hover_text(text.freeze_tip)
        .clicked()
    {
        state.frozen = !state.frozen;
    }
    let linear = &state.params.linear;
    let scale_rect = Rect::from_min_size(pos2(freeze_rect.left() - 56.0, top), vec2(46.0, 26.0));
    if button(
        ui,
        scale_rect,
        "scale",
        if linear.value() { "Lin" } else { "dB" },
        false,
    )
    .on_hover_text(text.scale_tip)
    .clicked()
    {
        set(setter, linear, !linear.value());
    }
    let zoom_rect = Rect::from_min_size(pos2(scale_rect.left() - 146.0, top), vec2(136.0, 26.0));
    selector(
        ui,
        setter,
        &state.params.zoom,
        zoom_rect,
        &["3 s", "6 s", "12 s"],
        &[text.zoom_tip],
    );
}

/// Height of a level on the scope, 0 at the middle to 1 at the edge.
fn level_height(db: f32, linear: bool) -> f32 {
    if linear {
        10f32.powf(db / 20.0).min(1.0)
    } else {
        ((db + SCOPE_FLOOR_DB) / SCOPE_FLOOR_DB).clamp(0.0, 1.0)
    }
}

fn sample_height(amplitude: f32, linear: bool) -> f32 {
    if linear {
        amplitude.clamp(0.0, 1.0)
    } else {
        level_height(decibels(amplitude), false)
    }
}

/// The level, in decibels, that a height on the scope stands for.
fn height_level(height: f32, linear: bool) -> f32 {
    if linear {
        decibels(height.clamp(0.001, 1.0))
    } else {
        height.clamp(0.0, 1.0) * SCOPE_FLOOR_DB - SCOPE_FLOOR_DB
    }
}

fn draw_scope(ui: &mut egui::Ui, setter: &ParamSetter, state: &mut State, rect: Rect) {
    let text = state.text;
    let params = state.params.clone();
    let linear = params.linear.value();
    let painter = ui.painter().with_clip_rect(rect);
    painter.rect_filled(rect, 8.0, WELL);
    let inner = rect.shrink2(vec2(1.0, 8.0));
    let middle = inner.center().y;
    let half = inner.height() / 2.0;

    // Dragging in the wave puts the threshold where the pointer is; the wheel nudges it, and the
    // ratio with Ctrl.
    let response = ui.interact(rect, ui.id().with("scope"), Sense::click_and_drag());
    if response.hovered() || response.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
    }
    if response.drag_started() {
        setter.begin_set_parameter(&params.threshold);
    }
    if response.dragged() {
        if let Some(pointer) = response.interact_pointer_pos() {
            let height = (pointer.y - middle).abs() / half;
            setter.set_parameter(&params.threshold, height_level(height, linear).clamp(-60.0, 0.0));
        }
    }
    if response.drag_stopped() {
        setter.end_set_parameter(&params.threshold);
    }
    if response.hovered() && !response.dragged() {
        let notches = wheel_notches(ui);
        if notches != 0.0 {
            if ui.input(|input| input.modifiers.command) {
                let ratio = &params.ratio;
                let value = (ratio.unmodulated_normalized_value() + notches * 0.01).clamp(0.0, 1.0);
                setter.begin_set_parameter(ratio);
                setter.set_parameter_normalized(ratio, value);
                setter.end_set_parameter(ratio);
            } else {
                set(
                    setter,
                    &params.threshold,
                    (params.threshold.value() + notches * 0.5).clamp(-60.0, 0.0),
                );
            }
        }
    }

    // Level lines.
    let marks: &[f32] = if linear {
        &[0.0, -6.0, -12.0, -24.0]
    } else {
        &[0.0, -12.0, -24.0, -36.0, -48.0]
    };
    for &mark in marks {
        let offset = level_height(mark, linear) * half;
        for y in [middle - offset, middle + offset] {
            painter.line_segment(
                [pos2(inner.left(), y), pos2(inner.right(), y)],
                stroke(1.0, faded(LINE, 0.55)),
            );
        }
        painter.text(
            pos2(inner.left() + 6.0, middle - offset + 7.0),
            Align2::LEFT_CENTER,
            format!("{mark:.0}"),
            FontId::proportional(9.5),
            faded(TEXT_DIM, 0.7),
        );
    }
    painter.line_segment(
        [pos2(inner.left(), middle), pos2(inner.right(), middle)],
        stroke(1.0, LINE),
    );

    // The knee: the band around the threshold where compression sets in.
    let threshold = params.threshold.value();
    let knee = params.knee.value();
    let threshold_offset = level_height(threshold, linear) * half;
    if knee > 0.0 {
        let low = level_height(threshold - knee / 2.0, linear) * half;
        let high = level_height(threshold + knee / 2.0, linear) * half;
        for side in [-1.0, 1.0] {
            let band = Rect::from_x_y_ranges(
                inner.left()..=inner.right(),
                (middle + side * low).min(middle + side * high)..=(middle + side * low).max(middle + side * high),
            );
            painter.rect_filled(band, 0.0, faded(THRESHOLD, 0.07));
        }
    }

    // The waves, a column of pixels at a time: what goes in behind, what comes out in front. Where
    // the grey shows above the blue, the compressor has taken it off.
    let columns = inner.width().floor().max(1.0) as usize;
    let count = state.picture.slices.len();
    let strip = inner.height() * 0.34;
    let mut waves = Mesh::default();
    let mut gains = Mesh::default();
    let mut reduction_line = Vec::with_capacity(columns);
    let mut lift_line = Vec::with_capacity(columns);
    if count > 0 {
        for column in 0..columns {
            let from = column * count / columns;
            let to = ((column + 1) * count / columns).max(from + 1).min(count);
            let mut all = Slice {
                input: [f32::MAX, f32::MIN],
                output: [f32::MAX, f32::MIN],
                ..Slice::default()
            };
            for slice in &state.picture.slices[from..to] {
                all.input = [all.input[0].min(slice.input[0]), all.input[1].max(slice.input[1])];
                all.output = [all.output[0].min(slice.output[0]), all.output[1].max(slice.output[1])];
                all.reduction_db = all.reduction_db.min(slice.reduction_db);
                all.lift_db = all.lift_db.max(slice.lift_db);
            }
            let x = inner.left() + column as f32;
            for (range, color) in [(all.input, INPUT), (all.output, OUTPUT)] {
                let up = sample_height(range[1], linear) * half;
                let down = sample_height(-range[0], linear) * half;
                if up + down >= 0.5 {
                    waves.add_colored_rect(
                        Rect::from_min_max(pos2(x, middle - up), pos2(x + 1.0, middle + down.max(0.5 - up))),
                        color,
                    );
                }
            }
            let reduction = (-all.reduction_db / REDUCTION_SPAN_DB).clamp(0.0, 1.0) * strip;
            if reduction > 0.2 {
                gains.add_colored_rect(
                    Rect::from_min_max(pos2(x, inner.top()), pos2(x + 1.0, inner.top() + reduction)),
                    faded(REDUCTION, 0.28),
                );
            }
            reduction_line.push(pos2(x + 0.5, inner.top() + reduction));
            let lift = (all.lift_db / LIFT_SPAN_DB).clamp(0.0, 1.0) * strip * 0.5;
            if lift > 0.2 {
                gains.add_colored_rect(
                    Rect::from_min_max(pos2(x, inner.bottom() - lift), pos2(x + 1.0, inner.bottom())),
                    faded(LIFT, 0.28),
                );
            }
            lift_line.push(pos2(x + 0.5, inner.bottom() - lift));
        }
    }
    painter.add(Shape::mesh(waves));
    painter.add(Shape::mesh(gains));
    painter.add(Shape::line(reduction_line, stroke(1.5, REDUCTION)));
    if params.lift.value() > 0.0 {
        painter.add(Shape::line(lift_line, stroke(1.5, LIFT)));
    }

    // The threshold, over everything, with its level.
    let lit = response.hovered() || response.dragged();
    for side in [-1.0, 1.0] {
        let y = middle + side * threshold_offset;
        painter.line_segment(
            [pos2(inner.left(), y), pos2(inner.right(), y)],
            stroke(
                if lit { 1.8 } else { 1.2 },
                faded(THRESHOLD, if lit { 1.0 } else { 0.8 }),
            ),
        );
    }
    let label = format!("{}  {} dB", text.threshold, signed(threshold));
    let label_y = (middle - threshold_offset - 9.0).max(inner.top() + 8.0);
    let galley = painter.layout_no_wrap(label, FontId::proportional(10.5), THRESHOLD);
    let label_rect = Rect::from_min_size(
        pos2(inner.right() - galley.size().x - 12.0, label_y - galley.size().y / 2.0),
        galley.size(),
    );
    painter.rect_filled(label_rect.expand2(vec2(5.0, 2.0)), 4.0, faded(WELL, 0.85));
    painter.galley(label_rect.min, galley, THRESHOLD);

    // Scale of the reduction, and what each colour is.
    for mark in [6.0, 12.0, 18.0] {
        let y = inner.top() + mark / REDUCTION_SPAN_DB * strip;
        painter.line_segment(
            [pos2(inner.right() - 6.0, y), pos2(inner.right(), y)],
            stroke(1.0, faded(REDUCTION, 0.7)),
        );
        painter.text(
            pos2(inner.right() - 9.0, y),
            Align2::RIGHT_CENTER,
            format!("−{mark:.0}"),
            FontId::proportional(9.5),
            faded(REDUCTION, 0.8),
        );
    }
    let mut x = inner.left() + 34.0;
    for (name, color) in [(text.input, INPUT), (text.output, OUTPUT), (text.reduction, REDUCTION)] {
        let y = inner.bottom() - 6.0;
        painter.rect_filled(Rect::from_center_size(pos2(x, y), Vec2::splat(8.0)), 2.0, color);
        let drawn = painter.text(
            pos2(x + 9.0, y),
            Align2::LEFT_CENTER,
            name,
            FontId::proportional(10.5),
            TEXT_DIM,
        );
        x = drawn.right() + 18.0;
    }
    if state.frozen {
        painter.text(
            pos2(inner.center().x, inner.top() + 10.0),
            Align2::CENTER_CENTER,
            text.freeze.to_uppercase(),
            FontId::proportional(10.5),
            THRESHOLD,
        );
    }
    if state.params.bypass.value() {
        painter.text(
            pos2(inner.center().x, inner.top() + if state.frozen { 26.0 } else { 10.0 }),
            Align2::CENTER_CENTER,
            text.bypass.to_uppercase(),
            FontId::proportional(10.5),
            THRESHOLD,
        );
    }
    // A word when the valleys go down with the peaks: more threshold than the aim asks for.
    let settings = state.params.settings(state.meters.bpm.load(Ordering::Relaxed));
    if let Some(advice) = state.stats.and_then(|stats| stats.advice(&settings)) {
        let words = advice_text(text, advice);
        let font = FontId::proportional(11.5);
        let anchor = pos2(inner.right() - 10.0, inner.bottom() - 12.0);
        let galley = painter.layout_no_wrap(words, font, REDUCTION);
        let place = Align2::RIGHT_CENTER.anchor_size(anchor, galley.size());
        painter.rect_filled(place.expand2(vec2(8.0, 4.0)), 5.0, faded(WELL, 0.92));
        painter.galley(place.min, galley, REDUCTION);
    }
    ui.painter()
        .rect_stroke(rect, 8.0, stroke(1.0, LINE), StrokeKind::Inside);
}

fn card(painter: &egui::Painter, rect: Rect) {
    painter.rect_filled(rect, 8.0, CARD);
}

fn draw_curve(ui: &mut egui::Ui, state: &mut State, rect: Rect) {
    let text = state.text;
    let painter = ui.painter().with_clip_rect(rect);
    card(&painter, rect);
    ui.interact(rect, ui.id().with("curve"), Sense::hover())
        .on_hover_text(text.curve_tip);
    painter.text(
        rect.left_top() + vec2(12.0, 14.0),
        Align2::LEFT_CENTER,
        text.curve,
        FontId::proportional(10.5),
        TEXT_DIM,
    );
    let plot = Rect::from_min_max(rect.min + vec2(12.0, 26.0), rect.max - vec2(12.0, 12.0));
    painter.rect_filled(plot, 4.0, WELL);
    let at = |input: f32, output: f32| {
        pos2(
            plot.left() + (input + SCOPE_FLOOR_DB) / SCOPE_FLOOR_DB * plot.width(),
            plot.bottom() - ((output + SCOPE_FLOOR_DB) / SCOPE_FLOOR_DB).clamp(0.0, 1.0) * plot.height(),
        )
    };
    for mark in [-48.0, -36.0, -24.0, -12.0] {
        painter.line_segment([at(mark, -60.0), at(mark, 0.0)], stroke(1.0, faded(LINE, 0.5)));
        painter.line_segment([at(-60.0, mark), at(0.0, mark)], stroke(1.0, faded(LINE, 0.5)));
    }
    painter.line_segment([at(-60.0, -60.0), at(0.0, 0.0)], stroke(1.0, LINE));

    let settings: Settings = state.params.settings(state.meters.bpm.load(Ordering::Relaxed));
    let threshold = settings.threshold_db as f32;
    painter.line_segment(
        [at(threshold, -60.0), at(threshold, 0.0)],
        stroke(1.0, faded(THRESHOLD, 0.5)),
    );
    let points: Vec<Pos2> = (0..=240)
        .map(|step| {
            let input = -60.0 + step as f32 * 0.25;
            at(input, input + compress::static_gain_db(input as f64, &settings) as f32)
        })
        .collect();
    painter.add(Shape::line(points, stroke(2.0, OUTPUT)));

    // Where the sound is on the curve just now.
    let level = state.meters.level_db.load(Ordering::Relaxed);
    if level > -SCOPE_FLOOR_DB && !state.frozen {
        let gain = state.meters.gain_db.load(Ordering::Relaxed);
        let dot = at(level.min(0.0), level.min(0.0) + gain);
        painter.circle_filled(dot, 5.5, faded(if gain < -0.1 { REDUCTION } else { TEXT }, 0.3));
        painter.circle_filled(dot, 3.0, if gain < -0.1 { REDUCTION } else { TEXT });
    }
}

fn draw_stats(ui: &mut egui::Ui, state: &mut State, rect: Rect) {
    let text = state.text;
    let painter = ui.painter().clone();
    card(&painter, rect);
    let Some(stats) = state.stats else {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            text.no_sound,
            FontId::proportional(11.5),
            TEXT_DIM,
        );
        return;
    };
    // Before › after, then how far up or down: orange when it goes down, green when it goes up.
    let moved = |change: f32| {
        let rounded = (change * 2.0).round() / 2.0;
        let color = if rounded < 0.0 {
            REDUCTION
        } else if rounded > 0.0 {
            LIFT
        } else {
            TEXT_DIM
        };
        (format!("{} dB", signed(change)), color)
    };
    let peaks = moved(stats.output_peak - stats.input_peak);
    let valleys = stats.valleys.map(|valleys| {
        (
            format!("{} › {}", halves(valleys.level), halves(valleys.level + valleys.change)),
            moved(valleys.change),
        )
    });
    let lines = [
        (
            text.peaks,
            format!("{} › {}", halves(stats.input_peak), halves(stats.output_peak)),
            Some(peaks),
            text.peaks_tip,
            TEXT,
        ),
        match valleys {
            Some((levels, change)) => (text.valleys, levels, Some(change), text.valleys_tip, TEXT),
            None => (text.valleys, "—".to_owned(), None, text.valleys_tip, TEXT_DIM),
        },
        (
            text.reduction,
            format!(
                "{} {} · {} {} · {:.0} %",
                signed(stats.mean_reduction),
                text.mean,
                signed(stats.deepest_reduction),
                text.deepest,
                stats.working * 100.0
            ),
            None,
            text.reduction_tip,
            REDUCTION,
        ),
    ];
    let height = rect.height() / 3.0;
    for (index, (label, value, change, tip, color)) in lines.into_iter().enumerate() {
        let line = Rect::from_min_size(rect.min + vec2(0.0, index as f32 * height), vec2(rect.width(), height));
        ui.interact(line, ui.id().with(("stat", index)), Sense::hover())
            .on_hover_text(tip);
        painter.text(
            line.left_top() + vec2(12.0, 8.0),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(9.5),
            TEXT_DIM,
        );
        let drawn = painter.text(
            line.left_bottom() + vec2(12.0, -9.0),
            Align2::LEFT_CENTER,
            value,
            FontId::proportional(11.5),
            color,
        );
        if let Some((change, color)) = change {
            painter.text(
                pos2(drawn.right() + 10.0, drawn.center().y),
                Align2::LEFT_CENTER,
                change,
                FontId::proportional(12.5),
                color,
            );
        }
    }
}

fn style_of(style: compress::Style) -> StyleParam {
    match style {
        compress::Style::Clean => StyleParam::Clean,
        compress::Style::Velvet => StyleParam::Velvet,
        compress::Style::Vintage => StyleParam::Vintage,
    }
}

/// Whether the controls are where this goal puts them (the threshold and the gain are the user's).
fn on_goal(params: &ReliefParams, goal: &Goal) -> bool {
    let near = |value: f32, target: f32| (value - target).abs() <= 0.01 * target.abs().max(1.0);
    params.style.value() == style_of(goal.style)
        && near(params.ratio.value(), goal.ratio)
        && near(params.knee.value(), goal.knee_db)
        && near(params.attack.value(), goal.attack_ms)
        && near(params.release.value(), goal.release_ms)
        && near(params.lookahead.value(), goal.lookahead_ms)
        && near(params.sidechain.value(), goal.sidechain_hz)
        && near(params.mix.value(), 1.0)
}

fn apply_goal(setter: &ParamSetter, params: &ReliefParams, goal: &Goal, stats: Option<&Stats>) {
    set(setter, &params.style, style_of(goal.style));
    set(setter, &params.ratio, goal.ratio);
    set(setter, &params.knee, goal.knee_db);
    set(setter, &params.attack, goal.attack_ms);
    set(setter, &params.release, goal.release_ms);
    set(setter, &params.sync, SyncParam::Off);
    set(setter, &params.hold, 0.0);
    set(setter, &params.range, 60.0);
    set(setter, &params.lookahead, goal.lookahead_ms);
    set(setter, &params.sidechain, goal.sidechain_hz);
    set(setter, &params.lift, 0.0);
    set(setter, &params.mix, 1.0);
    set(setter, &params.delta, false);
    // The threshold goes where this goal wants it in the sound that was measured.
    if let Some(stats) = stats {
        set(setter, &params.threshold, goal.threshold_db(stats));
    }
}

fn goals(ui: &mut egui::Ui, setter: &ParamSetter, state: &mut State, origin: Pos2) {
    let text = state.text;
    let painter = ui.painter().clone();
    // Two rows: the goals aimed at the peaks, then those aimed at the valleys.
    for (row, group) in GOALS.chunks(goals::ROW).enumerate() {
        let top = origin.y + row as f32 * (GOAL_HEIGHT + 5.0);
        painter.text(
            pos2(origin.x + 8.0, top + GOAL_HEIGHT / 2.0),
            Align2::LEFT_CENTER,
            text.goal_rows[row],
            FontId::proportional(11.0),
            TEXT_DIM,
        );
        let mut x = origin.x + 62.0;
        for (place, goal) in group.iter().enumerate() {
            let index = row * goals::ROW + place;
            let width = painter
                .layout_no_wrap(text.goals[index].to_owned(), FontId::proportional(12.5), TEXT)
                .size()
                .x
                + 26.0;
            let rect = Rect::from_min_size(pos2(x, top), vec2(width, GOAL_HEIGHT));
            let tip = if state.stats.is_some() {
                text.goal_tips[index].to_owned()
            } else {
                format!("{}\n\n{}", text.goal_tips[index], text.goal_no_sound)
            };
            let on = on_goal(&state.params, goal);
            if button(ui, rect, text.goals[index], text.goals[index], on)
                .on_hover_text(tip)
                .clicked()
            {
                apply_goal(setter, &state.params, goal, state.stats.as_ref());
            }
            x += width + 8.0;
        }
    }
    // Everything off, to judge by ear.
    let bypass = &state.params.bypass;
    let rect = Rect::from_min_size(pos2(origin.x + 656.0, origin.y + 12.5), vec2(98.0, 28.0));
    if bypass_button(ui, rect, text.bypass, bypass.value())
        .on_hover_text(text.bypass_tip)
        .clicked()
    {
        set(setter, bypass, !bypass.value());
    }
}

/// Like the other buttons, but lit in the colour of a warning: the plugin does nothing while on.
fn bypass_button(ui: &mut egui::Ui, rect: Rect, label: &str, on: bool) -> egui::Response {
    let response = ui.interact(rect, ui.id().with("bypass"), Sense::click());
    let fill = match (on, response.hovered()) {
        (true, false) => THRESHOLD,
        (true, true) => mix(THRESHOLD, Color32::WHITE, 0.15),
        (false, true) => BUTTON_HOVER,
        (false, false) => BUTTON,
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 6.0, fill);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(12.5),
        if on { FACE } else { TEXT },
    );
    response
}

/// Wheel notches turned over a control during this frame.
fn wheel_notches(ui: &egui::Ui) -> f32 {
    ui.input(|input| {
        input
            .events
            .iter()
            .map(|event| match event {
                egui::Event::MouseWheel { unit, delta, .. } => match unit {
                    egui::MouseWheelUnit::Line => delta.y,
                    egui::MouseWheelUnit::Point => delta.y / 40.0,
                    egui::MouseWheelUnit::Page => delta.y * 4.0,
                },
                _ => 0.0,
            })
            .sum()
    })
}

/// A knob for a parameter. `shown` replaces the value written under it, for a control that
/// something else drives just now; the knob is then drawn dimmed.
#[allow(clippy::too_many_arguments)]
fn knob<P: Param>(
    ui: &mut egui::Ui,
    setter: &ParamSetter,
    param: &P,
    center: Pos2,
    radius: f32,
    color: Color32,
    label: &str,
    tip: &str,
    shown: Option<String>,
) {
    // The scale runs clockwise from the lower left to the lower right.
    const START: f32 = 0.75 * PI;
    const SWEEP: f32 = 1.5 * PI;

    let rect = Rect::from_center_size(center, Vec2::splat(2.0 * radius + 20.0));
    let response = ui.interact(rect, ui.id().with(label), Sense::click_and_drag());
    let value = param.unmodulated_normalized_value();
    let fine = ui.input(|input| input.modifiers.shift);

    // Where the drag is on the scale, kept apart from the value: a control that moves by steps
    // would otherwise swallow a slow drag, each small move being rounded back to where it was.
    let place = response.id.with("place");
    if response.drag_started() {
        setter.begin_set_parameter(param);
        ui.data_mut(|data| data.insert_temp(place, value));
    }
    if response.dragged() {
        let delta = -response.drag_delta().y / if fine { 2_000.0 } else { 220.0 };
        if delta != 0.0 {
            let position = ui.data_mut(|data| {
                let position = data.get_temp_mut_or(place, value);
                *position = (*position + delta).clamp(0.0, 1.0);
                *position
            });
            setter.set_parameter_normalized(param, position);
        }
    }
    if response.drag_stopped() {
        setter.end_set_parameter(param);
    }
    if response.double_clicked() {
        setter.begin_set_parameter(param);
        setter.set_parameter_normalized(param, param.default_normalized_value());
        setter.end_set_parameter(param);
    }
    if response.hovered() && !response.dragged() {
        let notches = wheel_notches(ui);
        if notches != 0.0 {
            // A hundredth of the travel per notch, or one step of the control where that is more.
            let plain = param.preview_plain(value);
            let mut travel = if fine { 0.001 } else { 0.01 };
            let mut target = (value + notches.signum() * travel).clamp(0.0, 1.0);
            while param.preview_plain(target) == plain && travel < 1.0 {
                travel *= 1.5;
                target = (value + notches.signum() * travel).clamp(0.0, 1.0);
            }
            setter.begin_set_parameter(param);
            setter.set_parameter_normalized(param, target);
            setter.end_set_parameter(param);
        }
    }
    let active = response.hovered() || response.dragged();
    let response = response.on_hover_text(tip);
    if response.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
    }

    let value = param.unmodulated_normalized_value();
    let driven = shown.is_some();
    let color = if driven { mix(color, CARD, 0.55) } else { color };
    let painter = ui.painter();
    let angle = START + SWEEP * value;
    painter.add(Shape::line(
        arc(center, radius + 6.0, START, START + SWEEP),
        stroke(3.0, WELL),
    ));
    if value > 0.003 {
        painter.add(Shape::line(arc(center, radius + 6.0, START, angle), stroke(3.0, color)));
    }
    painter.circle_filled(center + vec2(0.0, 2.5), radius + 1.0, Color32::from_black_alpha(70));
    painter.circle_filled(center, radius, Color32::from_rgb(62, 67, 80));
    painter.circle_filled(center, radius - 1.5, Color32::from_rgb(40, 44, 54));
    painter.circle_filled(
        center,
        radius - 5.0,
        if active {
            Color32::from_rgb(58, 63, 76)
        } else {
            Color32::from_rgb(50, 55, 67)
        },
    );
    painter.line_segment(
        [polar(center, radius * 0.34, angle), polar(center, radius - 3.0, angle)],
        stroke(2.5, if active { color } else { TEXT }),
    );
    painter.text(
        center - vec2(0.0, radius + 22.0),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(if radius < 22.0 { 9.5 } else { 10.5 }),
        TEXT_DIM,
    );
    painter.text(
        center + vec2(0.0, radius + 21.0),
        Align2::CENTER_CENTER,
        shown.unwrap_or_else(|| param.normalized_value_to_string(value, true)),
        FontId::proportional(if radius < 22.0 { 11.0 } else { 12.5 }),
        if active || driven { color } else { TEXT },
    );
}

fn controls(ui: &mut egui::Ui, setter: &ParamSetter, state: &mut State, full: Rect, now: f64, dt: f32) {
    let text = state.text;
    let params = state.params.clone();
    let painter = ui.painter().clone();
    let (left, top) = (full.left(), full.top());
    let bpm = state.meters.bpm.load(Ordering::Relaxed);

    // The eight controls that are turned all the time.
    let y = top + KNOBS;
    let at = |index: usize| pos2(left + 64.0 + index as f32 * 86.0, y);
    knob(
        ui,
        setter,
        &params.threshold,
        at(0),
        26.0,
        THRESHOLD,
        text.threshold,
        text.threshold_tip,
        None,
    );
    knob(
        ui,
        setter,
        &params.ratio,
        at(1),
        26.0,
        OUTPUT,
        text.ratio,
        text.ratio_tip,
        None,
    );
    knob(
        ui,
        setter,
        &params.knee,
        at(2),
        26.0,
        THRESHOLD,
        text.knee,
        text.knee_tip,
        None,
    );
    knob(
        ui,
        setter,
        &params.attack,
        at(3),
        26.0,
        REDUCTION,
        text.attack,
        text.attack_tip,
        None,
    );
    // A release that follows the tempo shows the length of its note.
    let synced = params.sync.value().release_ms(bpm).map(|ms| format!("{ms:.0} ms"));
    knob(
        ui,
        setter,
        &params.release,
        at(4),
        26.0,
        REDUCTION,
        text.release,
        text.release_tip,
        synced,
    );
    knob(
        ui,
        setter,
        &params.lift,
        at(5),
        26.0,
        LIFT,
        text.lift,
        text.lift_tip,
        None,
    );
    knob(
        ui,
        setter,
        &params.makeup,
        at(6),
        26.0,
        OUTPUT,
        text.makeup,
        text.makeup_tip,
        None,
    );
    knob(
        ui,
        setter,
        &params.mix,
        at(7),
        26.0,
        OUTPUT,
        text.mix,
        text.mix_tip,
        None,
    );

    // The ones that are set once.
    painter.line_segment(
        [pos2(left + 710.0, y - 48.0), pos2(left + 710.0, y + 48.0)],
        stroke(1.0, LINE),
    );
    let small = |index: usize| pos2(left + 752.0 + index as f32 * 70.0, y);
    knob(
        ui,
        setter,
        &params.hold,
        small(0),
        18.0,
        REDUCTION,
        text.hold,
        text.hold_tip,
        None,
    );
    knob(
        ui,
        setter,
        &params.range,
        small(1),
        18.0,
        REDUCTION,
        text.range,
        text.range_tip,
        None,
    );
    knob(
        ui,
        setter,
        &params.lookahead,
        small(2),
        18.0,
        OUTPUT,
        text.lookahead,
        text.lookahead_tip,
        None,
    );
    let filter_off = (params.sidechain.value() <= 20.5).then(|| text.off.to_owned());
    knob(
        ui,
        setter,
        &params.sidechain,
        small(3),
        18.0,
        OUTPUT,
        text.sidechain,
        text.sidechain_tip,
        filter_off,
    );

    // Release at the tempo, loudness match, what is taken off.
    let row = top + ROW;
    painter.text(
        pos2(left + MARGIN + 10.0, row - 12.0),
        Align2::LEFT_CENTER,
        text.sync,
        FontId::proportional(10.5),
        TEXT_DIM,
    );
    let sync_rect = Rect::from_min_size(pos2(left + MARGIN + 8.0, row), vec2(318.0, 28.0));
    let labels = [text.sync_free, "1/32", "1/16", "1/8", "1/4", "1/2"];
    selector(ui, setter, &params.sync, sync_rect, &labels, &[text.sync_tip]);

    let delta_rect = Rect::from_min_size(pos2(sync_rect.right() + 18.0, row), vec2(150.0, 28.0));
    if button(ui, delta_rect, "delta", text.delta, params.delta.value())
        .on_hover_text(text.delta_tip)
        .clicked()
    {
        set(setter, &params.delta, !params.delta.value());
    }

    let meters_rect = Rect::from_min_max(
        pos2(delta_rect.right() + 26.0, row - 28.0),
        pos2(full.right() - MARGIN, row + 46.0),
    );
    meters(ui, state, meters_rect, now, dt);
}

/// A level for a meter: half a decibel, and no number for silence.
fn level_text(db: f32) -> String {
    if db <= -99.0 {
        "—".to_owned()
    } else {
        signed(db)
    }
}

/// The levels in and out, peak and average, and the reduction: bars on a scale, and the figures to
/// a tenth of a decibel.
fn meters(ui: &mut egui::Ui, state: &mut State, rect: Rect, now: f64, dt: f32) {
    // The level bars run from this many decibels to this many over full scale.
    const BOTTOM_DB: f32 = -60.0;
    const TOP_DB: f32 = 6.0;
    let text = state.text;
    let painter = ui.painter().clone();
    ui.interact(rect, ui.id().with("meters"), Sense::hover())
        .on_hover_text(text.meters_tip);

    // What the audio thread measured since the last frame.
    let reduction = state.meters.reduction_db.swap(0.0, Ordering::Relaxed);
    state.reduction_bar = reduction.min(state.reduction_bar + 30.0 * dt).min(0.0);
    if reduction <= state.reduction_hold.0 || now - state.reduction_hold.1 > HOLD_SECONDS {
        state.reduction_hold = (state.reduction_bar, now);
    }
    let peaks = [
        state.meters.input_peak.swap(0.0, Ordering::Relaxed),
        state.meters.output_peak.swap(0.0, Ordering::Relaxed),
    ];
    for (hold, peak) in state.peak_holds.iter_mut().zip(peaks) {
        let level = decibels(peak).max(-120.0);
        if level >= hold.0 || now - hold.1 > HOLD_SECONDS {
            *hold = (level, now);
        }
    }
    let averages = [&state.meters.input_power, &state.meters.output_power]
        .map(|power| (10.0 * power.load(Ordering::Relaxed).max(1e-12).log10()).max(-120.0));

    let bar_left = rect.left() + 62.0;
    let bar_right = rect.right() - 112.0;
    let width = bar_right - bar_left;
    let peak_x = rect.right() - 56.0;
    let mean_x = rect.right();
    for (x, label) in [(peak_x, text.peak), (mean_x, text.mean)] {
        painter.text(
            pos2(x, rect.top() + 6.0),
            Align2::RIGHT_CENTER,
            label,
            FontId::proportional(9.5),
            TEXT_DIM,
        );
    }

    let place = |db: f32| bar_left + ((db - BOTTOM_DB) / (TOP_DB - BOTTOM_DB)).clamp(0.0, 1.0) * width;
    for (name, color, index) in [(text.input, INPUT, 0usize), (text.output, OUTPUT, 1)] {
        let y = rect.top() + 22.0 + index as f32 * 17.0;
        let bar = Rect::from_min_max(pos2(bar_left, y - 4.5), pos2(bar_right, y + 4.5));
        let (held, average) = (state.peak_holds[index].0, averages[index]);
        // Over full scale: the next device will clip.
        let over = held > 0.0;
        painter.text(
            pos2(rect.left(), y),
            Align2::LEFT_CENTER,
            name,
            FontId::proportional(11.0),
            TEXT_DIM,
        );
        painter.rect_filled(bar, 2.0, WELL);
        // The average as the body of the bar, the peak of this frame as a thinner one over it.
        if average > BOTTOM_DB {
            painter.rect_filled(Rect::from_min_max(bar.min, pos2(place(average), bar.max.y)), 2.0, color);
        }
        let peak = decibels(peaks[index]);
        if peak > BOTTOM_DB {
            painter.rect_filled(
                Rect::from_min_max(pos2(bar.left(), y - 1.5), pos2(place(peak), y + 1.5)),
                0.0,
                mix(color, Color32::WHITE, 0.45),
            );
        }
        if held > BOTTOM_DB {
            let x = place(held);
            painter.line_segment(
                [pos2(x, bar.top() - 1.0), pos2(x, bar.bottom() + 1.0)],
                stroke(2.0, if over { CLIP } else { TEXT }),
            );
        }
        let zero = place(0.0);
        painter.line_segment(
            [pos2(zero, bar.top()), pos2(zero, bar.bottom())],
            stroke(1.0, faded(CLIP, 0.8)),
        );
        painter.text(
            pos2(peak_x, y),
            Align2::RIGHT_CENTER,
            level_text(held),
            FontId::monospace(11.5),
            if over { CLIP } else { TEXT },
        );
        painter.text(
            pos2(mean_x, y),
            Align2::RIGHT_CENTER,
            level_text(average),
            FontId::monospace(11.5),
            TEXT,
        );
    }
    // Scale of the two level bars.
    let scale_y = rect.top() + 22.0 + 17.0 + 9.0;
    for mark in [-48.0, -36.0, -24.0, -18.0, -12.0, -6.0, 0.0] {
        let x = place(mark);
        painter.line_segment([pos2(x, scale_y - 3.0), pos2(x, scale_y)], stroke(1.0, TEXT_DIM));
        painter.text(
            pos2(x, scale_y + 6.0),
            Align2::CENTER_CENTER,
            format!("{mark:.0}"),
            FontId::proportional(8.5),
            TEXT_DIM,
        );
    }

    // The reduction on a finer scale of its own: 24 dB over the same width, zero on the right.
    let y = scale_y + 22.0;
    let bar = Rect::from_min_max(pos2(bar_left, y - 4.5), pos2(bar_right, y + 4.5));
    let share = |db: f32| bar.right() - (-db / REDUCTION_SPAN_DB).clamp(0.0, 1.0) * width;
    painter.text(
        pos2(rect.left(), y),
        Align2::LEFT_CENTER,
        text.reduction,
        FontId::proportional(11.0),
        TEXT_DIM,
    );
    painter.rect_filled(bar, 2.0, WELL);
    painter.rect_filled(
        Rect::from_min_max(pos2(share(state.reduction_bar), bar.top()), bar.max),
        2.0,
        REDUCTION,
    );
    let held = share(state.reduction_hold.0);
    painter.line_segment(
        [pos2(held, bar.top() - 1.0), pos2(held, bar.bottom() + 1.0)],
        stroke(2.0, TEXT),
    );
    for mark in [0.0, 3.0, 6.0, 9.0, 12.0, 18.0, 24.0] {
        let x = share(-mark);
        painter.line_segment(
            [pos2(x, bar.bottom() + 2.0), pos2(x, bar.bottom() + 5.0)],
            stroke(1.0, TEXT_DIM),
        );
        painter.text(
            pos2(x, bar.bottom() + 11.0),
            Align2::CENTER_CENTER,
            format!("{mark:.0}"),
            FontId::proportional(8.5),
            TEXT_DIM,
        );
    }
    painter.text(
        pos2(peak_x, y),
        Align2::RIGHT_CENTER,
        signed(state.reduction_hold.0),
        FontId::monospace(11.5),
        REDUCTION,
    );
    painter.text(
        pos2(mean_x, y),
        Align2::RIGHT_CENTER,
        signed(state.reduction_bar),
        FontId::monospace(11.5),
        REDUCTION,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_height_on_the_scope_gives_back_its_level() {
        for linear in [false, true] {
            for db in [-48.0, -30.0, -18.0, -6.0, 0.0] {
                let back = height_level(level_height(db, linear), linear);
                assert!((back - db).abs() < 1e-3, "{db} {back} {linear}");
            }
            assert_eq!(level_height(6.0, linear), 1.0);
            assert_eq!(sample_height(0.0, linear), 0.0);
        }
        assert_eq!(level_height(-60.0, false), 0.0);
        assert_eq!(height_level(2.0, false), 0.0);
    }

    #[test]
    fn levels_are_written_with_their_sign_and_no_minus_zero() {
        assert_eq!(signed(-3.26), "-3.5");
        assert_eq!(signed(-3.2), "-3.0");
        assert_eq!(signed(2.0), "+2.0");
        assert_eq!(signed(-0.2), "0.0");
        assert_eq!(halves(14.3), "14.5");
    }

    #[test]
    fn a_goal_is_recognised_once_applied_by_hand() {
        let params = ReliefParams::default();
        assert!(!GOALS.iter().any(|goal| on_goal(&params, goal)));
        assert_eq!(style_of(compress::Style::Vintage), StyleParam::Vintage);
    }
}
