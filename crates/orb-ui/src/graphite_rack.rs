//! Native, spacious Graphite rack. Controls retain the existing Panel event routes.

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Ui, Vec2};

use crate::app::App;
use crate::layout;

pub const WIDTH: f32 = 1760.0;
pub const HEIGHT: f32 = 1300.0;
const ACID: Color32 = Color32::from_rgb(190, 215, 126);
const INK: Color32 = Color32::from_rgb(232, 234, 231);
const DIM: Color32 = Color32::from_rgb(133, 138, 136);
const FACE: Color32 = Color32::from_rgb(29, 31, 32);
const BORDER: Color32 = Color32::from_rgb(54, 58, 57);
const ROWS: [(f32, f32); 4] = [
    (84.0, 168.0),
    (262.0, 168.0),
    (440.0, 250.0),
    (700.0, 250.0),
];
const MACHINES: [&str; 4] = ["TB-303 A", "TB-303 B", "TR-808", "TR-909"];
const NOTES: [&str; 13] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B", "C+",
];

type DrumParameter = (&'static str, &'static str);

// These are the actual controls of each engine voice, not a common synthetic channel strip.
// Hats use the separate closed-hat level supported by the controller router.
const VOICES_808: [&[DrumParameter]; 12] = [
    &[("ac_level", "LEVEL")],
    &[
        ("bd_level", "LEVEL"),
        ("bd_tone", "TONE"),
        ("bd_decay", "DECAY"),
    ],
    &[
        ("sd_level", "LEVEL"),
        ("sd_tone", "TONE"),
        ("sd_snappy", "SNAPPY"),
    ],
    &[("lt_level", "LEVEL"), ("lt_tuning", "TUNE")],
    &[("mt_level", "LEVEL"), ("mt_tuning", "TUNE")],
    &[("ht_level", "LEVEL"), ("ht_tuning", "TUNE")],
    &[("rs_level", "LEVEL")],
    &[("cp_level", "LEVEL")],
    &[("cb_level", "LEVEL")],
    &[
        ("cy_level", "LEVEL"),
        ("cy_tone", "TONE"),
        ("cy_decay", "DECAY"),
    ],
    &[("oh_level", "LEVEL"), ("oh_decay", "DECAY")],
    &[("ch_level", "LEVEL")],
];

const VOICES_909: [&[DrumParameter]; 12] = [
    &[("ac_level", "LEVEL"), ("flam", "FLAM")],
    &[
        ("bd_level", "LEVEL"),
        ("bd_tune", "TUNE"),
        ("bd_attack", "ATTACK"),
        ("bd_decay", "DECAY"),
    ],
    &[
        ("sd_level", "LEVEL"),
        ("sd_tune", "TUNE"),
        ("sd_tone", "TONE"),
        ("sd_snappy", "SNAPPY"),
    ],
    &[
        ("lt_level", "LEVEL"),
        ("lt_tune", "TUNE"),
        ("lt_decay", "DECAY"),
    ],
    &[
        ("mt_level", "LEVEL"),
        ("mt_tune", "TUNE"),
        ("mt_decay", "DECAY"),
    ],
    &[
        ("ht_level", "LEVEL"),
        ("ht_tune", "TUNE"),
        ("ht_decay", "DECAY"),
    ],
    &[("rs_level", "LEVEL")],
    &[("cp_level", "LEVEL")],
    &[("ch_level", "LEVEL"), ("ch_decay", "DECAY")],
    &[("hh_level", "LEVEL"), ("oh_decay", "DECAY")],
    &[("cc_level", "LEVEL"), ("cc_tune", "TUNE")],
    &[("rc_level", "LEVEL"), ("rc_tune", "TUNE")],
];

/// The height in points of the step buttons on the touch pages (`App::graphite_pages`), and of
/// the drum voices' buttons, whatever the scale: Apple's smallest touch target is 44 points.
const TOUCH_STEP: f32 = 44.0;
const TOUCH_VOICE: f32 = 40.0;
/// The touch pages' margin and gap between rows, and the height of their rail, in points.
const TOUCH_GAP: f32 = 12.0;
const RAIL_HEIGHT: f32 = 80.0;
/// The touch pages: the two TB-303s, each drum machine alone, the sampler and the console.
const PAGES: usize = 5;
/// The rail's tranches: their names, and the page each one opens.
const RAIL: [(&str, usize); 6] = [
    ("TB-303 A", 0),
    ("TB-303 B", 0),
    ("TR-808", 1),
    ("TR-909", 2),
    ("SAMPLER", 3),
    ("FX · MASTER", 4),
];
/// The height of a drum row's voice columns (their knobs and switch) on the desktop rack.
const DRUM_COLUMN: f32 = 165.0;

#[derive(Clone, Copy)]
struct Rack {
    origin: Pos2,
    scale: f32,
    /// A row of the touch pages: its step buttons, and its drum voices' buttons, are
    /// `TOUCH_STEP` and `TOUCH_VOICE` points tall.
    touch: bool,
    /// The height of a drum row's voice columns: `DRUM_COLUMN`, or taller for a drum machine
    /// alone on its touch page, whose knobs then grow to fill them (`Rack::drum_knob`).
    column: f32,
}

impl Rack {
    fn fit(avail: Rect) -> Self {
        let scale = (avail.width() / WIDTH)
            .min(avail.height() / HEIGHT)
            .max(0.1);
        Self {
            origin: avail.center() - Vec2::new(WIDTH, HEIGHT) * scale * 0.5,
            scale,
            touch: false,
            column: DRUM_COLUMN,
        }
    }

    /// A drum voice's knob `n` in its column at `x`, in a row at `y`, for a machine whose voices
    /// have at most `most` knobs. In taller columns the knobs are wider, one row of the columns
    /// per parameter, down to the switches at the columns' foot.
    fn drum_knob(self, x: f32, y: f32, n: usize, most: usize) -> Rect {
        if self.column <= DRUM_COLUMN {
            return self.rect(x + 12.0, y + 35.0 + n as f32 * 40.0, 22.0, 40.0);
        }
        let pitch = (self.column - 26.0) / most as f32;
        // `rack_knob` draws the knob as wide as its rect and its label at the rect's foot
        let width = ((pitch - 14.0) / 1.28).min(40.0);
        self.rect(
            x + (46.0 - width) * 0.5,
            y + 35.0 + n as f32 * pitch,
            width,
            1.28 * width + 14.0,
        )
    }

    /// A TB-303 row's step buttons: their top below the row's top, and their height.
    fn tb_steps(self) -> (f32, f32) {
        (
            126.0,
            if self.touch {
                TOUCH_STEP / self.scale
            } else {
                27.0
            },
        )
    }

    /// A drum row's voice buttons and step buttons: the top of each below the row's top, and
    /// the height of each.
    fn drum_strips(self) -> [(f32, f32); 2] {
        // under the voice columns, which start 33 below the row's top
        let top = 37.0 + self.column;
        if self.touch {
            let voice = TOUCH_VOICE / self.scale;
            [(top, voice), (top + 6.0 + voice, TOUCH_STEP / self.scale)]
        } else {
            [(top, 18.0), (top + 24.0, 19.0)]
        }
    }

    /// A row's height: the desktop's (`ROWS`), or on the touch pages that of its taller buttons.
    fn row_height(self, row: usize) -> f32 {
        if !self.touch {
            ROWS[row].1
        } else if row < 2 {
            let (top, height) = self.tb_steps();
            top + height + 12.0
        } else {
            let (top, height) = self.drum_strips()[1];
            top + height + 10.0
        }
    }

    fn rect(self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(
            self.origin + Vec2::new(x * WIDTH / 1280.0, y) * self.scale,
            Vec2::new(w * WIDTH / 1280.0, h) * self.scale,
        )
    }

    fn text(self, ui: &Ui, x: f32, y: f32, size: f32, text: &str, color: Color32) {
        ui.painter().text(
            self.origin + Vec2::new(x * WIDTH / 1280.0, y) * self.scale,
            Align2::LEFT_CENTER,
            text,
            FontId::proportional(size * self.scale * 1.2),
            color,
        );
    }

    fn card(self, ui: &Ui, rect: Rect) {
        ui.painter().rect_filled(rect, 6.0 * self.scale, FACE);
        ui.painter().rect_stroke(
            rect,
            6.0 * self.scale,
            Stroke::new(self.scale, BORDER),
            egui::StrokeKind::Inside,
        );
    }
}

fn button(
    ui: &mut Ui,
    rack: Rack,
    rect: Rect,
    id: impl std::hash::Hash + std::fmt::Debug,
    text: &str,
    selected: bool,
) -> egui::Response {
    let response = ui.interact(
        rect,
        egui::Id::unique(("graphite-button", id)),
        Sense::click(),
    );
    let fill = if selected {
        ACID
    } else if response.hovered() {
        Color32::from_rgb(62, 67, 63)
    } else {
        Color32::from_rgb(40, 44, 43)
    };
    ui.painter().rect_filled(rect, 3.0 * rack.scale, fill);
    ui.painter().rect_stroke(
        rect,
        3.0 * rack.scale,
        Stroke::new(rack.scale, if selected { ACID } else { BORDER }),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        FontId::proportional(11.0 * rack.scale),
        if selected { Color32::BLACK } else { INK },
    );
    response
}

/// Slots under each TB's routing buttons, reserved for its independent sidechain controls.
pub(crate) fn sidechain_areas(avail: Rect) -> [Rect; 2] {
    let rack = Rack::fit(avail);
    [0, 1].map(|row| rack.rect(858.0, ROWS[row].0 + 119.0, 176.0, 39.0))
}

pub(crate) fn machine_power_button(
    ui: &mut Ui,
    rect: Rect,
    scale: f32,
    id: impl std::hash::Hash + std::fmt::Debug,
    enabled: bool,
) -> egui::Response {
    button(
        ui,
        Rack {
            origin: Pos2::ZERO,
            scale,
            touch: false,
            column: DRUM_COLUMN,
        },
        rect,
        id,
        "ON",
        enabled,
    )
}

/// Where the touch pages put the transport, the page and the rail's tranches, in a window.
struct TouchLayout {
    transport: Rack,
    page: Rect,
    rail: [Rect; 6],
}

impl TouchLayout {
    fn new(avail: Rect) -> Self {
        let inner = avail.shrink(TOUCH_GAP);
        // the transport's card spans the width
        let scale = (inner.width() / (1252.0 * WIDTH / 1280.0)).max(0.1);
        let transport = Rack {
            origin: inner.min - Vec2::new(14.0 * WIDTH / 1280.0, 10.0) * scale,
            scale,
            touch: false,
            column: DRUM_COLUMN,
        };
        let rail_top = inner.bottom() - RAIL_HEIGHT;
        let page = Rect::from_min_max(
            Pos2::new(inner.left(), inner.top() + 60.0 * scale + TOUCH_GAP),
            Pos2::new(inner.right(), rail_top - TOUCH_GAP),
        );
        let width = (inner.width() - 5.0 * 8.0) / 6.0;
        let rail = std::array::from_fn(|i| {
            Rect::from_min_size(
                Pos2::new(inner.left() + i as f32 * (width + 8.0), rail_top),
                Vec2::new(width, RAIL_HEIGHT),
            )
        });
        Self {
            transport,
            page,
            rail,
        }
    }
}

/// The width of a row without its mixer strip, as the touch pages draw it.
const TOUCH_ROW: f32 = 832.0 * WIDTH / 1280.0;

/// A rack for a touch page's rows, at `scale` and centered in the page, from its top.
fn touch_rack(page: Rect, scale: f32, column: f32) -> Rack {
    Rack {
        origin: Pos2::new(
            page.center().x - (TOUCH_ROW * 0.5 + 14.0 * WIDTH / 1280.0) * scale,
            page.top(),
        ),
        scale,
        touch: true,
        column,
    }
}

/// The two TB-303s stacked in their touch page: the rack, and the top of each row in it. The
/// rows are as wide as the page, unless their step buttons need more height than it has; then
/// they are smaller and centered.
fn touch_basses(page: Rect) -> (Rack, [f32; 2]) {
    // a TB-303 row is `138 * scale + TOUCH_STEP` points tall (`Rack::row_height`)
    let scale = (page.width() / TOUCH_ROW)
        .min((page.height() - TOUCH_GAP - 2.0 * TOUCH_STEP) / (2.0 * 138.0))
        .max(0.1);
    let rack = touch_rack(page, scale, DRUM_COLUMN);
    (rack, [0.0, rack.row_height(0) + TOUCH_GAP / scale])
}

/// A drum machine alone in its touch page, its row at the page's top: as wide as the page,
/// unless it needs more height than it has, and as tall as the page, its voice columns taking
/// the height left for larger knobs.
fn touch_drums(page: Rect) -> Rack {
    // a drum row is `(column + 53) * scale + TOUCH_VOICE + TOUCH_STEP` points tall
    let left = page.height() - TOUCH_VOICE - TOUCH_STEP;
    let scale = (page.width() / TOUCH_ROW)
        .min(left / (DRUM_COLUMN + 53.0))
        .max(0.1);
    touch_rack(page, scale, (left / scale - 53.0).max(DRUM_COLUMN))
}

/// A level fader of the touch rail: a touch or a drag anywhere along it sets the level there.
/// The new level, from 0 to 1, when it moved.
fn rail_fader(
    ui: &mut Ui,
    rect: Rect,
    id: impl std::hash::Hash + std::fmt::Debug,
    fraction: f32,
) -> Option<f32> {
    let response = ui.interact(
        rect,
        egui::Id::unique(("rail-fader", id)),
        Sense::click_and_drag(),
    );
    let track = Rect::from_center_size(rect.center(), Vec2::new(rect.width(), 6.0));
    let x = track.left() + track.width() * fraction.clamp(0.0, 1.0);
    ui.painter()
        .rect_filled(track, 3.0, Color32::from_rgb(40, 44, 43));
    ui.painter().rect_filled(
        Rect::from_min_max(track.min, Pos2::new(x, track.bottom())),
        3.0,
        ACID,
    );
    ui.painter().rect_filled(
        Rect::from_center_size(Pos2::new(x, track.center().y), Vec2::new(14.0, 28.0)),
        3.0,
        INK,
    );
    if response.dragged() || response.clicked() {
        response
            .interact_pointer_pos()
            .map(|pos| ((pos.x - track.left()) / track.width()).clamp(0.0, 1.0))
    } else {
        None
    }
}

impl App {
    /// Draw transport, four instruments and their mixer strips. The caller embeds the sampler
    /// and effects in the returned rectangles, in screen coordinates.
    pub(crate) fn graphite_rack(&mut self, ui: &mut Ui, avail: Rect) -> (Rect, Rect) {
        let rack = Rack::fit(avail);
        ui.painter()
            .rect_filled(avail, 0.0, Color32::from_rgb(12, 14, 14));
        let active = !self.browsing() && !self.prompting() && !self.error_open();
        ui.add_enabled_ui(active, |ui| {
            self.rack_transport(ui, rack);
            for (row, &(y, _)) in ROWS.iter().enumerate() {
                self.rack_row(ui, rack, row, y, true);
            }
        });
        self.rack_advanced(ui);
        (
            rack.rect(14.0, 962.0, 1030.0, 320.0),
            rack.rect(1058.0, 84.0, 208.0, 1202.0),
        )
    }

    /// The touch pages, for the iPad (docs/web.md): the transport on top, one page in the middle
    /// and at the bottom a rail with each machine's level and ON, whose tranches turn the pages.
    /// The pages are the two TB-303s, the TR-808, the TR-909, the sampler, and the console (the
    /// machines' mixer strips and the effects). Each page fits the window: no scrolling.
    pub(crate) fn graphite_pages(&mut self, ui: &mut Ui, avail: Rect) {
        let page = self.touch_page.unwrap_or(0).min(PAGES - 1);
        let layout = TouchLayout::new(avail);
        ui.painter()
            .rect_filled(avail, 0.0, Color32::from_rgb(12, 14, 14));
        let active = !self.browsing() && !self.prompting() && !self.error_open();
        ui.add_enabled_ui(active, |ui| {
            self.rack_transport(ui, layout.transport);
            match page {
                0 => {
                    let (rack, ys) = touch_basses(layout.page);
                    for (row, y) in ys.into_iter().enumerate() {
                        self.rack_row(ui, rack, row, y, false);
                    }
                }
                // the TR-808's page, then the TR-909's: rows 2 and 3
                1 | 2 => self.rack_row(ui, touch_drums(layout.page), page + 1, 0.0, false),
                3 => self.graphite_sampler(ui, layout.page),
                _ => self.touch_console(ui, layout.page),
            }
            self.touch_rail(ui, layout.rail, page);
        });
        self.rack_advanced(ui);
    }

    /// The console page: the four machines' mixer strips side by side, the TB-303s' sidechain
    /// under theirs, and the effects and the master across the rest of the page.
    fn touch_console(&mut self, ui: &mut Ui, page: Rect) {
        let strip = 198.0 * WIDTH / 1280.0;
        let scale = ((page.width() - 3.0 * TOUCH_GAP) / (4.0 * strip))
            .min(page.height() * 0.4 / 168.0)
            .max(0.1);
        for (row, &(y, _)) in ROWS.iter().enumerate() {
            let left = page.left() + row as f32 * (strip * scale + TOUCH_GAP);
            let rack = Rack {
                origin: Pos2::new(left, page.top()) - Vec2::new(846.0 * WIDTH / 1280.0, y) * scale,
                scale,
                touch: false,
                column: DRUM_COLUMN,
            };
            let card = rack.rect(846.0, y, 198.0, 168.0);
            rack.card(ui, card);
            ui.scope_builder(egui::UiBuilder::new().max_rect(card), |ui| {
                // the drum machines' strips are drawn for rows taller than the card
                ui.set_clip_rect(card);
                self.rack_mixer(ui, rack, row, y);
                rack.text(ui, 885.0, y + 19.0, 10.0, MACHINES[row], INK);
            });
            if row < 2 {
                self.graphite_sidechain(ui, rack.rect(858.0, y + 119.0, 176.0, 39.0), row);
            }
        }
        let top = page.top() + 168.0 * scale + TOUCH_GAP;
        self.graphite_fx(
            ui,
            Rect::from_min_max(Pos2::new(page.left(), top), page.max),
            true,
        );
    }

    /// The touch pages' rail: a tranche per machine, the sampler and the effects. A machine's
    /// has its level and its ON, the same controls as its mixer strip; the effects' has the
    /// master's meters (its level is the transport's). A touch elsewhere on a tranche opens its
    /// page, whose tranches are outlined.
    fn touch_rail(&mut self, ui: &mut Ui, rail: [Rect; 6], page: usize) {
        for (i, (&(name, opens), rect)) in RAIL.iter().zip(rail).enumerate() {
            if ui
                .interact(rect, egui::Id::unique(("touch-rail", i)), Sense::click())
                .clicked()
            {
                self.touch_page = Some(opens);
                if i < 4 {
                    self.panel.focus = i;
                }
            }
            let shown = opens == page;
            ui.painter().rect_filled(rect, 6.0, FACE);
            ui.painter().rect_stroke(
                rect,
                6.0,
                Stroke::new(
                    if shown { 2.0 } else { 1.0 },
                    if shown { ACID } else { BORDER },
                ),
                egui::StrokeKind::Inside,
            );
            ui.painter().text(
                rect.left_top() + Vec2::new(12.0, 18.0),
                Align2::LEFT_CENTER,
                name,
                FontId::proportional(13.0),
                INK,
            );
            let power = Rect::from_min_size(
                Pos2::new(rect.right() - 64.0, rect.center().y - 22.0),
                Vec2::new(52.0, 44.0),
            );
            let level = Rect::from_min_max(
                Pos2::new(rect.left() + 12.0, rect.bottom() - 46.0),
                Pos2::new(power.left() - 14.0, rect.bottom() - 2.0),
            );
            if i < 4 {
                let mixer = format!("mixer{}", i + 1);
                let id = format!("{mixer}.level");
                let fraction = self.panel.fader(&id) as f32 / 999.0;
                if let Some(fraction) = rail_fader(ui, level, &id, fraction) {
                    self.panel.held = Some(id.clone());
                    self.panel.set_fader(&id, (fraction * 999.0).round() as i32);
                }
                let mute = format!("{mixer}.mute");
                let on = self.panel.toggle_on(&mute);
                if machine_power_button(ui, power, 1.0, ("rail", i), on).clicked() {
                    self.panel.press(&mute, 0.0);
                }
            } else if i == 4 {
                let before = self.studio.settings.clone();
                let bus = &mut self.studio.settings.sampler_bus;
                if let Some(fraction) = rail_fader(ui, level, "sampler", bus.gain as f32 / 2.0) {
                    bus.gain = f64::from(fraction) * 2.0;
                }
                if machine_power_button(ui, power, 1.0, ("rail", i), bus.enabled).clicked() {
                    bus.enabled = !bus.enabled;
                }
                if self.studio.settings != before {
                    self.studio.changed();
                    self.doc.modified = true;
                }
            } else {
                for (k, key) in ["master.meter_l", "master.meter_r"].into_iter().enumerate() {
                    let meter = f32::from(*self.panel.meters.get(key).unwrap_or(&0)) / 31.0;
                    let bar = Rect::from_min_size(
                        Pos2::new(rect.left() + 12.0, rect.bottom() - 32.0 + k as f32 * 10.0),
                        Vec2::new(rect.width() - 24.0, 5.0),
                    );
                    ui.painter()
                        .rect_filled(bar, 2.0, Color32::from_rgb(40, 44, 43));
                    ui.painter().rect_filled(
                        Rect::from_min_size(
                            bar.min,
                            Vec2::new(bar.width() * meter.clamp(0.0, 1.0), bar.height()),
                        ),
                        2.0,
                        ACID,
                    );
                }
            }
        }
    }

    /// One machine's row: its card, name, patterns, sound and buttons, and on the desktop its
    /// mixer strip, which the touch pages show on the console instead.
    fn rack_row(&mut self, ui: &mut Ui, rack: Rack, row: usize, y: f32, mixer: bool) {
        let h = rack.row_height(row);
        rack.card(
            ui,
            rack.rect(14.0, y, if mixer { 1030.0 } else { 832.0 }, h),
        );
        ui.painter().rect_filled(
            rack.rect(14.0, y + 10.0, 3.0, h - 20.0),
            rack.scale,
            if self.panel.focus == row {
                ACID
            } else {
                BORDER
            },
        );
        rack.text(ui, 30.0, y + 19.0, 16.0, MACHINES[row], INK);
        rack.text(
            ui,
            206.0,
            y + 19.0,
            8.0,
            if row < 2 {
                "BASS SYNTHESIZER"
            } else {
                "RHYTHM COMPOSER"
            },
            DIM,
        );
        self.rack_patterns(ui, rack, row, y);
        if row < 2 {
            self.rack_tb(ui, rack, row, y);
        } else {
            self.rack_tr(ui, rack, row, y);
        }
        if mixer {
            self.rack_mixer(ui, rack, row, y);
        }
        if button(
            ui,
            rack,
            rack.rect(740.0, y + 9.0, 43.0, 19.0),
            (row, "random"),
            "RND",
            false,
        )
        .clicked()
        {
            self.random_pattern(row);
        }
        if button(
            ui,
            rack,
            rack.rect(789.0, y + 9.0, 43.0, 19.0),
            (row, "edit"),
            "EDIT",
            false,
        )
        .clicked()
        {
            ui.ctx()
                .data_mut(|d| d.insert_temp(egui::Id::unique("graphite-edit"), Some(row)));
        }
        if row < 2 {
            if button(
                ui,
                rack,
                rack.rect(685.0, y + 9.0, 49.0, 19.0),
                (row, "arp"),
                "ARP",
                false,
            )
            .on_hover_text("Apply arpeggio now. Configure it in Options > Arpeggiator.")
            .clicked()
            {
                self.apply_arpeggiator_from_rack(row);
            }
            if button(
                ui,
                rack,
                rack.rect(617.0, y + 9.0, 62.0, 19.0),
                (row, "link"),
                "LINK TB",
                self.generator.options.link_tb,
            )
            .clicked()
            {
                self.generator.options.link_tb = !self.generator.options.link_tb;
            }
        }
    }

    fn rack_transport(&mut self, ui: &mut Ui, rack: Rack) {
        rack.card(ui, rack.rect(14.0, 10.0, 1252.0, 60.0));
        rack.text(ui, 30.0, 32.0, 22.0, "ACID RECALL", INK);
        rack.text(ui, 31.0, 53.0, 8.0, "GRAPHITE / STUDIO", DIM);
        for (i, (id, label, on)) in [
            ("transport.play", "PLAY", self.panel.transport.playing),
            ("transport.stop", "STOP", false),
            ("transport.record", "REC", self.panel.transport.recording),
            ("transport.loop", "LOOP", self.panel.transport.looping),
        ]
        .into_iter()
        .enumerate()
        {
            if button(
                ui,
                rack,
                rack.rect(231.0 + i as f32 * 56.0, 25.0, 50.0, 29.0),
                id,
                label,
                on,
            )
            .clicked()
            {
                self.panel.press(id, 0.0);
            }
        }
        let tempo = self.panel.transport.tempo_display();
        rack.text(ui, 477.0, 28.0, 9.0, "TEMPO", DIM);
        rack.text(ui, 477.0, 47.0, 18.0, &format!("{tempo} BPM"), ACID);
        for (up, x, label) in [(false, 566.0, "-"), (true, 591.0, "+")] {
            if button(
                ui,
                rack,
                rack.rect(x, 28.0, 21.0, 24.0),
                ("tempo", up),
                label,
                false,
            )
            .clicked()
            {
                self.panel.arrow(if up {
                    "transport.tempo_up"
                } else {
                    "transport.tempo_down"
                });
            }
        }
        let song = self.panel.transport.song_mode;
        if button(
            ui,
            rack,
            rack.rect(637.0, 25.0, 70.0, 29.0),
            "song-mode",
            if song { "SONG" } else { "PATTERN" },
            song,
        )
        .clicked()
        {
            self.panel.set_switch("transport.mode", u8::from(!song));
        }
        for (i, label) in ["MIDI", "TOOLS", "MORE"].into_iter().enumerate() {
            if button(
                ui,
                rack,
                rack.rect(724.0 + i as f32 * 63.0, 25.0, 57.0, 29.0),
                ("transport-tool", i),
                label,
                false,
            )
            .clicked()
            {
                match i {
                    0 => self.midi.open = true,
                    1 => self.generator.open = true,
                    _ => {
                        ui.ctx().data_mut(|d| {
                            d.insert_temp(egui::Id::unique("graphite-edit"), Some(4usize));
                        });
                    }
                }
            }
        }
        rack.text(ui, 934.0, 29.0, 9.0, "MASTER", DIM);
        self.rack_fader(
            ui,
            rack,
            "master.fader",
            rack.rect(935.0, 40.0, 185.0, 12.0),
            false,
        );
        let comp = self.panel.toggle_on("master.comp");
        if button(
            ui,
            rack,
            rack.rect(1140.0, 25.0, 104.0, 29.0),
            "master.comp",
            "COMP MASTER",
            comp,
        )
        .clicked()
        {
            self.panel.press("master.comp", 0.0);
        }
    }

    fn rack_patterns(&mut self, ui: &mut Ui, rack: Rack, row: usize, y: f32) {
        let section = format!("pattern{}", row + 1);
        for i in 0..8u8 {
            let id = format!("{section}.pattern{}", i + 1);
            if button(
                ui,
                rack,
                rack.rect(28.0 + i as f32 * 22.5, y + 39.0, 20.0, 22.0),
                &id,
                &(i + 1).to_string(),
                self.panel.rows[row].lit_button() == Some(i),
            )
            .clicked()
            {
                self.panel.press(&id, 0.0);
            }
        }
        for (i, name) in ["A", "B", "C", "D"].into_iter().enumerate() {
            let id = format!("{section}.bank{name}");
            if button(
                ui,
                rack,
                rack.rect(28.0 + i as f32 * 45.0, y + 67.0, 42.0, 20.0),
                &id,
                name,
                self.panel.rows[row].bank as usize == i,
            )
            .clicked()
            {
                self.panel.press(&id, 0.0);
            }
        }
        let p = self.panel.rows[row].pattern as usize;
        rack.text(
            ui,
            30.0,
            y + 103.0,
            9.0,
            &format!("LENGTH {:02}", self.panel.rows[row].len[p]),
            DIM,
        );
        for (up, x, label) in [(false, 102.0, "-"), (true, 125.0, "+")] {
            if button(
                ui,
                rack,
                rack.rect(x, y + 94.0, 20.0, 19.0),
                (row, "length", up),
                label,
                false,
            )
            .clicked()
            {
                let len = i32::from(self.panel.rows[row].len[p]) + if up { 1 } else { -1 };
                self.panel.set_pattern_length(row, len.clamp(1, 16) as u8);
            }
        }
        let id = format!("{section}.shuffle");
        if button(
            ui,
            rack,
            rack.rect(152.0, y + 94.0, 54.0, 19.0),
            &id,
            "SWING",
            self.panel.toggle_on(&id),
        )
        .clicked()
        {
            self.panel.press(&id, 0.0);
        }
        if row >= 2 {
            if button(
                ui,
                rack,
                rack.rect(28.0, y + 123.0, 178.0, 19.0),
                (row, "groove"),
                "GROOVE GENERATOR",
                false,
            )
            .clicked()
            {
                self.generator.open = true;
            }
        } else {
            let id = format!("tb303_{}.wave", row + 1);
            let wave = self.panel.switch(&id);
            if button(
                ui,
                rack,
                rack.rect(28.0, y + 123.0, 82.0, 21.0),
                &id,
                if wave == 0 { "SAW" } else { "SQUARE" },
                false,
            )
            .clicked()
            {
                self.panel.set_switch(&id, u8::from(wave == 0));
            }
            if button(
                ui,
                rack,
                rack.rect(117.0, y + 123.0, 89.0, 21.0),
                (row, "enable"),
                "ENABLED",
                self.panel.rows[row].enabled,
            )
            .clicked()
            {
                self.panel.press(&format!("{section}.on"), 0.0);
            }
        }
    }

    fn rack_tb(&mut self, ui: &mut Ui, rack: Rack, row: usize, y: f32) {
        for (i, (id, name)) in [
            ("tune", "TUNE"),
            ("cutoff", "CUTOFF"),
            ("reso", "RESONANCE"),
            ("envmod", "ENV MOD"),
            ("decay", "DECAY"),
            ("accent", "ACCENT"),
        ]
        .into_iter()
        .enumerate()
        {
            self.rack_knob(
                ui,
                rack,
                &format!("tb303_{}.{id}", row + 1),
                name,
                rack.rect(241.0 + i as f32 * 96.0, y + 40.0, 55.0, 64.0),
            );
        }
        let pattern = self.panel.rows[row].pattern;
        let length = usize::from(self.panel.rows[row].len[pattern as usize]);
        let (top, height) = rack.tb_steps();
        for step in 0..16 {
            let note = self.panel.synth[row].patterns[pattern as usize][step];
            let selected = self.panel.synth[row].edit as usize == step;
            let label = if note.rest {
                "-"
            } else {
                NOTES[usize::from(note.note.min(12))]
            };
            let rect = rack.rect(224.0 + step as f32 * 38.0, y + top, 34.0, height);
            let response = button(ui, rack, rect, (row, "tb-step", step), label, selected);
            if step >= length {
                ui.painter()
                    .rect_filled(rect, 3.0 * rack.scale, Color32::from_black_alpha(155));
            }
            if self.panel.playing_step303[row] == Some(step) {
                ui.painter().rect_filled(
                    rack.rect(225.0 + step as f32 * 38.0, y + top - 6.0, 32.0, 2.0),
                    0.0,
                    ACID,
                );
            }
            if note.accent {
                ui.painter().circle_filled(
                    rect.right_top() + Vec2::new(-4.0, 4.0) * rack.scale,
                    1.7 * rack.scale,
                    if selected { Color32::BLACK } else { ACID },
                );
            }
            if note.slide {
                ui.painter().line_segment(
                    [
                        rect.left_bottom() + Vec2::new(5.0, -3.0) * rack.scale,
                        rect.right_bottom() + Vec2::new(-5.0, -3.0) * rack.scale,
                    ],
                    Stroke::new(rack.scale, DIM),
                );
            }
            if response.clicked() || response.secondary_clicked() {
                self.panel.synth[row].edit = step as u8;
                self.panel.focus = row;
            }
            if response.double_clicked() {
                self.panel
                    .press(&format!("tb303_{}.note_pause", row + 1), 0.0);
            }
            response.context_menu(|ui| {
                ui.label(format!("STEP {:02}", step + 1));
                let mut pitch = note.note.min(12);
                if ui
                    .add(egui::Slider::new(&mut pitch, 0..=12).text("Note"))
                    .changed()
                {
                    self.panel.synth[row].edit = step as u8;
                    self.panel
                        .press(&format!("tb303_{}.key{pitch}", row + 1), 0.0);
                }
                for (name, label, on) in [
                    ("note_pause", "Rest", note.rest),
                    ("accent", "Accent", note.accent),
                    ("slide", "Slide", note.slide),
                    ("up", "Octave up", note.up),
                    ("down", "Octave down", note.down),
                ] {
                    let mut value = on;
                    if ui.checkbox(&mut value, label).changed() {
                        self.panel.synth[row].edit = step as u8;
                        self.panel.press(&format!("tb303_{}.{name}", row + 1), 0.0);
                    }
                }
            });
        }
    }

    fn rack_tr(&mut self, ui: &mut Ui, rack: Rack, row: usize, y: f32) {
        let names = if row == 2 {
            [
                "AC", "BD", "SD", "LT", "MT", "HT", "RS", "CP", "CB", "CY", "OH", "CH",
            ]
        } else {
            [
                "AC", "BD", "SD", "LT", "MT", "HT", "RS", "CP", "CH", "OH", "CC", "RC",
            ]
        };
        let [(voice_top, voice_height), (step_top, step_height)] = rack.drum_strips();
        let voices = if row == 2 { &VOICES_808 } else { &VOICES_909 };
        let most = voices.iter().map(|v| v.len()).max().unwrap_or(1);
        for (i, name) in names.into_iter().enumerate() {
            let section = if row == 2 { "tr808" } else { "tr909" };
            let x = 224.0 + i as f32 * 50.0;
            // Subtle vertical voice groups make unequal parameter counts intentional and
            // leave nonexistent controls blank rather than inventing silent knobs.
            ui.painter().rect_filled(
                rack.rect(x, y + 33.0, 46.0, rack.column),
                3.0 * rack.scale,
                Color32::from_rgb(25, 28, 28),
            );
            for (parameter, &(id, label)) in voices[i].iter().enumerate() {
                self.rack_knob(
                    ui,
                    rack,
                    &format!("{section}.{id}"),
                    label,
                    rack.drum_knob(x, y, parameter, most),
                );
            }
            if row == 2 && (3..=7).contains(&i) {
                let id = format!("tr808.slot{i}_switch");
                let original = self.panel.switch_position(&id) != 0;
                let label = match (i, original) {
                    (3..=5, true) => "TOM",
                    (3..=5, false) => "CONGA",
                    (6, true) => "RIM",
                    (6, false) => "CLAVE",
                    (_, true) => "CLAP",
                    (_, false) => "MARACA",
                };
                if button(
                    ui,
                    rack,
                    rack.rect(x + 2.0, y + 9.0 + rack.column, 42.0, 18.0),
                    &id,
                    label,
                    original,
                )
                .clicked()
                {
                    self.panel.set_switch(&id, u8::from(!original));
                }
            }
            if row == 3 && i == 0 {
                let on = self.panel.toggle_on("tr909.flam_button");
                if button(
                    ui,
                    rack,
                    rack.rect(x + 2.0, y + 9.0 + rack.column, 42.0, 18.0),
                    "tr909.flam_button",
                    "FLAM",
                    on,
                )
                .clicked()
                {
                    self.panel.press("tr909.flam_button", 0.0);
                }
            }
            let selected = if row == 2 {
                self.panel.inst808
            } else {
                self.panel.inst909
            };
            if button(
                ui,
                rack,
                rack.rect(224.0 + i as f32 * 50.0, y + voice_top, 46.0, voice_height),
                (row, "instrument", i),
                name,
                selected == i,
            )
            .clicked()
            {
                self.panel.select_instrument(row == 2, i);
                self.panel.focus = row;
            }
        }
        let length = usize::from(self.panel.rows[row].len[self.panel.rows[row].pattern as usize]);
        for step in 0..16 {
            let value = if row == 2 {
                u8::from(self.panel.steps808[self.panel.inst808][step])
            } else {
                self.panel.steps909[self.panel.inst909][step]
            };
            let rect = rack.rect(224.0 + step as f32 * 38.0, y + step_top, 34.0, step_height);
            let response = button(
                ui,
                rack,
                rect,
                (row, "drum-step", step),
                &(step + 1).to_string(),
                value > 0,
            );
            let head = if row == 2 {
                self.panel.playing_step808
            } else {
                self.panel.playing_step909
            };
            if head == Some(step) {
                ui.painter().rect_stroke(
                    rect.expand(2.0 * rack.scale),
                    3.0 * rack.scale,
                    Stroke::new(rack.scale, ACID),
                    egui::StrokeKind::Inside,
                );
            }
            if step >= length {
                ui.painter()
                    .rect_filled(rect, 3.0 * rack.scale, Color32::from_black_alpha(155));
            }
            if response.clicked() {
                self.panel.focus = row;
                if row == 2 {
                    self.panel.set_step808(step, value == 0);
                } else {
                    let next = self.panel.step909_new_value(
                        step,
                        crate::behavior::Mods {
                            ctrl: ui.input(|i| i.modifiers.ctrl),
                            alt: ui.input(|i| i.modifiers.alt),
                        },
                    );
                    self.panel.set_step909(step, next);
                }
            }
        }
    }

    fn rack_mixer(&mut self, ui: &mut Ui, rack: Rack, row: usize, y: f32) {
        ui.painter().line_segment(
            [
                rack.rect(846.0, y + 10.0, 0.0, 0.0).min,
                rack.rect(846.0, y + ROWS[row].1 - 10.0, 0.0, 0.0).min,
            ],
            Stroke::new(rack.scale, BORDER),
        );
        let mixer = format!("mixer{}", row + 1);
        rack.text(ui, 859.0, y + 19.0, 10.0, "MIX", DIM);
        let mute = self.panel.toggle_on(&format!("{mixer}.mute"));
        if machine_power_button(
            ui,
            rack.rect(991.0, y + 9.0, 42.0, 19.0),
            rack.scale,
            (row, "mute"),
            mute,
        )
        .clicked()
        {
            self.panel.press(&format!("{mixer}.mute"), 0.0);
        }
        self.rack_fader(
            ui,
            rack,
            &format!("{mixer}.level"),
            rack.rect(862.0, y + 36.0, 12.0, 43.0),
            true,
        );
        self.rack_knob(
            ui,
            rack,
            &format!("{mixer}.pan"),
            "PAN",
            rack.rect(912.0, y + 33.0, 32.0, 47.0),
        );
        self.rack_knob(
            ui,
            rack,
            &format!("{mixer}.delay"),
            "DELAY",
            rack.rect(974.0, y + 33.0, 32.0, 47.0),
        );
        let meter = self
            .panel
            .meters
            .get(&format!("{mixer}.meter"))
            .copied()
            .unwrap_or(0);
        for level in 0..10 {
            ui.painter().rect_filled(
                rack.rect(888.0, y + 74.0 - level as f32 * 4.0, 5.0, 2.0),
                0.0,
                if level < meter { ACID } else { BORDER },
            );
        }
        for (i, name) in ["DIST", "PCF", "COMP", "REV"].into_iter().enumerate() {
            let id = format!("{mixer}.{}", name.to_ascii_lowercase());
            let on = if i == 3 {
                self.studio.settings.sends[row] > 0.0
            } else {
                self.panel.toggle_on(&id)
            };
            if button(
                ui,
                rack,
                rack.rect(858.0 + i as f32 * 44.0, y + 89.0, 41.0, 21.0),
                (row, "route", i),
                name,
                on,
            )
            .clicked()
            {
                if i == 3 {
                    self.studio.settings.sends[row] = if on { 0.0 } else { 0.3 };
                    self.studio.changed();
                    self.doc.modified = true;
                } else {
                    self.panel.press(&id, 0.0);
                }
            }
        }
    }

    fn rack_knob(&mut self, ui: &mut Ui, rack: Rack, id: &str, label: &str, rect: Rect) {
        let response = ui.interact(rect, egui::Id::unique(("graphite-knob", id)), Sense::drag());
        let mut value = self.panel.knob(id);
        if response.dragged() {
            self.panel.held = Some(id.to_string());
            let delta =
                ui.input(|i| -i.pointer.delta().y * if i.modifiers.shift { 1.0 } else { 5.0 });
            value = (value + delta.round() as i32).clamp(0, 1000);
            self.panel.set_knob(id, value);
        }
        let r = rect.width() * 0.43;
        let center = Pos2::new(rect.center().x, rect.top() + rect.width() * 0.5);
        ui.painter()
            .circle_filled(center, r * 0.72, Color32::from_rgb(43, 47, 46));
        ui.painter()
            .circle_stroke(center, r * 0.72, Stroke::new(rack.scale, BORDER));
        let point = |a: f32, radius: f32| center + Vec2::new(a.sin(), -a.cos()) * radius;
        let start = -std::f32::consts::PI * 0.75;
        let sweep = std::f32::consts::PI * 1.5;
        let arc = |fraction: f32| {
            (0..=36)
                .map(|n| point(start + sweep * fraction * n as f32 / 36.0, r))
                .collect()
        };
        ui.painter().add(egui::Shape::line(
            arc(1.0),
            Stroke::new(1.7 * rack.scale, BORDER),
        ));
        ui.painter().add(egui::Shape::line(
            arc(value as f32 / 1000.0),
            Stroke::new(1.7 * rack.scale, ACID),
        ));
        let angle = start + sweep * value as f32 / 1000.0;
        ui.painter().line_segment(
            [point(angle, r * 0.25), point(angle, r * 0.60)],
            Stroke::new(2.0 * rack.scale, INK),
        );
        if !label.is_empty() {
            ui.painter().text(
                Pos2::new(rect.center().x, rect.bottom() - 3.0 * rack.scale),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(10.5 * rack.scale),
                DIM,
            );
        }
        response.on_hover_text(format!(
            "{id}: {value} / 1000\nDrag vertically; Shift for fine control."
        ));
    }

    fn rack_fader(&mut self, ui: &mut Ui, rack: Rack, id: &str, rect: Rect, vertical: bool) {
        let response = ui.interact(
            rect.expand(5.0 * rack.scale),
            egui::Id::unique(("graphite-fader", id)),
            Sense::click_and_drag(),
        );
        if (response.dragged() || response.clicked())
            && let Some(pos) = response.interact_pointer_pos()
        {
            let fraction = if vertical {
                (rect.bottom() - pos.y) / rect.height()
            } else {
                (pos.x - rect.left()) / rect.width()
            };
            self.panel.held = Some(id.to_string());
            self.panel
                .set_fader(id, (fraction.clamp(0.0, 1.0) * 999.0).round() as i32);
        }
        ui.painter()
            .rect_filled(rect, 3.0 * rack.scale, Color32::from_rgb(13, 16, 15));
        let fraction = self.panel.fader(id) as f32 / 999.0;
        let position = if vertical {
            egui::pos2(rect.center().x, rect.bottom() - rect.height() * fraction)
        } else {
            egui::pos2(rect.left() + rect.width() * fraction, rect.center().y)
        };
        let size = if vertical {
            Vec2::new(22.0, 7.0)
        } else {
            Vec2::new(7.0, 20.0)
        } * rack.scale;
        ui.painter()
            .rect_filled(Rect::from_center_size(position, size), rack.scale, INK);
        response.on_hover_text(format!("{id}: {:.0}%", fraction * 100.0));
    }

    fn rack_advanced(&mut self, ui: &mut Ui) {
        let id = egui::Id::unique("graphite-edit");
        let Some(row) = ui.ctx().data(|d| d.get_temp::<Option<usize>>(id)).flatten() else {
            return;
        };
        let title = if row < 4 {
            format!("{} / Detailed editor", MACHINES[row])
        } else {
            "Transport / Detailed editor".into()
        };
        let mut open = true;
        let section = if row < 2 {
            format!("tb303_{}", row + 1)
        } else if row == 2 {
            "tr808".into()
        } else if row == 3 {
            "tr909".into()
        } else {
            "transport".into()
        };
        egui::Window::new(title)
            .open(&mut open)
            .default_width(520.0)
            .vscroll(true)
            .show(ui.ctx(), |ui| {
                ui.label("All original controls, connected to the same MIDI assignments.");
                for c in layout::controls().into_iter().filter(|c| {
                    c.section == section
                        || (row < 4
                            && (c.section == format!("pattern{}", row + 1)
                                || c.section == format!("mixer{}", row + 1)))
                }) {
                    let label = c.name().replace('_', " ");
                    match c.kind.as_str() {
                        "knob" => {
                            let mut v = self.panel.knob(&c.id);
                            if ui
                                .add(egui::Slider::new(&mut v, 0..=1000).text(label))
                                .changed()
                            {
                                self.panel.set_knob(&c.id, v);
                            }
                        }
                        "fader" => {
                            let mut v = self.panel.fader(&c.id);
                            if ui
                                .add(egui::Slider::new(&mut v, 0..=999).text(label))
                                .changed()
                            {
                                self.panel.set_fader(&c.id, v);
                            }
                        }
                        "toggle" | "radio" => {
                            let mut on = self.panel.toggle_on(&c.id);
                            if ui.checkbox(&mut on, label).changed() {
                                self.panel.press(&c.id, 0.0);
                            }
                        }
                        "hswitch" | "vswitch" => {
                            let mut v = self.panel.switch_position(&c.id);
                            ui.horizontal(|ui| {
                                ui.label(label);
                                for value in 0..=1 {
                                    if ui
                                        .selectable_value(&mut v, value, value.to_string())
                                        .changed()
                                    {
                                        self.panel.set_switch(&c.id, value);
                                    }
                                }
                            });
                        }
                        "trigger" => {
                            if ui.button(label).clicked() {
                                self.panel.press(&c.id, 0.0);
                            }
                        }
                        "repeat" => {
                            if ui.button(label).clicked() {
                                self.panel.arrow(&c.id);
                            }
                        }
                        "display" => {
                            ui.label(format!(
                                "{label}: {}",
                                self.panel.display(&c.id).unwrap_or(0)
                            ));
                        }
                        _ => {}
                    }
                }
            });
        if !open {
            ui.ctx().data_mut(|d| d.insert_temp(id, None::<usize>));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Panel;

    #[test]
    fn native_arp_buttons_apply_each_tbs_settings_without_opening_the_editor() {
        for row in 0..2 {
            let ctx = egui::Context::default();
            let mut app = App::new(Panel::new(), None);
            app.arpeggiator.options[row].root = if row == 0 { 0 } else { 9 };
            app.arpeggiator.options[row].length = 7;
            app.panel.press(&format!("pattern{}.bankD", row + 1), 0.0);
            app.panel
                .press(&format!("pattern{}.pattern8", row + 1), 0.0);
            let before = [app.panel.pattern_bytes(0), app.panel.pattern_bytes(1)];
            let expected = app.arpeggiator_preview(row).unwrap().bytes;
            let selected = app.panel.rows[row].pattern;
            let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(WIDTH, HEIGHT));
            let position = Rack::fit(screen)
                .rect(685.0, ROWS[row].0 + 9.0, 49.0, 19.0)
                .center();
            for pressed in [None, Some(true), Some(false)] {
                let events = pressed.map_or_else(Vec::new, |pressed| {
                    vec![
                        egui::Event::PointerMoved(position),
                        egui::Event::PointerButton {
                            pos: position,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::default(),
                        },
                    ]
                });
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(screen),
                        events,
                        ..Default::default()
                    },
                    |ui| {
                        app.graphite_rack(ui, screen);
                    },
                );
                output.textures_delta.clear();
            }
            assert_eq!(app.panel.pattern_bytes(row), expected);
            assert_eq!(app.panel.pattern_bytes(1 - row), before[1 - row]);
            assert_eq!(app.panel.rows[row].pattern, selected);
            assert_eq!(app.arpeggiator.open, [false, false]);
            assert!(app.doc.modified);
            assert!(app.undo_arpeggiator(row));
            assert_eq!(app.panel.pattern_bytes(row), before[row]);
        }
    }

    #[test]
    fn every_real_drum_parameter_is_directly_available_with_no_invented_controls() {
        use std::collections::BTreeSet;
        for (section, voices) in [("tr808", VOICES_808), ("tr909", VOICES_909)] {
            let actual: BTreeSet<_> = layout::controls()
                .into_iter()
                .filter(|c| c.section == section && c.kind == "knob")
                .map(|c| c.id)
                .collect();
            let exposed: BTreeSet<_> = voices
                .iter()
                .flat_map(|voice| voice.iter())
                .map(|(name, _)| format!("{section}.{name}"))
                .collect();
            assert_eq!(
                exposed, actual,
                "The {section} face must expose its real voice controls"
            );
        }
    }

    #[test]
    fn drum_attack_decay_and_snappy_are_directly_draggable_on_the_rack() {
        for (id, row, instrument, parameter) in [
            ("tr808.bd_decay", 2, 1, 2),
            ("tr808.sd_snappy", 2, 2, 2),
            ("tr909.bd_attack", 3, 1, 2),
            ("tr909.sd_snappy", 3, 2, 3),
        ] {
            let ctx = egui::Context::default();
            let mut app = App::new(Panel::new(), None);
            let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(WIDTH, HEIGHT));
            let rack = Rack::fit(screen);
            let pos = rack
                .rect(
                    236.0 + instrument as f32 * 50.0,
                    ROWS[row].0 + 35.0 + parameter as f32 * 40.0,
                    22.0,
                    40.0,
                )
                .center();
            let before = app.panel.knob(id);
            let moved = pos - Vec2::new(0.0, 20.0);
            for events in [
                vec![],
                vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed: true,
                        modifiers: egui::Modifiers::default(),
                    },
                ],
                vec![egui::Event::PointerMoved(moved)],
                vec![egui::Event::PointerButton {
                    pos: moved,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::default(),
                }],
            ] {
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(screen),
                        events,
                        ..Default::default()
                    },
                    |ui| {
                        app.graphite_rack(ui, screen);
                    },
                );
                output.textures_delta.clear();
            }
            assert!(
                app.panel.knob(id) > before,
                "{id} must be editable without opening EDIT"
            );
            assert!(app.panel.events.iter().any(|event|
                matches!(event, crate::model::Event::Set { id: changed, .. } if changed == id)));
        }
    }

    #[test]
    fn native_rack_does_not_push_the_menu_to_the_bottom() {
        let ctx = egui::Context::default();
        egui_extras::install_image_loaders(&ctx);
        let mut app = App::new(Panel::new(), None);
        app.studio.modern = true;
        app.menu = true;
        let mut menu_bottom = 0.0;
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(WIDTH, HEIGHT))),
                ..Default::default()
            },
            |ui| {
                app.show(ui);
                menu_bottom = ui.cursor().top();
            },
        );
        assert!(
            menu_bottom < 70.0,
            "The menu must remain at the top of its parent UI"
        );
        output.textures_delta.clear();
    }

    /// Three frames of `App::show` in a window of `size`: none, a press and a release at `at`.
    fn tap(app: &mut App, size: Vec2, at: Pos2) {
        let ctx = egui::Context::default();
        egui_extras::install_image_loaders(&ctx);
        for pressed in [None, Some(true), Some(false)] {
            let events = pressed.map_or_else(Vec::new, |pressed| {
                vec![
                    egui::Event::PointerMoved(at),
                    egui::Event::PointerButton {
                        pos: at,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::default(),
                    },
                ]
            });
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                    events,
                    ..Default::default()
                },
                |ui| app.show(ui),
            );
            output.textures_delta.clear();
        }
    }

    #[test]
    fn touch_pages_give_steps_a_44_point_target_on_an_ipad_pro_or_air() {
        // landscape, in points, below the menu bar: the whole screen of an iPad Pro 11" and 13",
        // the 11" from its home screen (status bar and home indicator out), an iPad Air 11"
        for (w, h) in [
            (1210.0, 834.0),
            (1376.0, 1032.0),
            (1210.0, 790.0),
            (1180.0, 820.0),
        ] {
            let avail = Rect::from_min_max(Pos2::new(0.0, 22.0), Pos2::new(w, h));
            let layout = TouchLayout::new(avail);
            let transport = layout.transport.rect(14.0, 10.0, 1252.0, 60.0);
            assert!(avail.contains_rect(transport));
            assert!(transport.bottom() < layout.page.top());
            for tranche in layout.rail {
                assert!(avail.contains_rect(tranche));
                assert!(tranche.top() > layout.page.bottom());
            }
            let (basses, ys) = touch_basses(layout.page);
            let drums = touch_drums(layout.page);
            assert!(ys[1] > ys[0]);
            for (row, rack, y) in [
                (0, basses, ys[0]),
                (1, basses, ys[1]),
                (2, drums, 0.0),
                (3, drums, 0.0),
            ] {
                let card = rack.rect(14.0, y, 832.0, rack.row_height(row));
                let page = layout.page.expand(0.01);
                assert!(page.contains_rect(card), "{w}x{h} row {row}");
                let (top, height) = if row < 2 {
                    rack.tb_steps()
                } else {
                    rack.drum_strips()[1]
                };
                let step = rack.rect(224.0, y + top, 34.0, height);
                assert!(step.height() >= TOUCH_STEP - 0.01, "{w}x{h} row {row}");
                assert!(step.width() >= 44.0, "{w}x{h} row {row}: {step:?}");
                assert!(card.contains_rect(step));
                if row >= 2 {
                    // alone on its page, a drum machine fills it, with knobs of 44 points
                    assert!((card.bottom() - layout.page.bottom()).abs() < 0.01);
                    let most = if row == 2 { 3 } else { 4 };
                    let switch = rack.rect(226.0, y + 9.0 + rack.column, 42.0, 18.0);
                    for n in 0..most {
                        let knob = rack.drum_knob(224.0, y, n, most);
                        assert!(knob.width() >= 44.0, "{w}x{h} row {row}: {knob:?}");
                        assert!(knob.bottom() <= switch.top(), "{w}x{h} row {row}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_desktop_drum_rows_keep_their_geometry() {
        let rack = Rack::fit(Rect::from_min_size(Pos2::ZERO, Vec2::new(WIDTH, HEIGHT)));
        assert_eq!(rack.drum_strips(), [(202.0, 18.0), (226.0, 19.0)]);
        assert_eq!(rack.row_height(2), 250.0);
        assert_eq!(
            rack.drum_knob(224.0, 440.0, 2, 4),
            rack.rect(236.0, 555.0, 22.0, 40.0)
        );
    }

    #[test]
    fn the_touch_rail_turns_the_pages_and_a_touch_step_toggles() {
        let size = Vec2::new(1210.0, 834.0);
        let mut app = App::new(Panel::new(), None);
        app.studio.modern = true;
        app.touch_page = Some(0);
        let layout = TouchLayout::new(Rect::from_min_size(Pos2::ZERO, size));
        // the tranches' names, away from their faders and ON buttons
        tap(
            &mut app,
            size,
            layout.rail[2].left_top() + Vec2::new(30.0, 14.0),
        );
        assert_eq!(app.touch_page, Some(1));
        assert_eq!(app.panel.focus, 2);
        let rack = touch_drums(layout.page);
        let (top, height) = rack.drum_strips()[1];
        let first = rack.rect(224.0, top, 34.0, height).center();
        let voice = app.panel.inst808;
        assert!(!app.panel.steps808[voice][0]);
        tap(&mut app, size, first);
        assert!(app.panel.steps808[voice][0]);
        for (tranche, page) in [(3, 2), (5, 4), (4, 3), (0, 0)] {
            tap(
                &mut app,
                size,
                layout.rail[tranche].left_top() + Vec2::new(30.0, 14.0),
            );
            assert_eq!(app.touch_page, Some(page));
        }
    }

    #[test]
    fn master_compressor_is_visible_and_clickable_in_the_native_rack() {
        let ctx = egui::Context::default();
        egui_extras::install_image_loaders(&ctx);
        let mut app = App::new(Panel::new(), None);
        app.studio.modern = true;
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(WIDTH, HEIGHT));
        let position = Rack::fit(rect).rect(1140.0, 25.0, 104.0, 29.0).center();
        assert!(!app.panel.toggle_on("master.comp"));
        for pressed in [None, Some(true), Some(false)] {
            let events = pressed.map_or_else(Vec::new, |pressed| {
                vec![
                    egui::Event::PointerMoved(position),
                    egui::Event::PointerButton {
                        pos: position,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::default(),
                    },
                ]
            });
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(rect),
                    events,
                    ..Default::default()
                },
                |ui| app.show(ui),
            );
            output.textures_delta.clear();
        }
        assert!(app.panel.toggle_on("master.comp"));
        for area in sidechain_areas(rect) {
            assert!(rect.contains_rect(area));
            assert!(area.left() > rect.center().x);
        }
    }
}
