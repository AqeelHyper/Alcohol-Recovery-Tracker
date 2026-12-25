//! The screens.

use std::cell::Cell;
use std::time::Duration;

use chrono::{Datelike, NaiveDate, NaiveDateTime, NaiveTime};
use eframe::egui::{
    self, Align, CentralPanel, Color32, CornerRadius, FontId, Frame, Layout, Margin, Panel, Rect,
    RichText, ScrollArea, Stroke, TextEdit, Ui, vec2,
};

use crate::body::{PART_COUNT, PARTS};
use crate::figure::{self, Figure};
use crate::recovery::{self, Drink, Impact, Recovery};
use crate::storage::{Loaded, SaveData, Store};
use crate::theme::{self, GROUND, Grid, LIVING, SETBACK, SHEET, TEXT, muted, part_grid, strong};
use crate::units::{UnitSystem, format_amount, parse_amount};

pub const TITLE: &str = "Alcohol Recovery Tracker";

/// How often an open window works the percentages out again.
const REFRESH: Duration = Duration::from_secs(30);
/// Below this width the figure moves above the words.
const SIDE_BY_SIDE_WIDTH: f32 = 860.0;
const DATE_FORMAT: &str = "%Y-%m-%d";
const TIME_FORMAT: &str = "%H:%M";

const SAFETY: &str = "If you drink heavily every day, stopping suddenly can be dangerous. Talk to a \
    doctor before you stop. Get emergency help for seizures, severe confusion or hallucinations.";

pub type Clock = Box<dyn Fn() -> NaiveDateTime>;

pub struct App {
    store: Option<Store>,
    clock: Clock,
    phase: Phase,
    screen: Screen,
    notice: Option<Notice>,
    figure: Figure,
    /// The part being read about.
    selected: usize,
    /// What the figure shows instead of today, while a drink is being entered.
    preview: Option<(Impact, f64)>,
    side_by_side: bool,
    setup: Setup,
    form: DrinkForm,
    start_text: String,
}

enum Phase {
    /// The save file may exist but cannot be used. Nothing may be saved.
    Blocked(String),
    Setup,
    Tracking(SaveData),
}

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Body,
    Log,
    History,
    Settings,
}

impl Screen {
    const ALL: [(Self, &'static str); 4] = [
        (Self::Body, "Body"),
        (Self::Log, "Log a drink"),
        (Self::History, "History"),
        (Self::Settings, "Settings"),
    ];
}

struct Notice {
    text: String,
    is_error: bool,
    /// A deleted drink that can still be put back.
    undo: Option<Drink>,
}

impl Notice {
    fn info(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            is_error: false,
            undo: None,
        }
    }

    fn error(text: impl Into<String>) -> Self {
        Self {
            is_error: true,
            ..Self::info(text)
        }
    }
}

struct Setup {
    start: String,
    units: UnitSystem,
}

#[derive(Default)]
struct DrinkForm {
    amount: String,
    date: String,
    time: String,
    /// Until the date or time is edited, both follow the clock.
    backdated: bool,
    /// Show "enter an amount" only after someone tried to save.
    tried_to_save: bool,
}

impl DrinkForm {
    fn add_shot(&mut self) {
        let amount = self.amount.trim();
        if amount.is_empty() || amount == "0" {
            self.amount = "1".to_owned();
        } else if let Ok(amount) = parse_amount(amount) {
            self.amount = format_amount(amount + 1.0);
        }
    }

    fn when(&self, start: NaiveDate, now: NaiveDateTime) -> Result<NaiveDateTime, String> {
        if !self.backdated {
            return if now.date() < start {
                Err("Your start date is in the future. Change it in Settings.".to_owned())
            } else {
                Ok(now)
            };
        }
        let date = parse_date(&self.date)?;
        let time = NaiveTime::parse_from_str(self.time.trim(), TIME_FORMAT)
            .map_err(|_| "Write the time as HH:MM, such as 21:30.")?;
        let at = date.and_time(time);
        if at > now {
            Err("That time is in the future.".to_owned())
        } else if date < start {
            Err(format!(
                "That is before your start date, {}. You can change the start date in Settings.",
                start.format(DATE_FORMAT)
            ))
        } else {
            Ok(at)
        }
    }
}

impl App {
    pub fn new(ctx: &egui::Context, store: Option<Store>, clock: Clock) -> Self {
        theme::install(ctx);
        let today = clock().date();
        let mut app = Self {
            store,
            clock,
            phase: Phase::Setup,
            screen: Screen::Body,
            notice: None,
            figure: Figure::new(ctx),
            // A different part opens first each day.
            selected: day_number(today).rem_euclid(PART_COUNT as i64) as usize,
            preview: None,
            side_by_side: true,
            setup: Setup {
                start: today.format(DATE_FORMAT).to_string(),
                units: UnitSystem::default(),
            },
            form: DrinkForm::default(),
            start_text: String::new(),
        };
        app.load();
        app
    }

    fn load(&mut self) {
        let Some(store) = &self.store else {
            self.phase =
                Phase::Blocked("Your system has no folder where this app can save data.".into());
            return;
        };
        self.phase = match store.load() {
            Ok(Loaded::Ready(data)) => {
                self.start_text = data.start.format(DATE_FORMAT).to_string();
                Phase::Tracking(data)
            }
            Ok(Loaded::FirstRun) => Phase::Setup,
            Ok(Loaded::Damaged { backup }) => {
                self.notice = Some(Notice::error(format!(
                    "Your save file was damaged and could not be opened. It was kept at {}. \
                     You can start again below.",
                    backup.display()
                )));
                Phase::Setup
            }
            Err(error) => Phase::Blocked(format!(
                "Your save file could not be opened, so nothing has been changed.\n\n{}\n{error}",
                store.path().display()
            )),
        };
    }

    /// Saves first, and only then shows the new data. On failure the old data
    /// stays in place and the notice says so.
    fn commit(&mut self, data: SaveData) -> bool {
        let Some(store) = &self.store else {
            return false;
        };
        match store.save(&data) {
            Ok(()) => {
                self.start_text = data.start.format(DATE_FORMAT).to_string();
                self.phase = Phase::Tracking(data);
                true
            }
            Err(error) => {
                self.notice = Some(Notice::error(format!(
                    "Not saved. The file {} could not be written: {error}",
                    store.path().display()
                )));
                false
            }
        }
    }

    fn delete(&mut self, mut data: SaveData, id: u64) {
        let Some(index) = data.drinks.iter().position(|drink| drink.id == id) else {
            return;
        };
        let drink = data.drinks.remove(index);
        let text = format!("Deleted {}.", data.units.describe(drink.grams));
        if self.commit(data) {
            self.notice = Some(Notice {
                undo: Some(drink),
                ..Notice::info(text)
            });
        }
    }

    fn undo_delete(&mut self, mut drink: Drink) {
        let Phase::Tracking(data) = &self.phase else {
            return;
        };
        let mut data = data.clone();
        // Its number may have been given to a newer drink since.
        if data.drinks.iter().any(|other| other.id == drink.id) {
            drink.id = data.next_id();
        }
        let text = format!("Restored {}.", data.units.describe(drink.grams));
        data.drinks.push(drink);
        if self.commit(data) {
            self.notice = Some(Notice::info(text));
        }
    }

    fn change_start(&mut self, mut data: SaveData, today: NaiveDate) {
        let start = match parse_start(&self.start_text, today) {
            Ok(start) => start,
            Err(message) => {
                self.notice = Some(Notice::error(message));
                return;
            }
        };
        let hidden = data
            .drinks
            .iter()
            .filter(|drink| drink.at.date() < start)
            .count();
        if hidden > 0 {
            let entries = if hidden == 1 {
                "1 logged drink is".to_owned()
            } else {
                format!("{hidden} logged drinks are")
            };
            self.notice = Some(Notice::error(format!(
                "Start date not changed: {entries} older than {start}. Delete older drinks in \
                 History first, or pick an earlier date.",
                start = start.format(DATE_FORMAT)
            )));
            return;
        }
        data.start = start;
        if self.commit(data) {
            let text = format!("Start date changed to {}.", start.format(DATE_FORMAT));
            self.notice = Some(Notice::info(text));
        }
    }

    fn navigation(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            for (screen, name) in Screen::ALL {
                let current = self.screen == screen;
                let main = screen == Screen::Log;
                let button = match (main, current) {
                    (true, false) => egui::Button::new(strong(name, 16.0).color(GROUND)).fill(TEXT),
                    (true, true) => egui::Button::new(strong(name, 16.0))
                        .fill(GROUND)
                        .stroke(Stroke::new(1.5, TEXT)),
                    (false, true) => egui::Button::new(strong(name, 16.0))
                        .fill(theme::RAISED)
                        .stroke(Stroke::NONE),
                    (false, false) => egui::Button::new(muted(name))
                        .fill(Color32::TRANSPARENT)
                        .stroke(Stroke::NONE),
                };
                if ui.add(button.selected(current)).clicked() && !current {
                    self.screen = screen;
                    self.notice = None;
                }
            }
        });
    }

    fn notice(&mut self, ui: &mut Ui) {
        let Some(notice) = &self.notice else {
            return;
        };
        let (mut close, mut undo) = (false, false);
        let color = if notice.is_error { SETBACK } else { TEXT };
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            close = ui.button("Dismiss").clicked();
            undo = notice.undo.is_some() && ui.button("Undo").clicked();
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.add(egui::Label::new(RichText::new(&notice.text).color(color)).wrap());
            });
        });
        if undo {
            if let Some(drink) = self.notice.take().and_then(|notice| notice.undo) {
                self.undo_delete(drink);
            }
        } else if close {
            self.notice = None;
        }
    }

    fn setup_screen(&mut self, ui: &mut Ui, now: NaiveDateTime) {
        ui.heading("See how your body recovers from alcohol");
        ui.label(
            "Each part of your body heals at its own pace. Here, each one gets its colour back \
             as it recovers, and every drink takes some away.",
        );
        ui.add_space(6.0);
        safety_note(ui);
        ui.add_space(10.0);

        let label = ui.label(strong("When did your recovery start?", 16.0));
        text_box(ui, &mut self.setup.start, 140.0).labelled_by(label.id);
        ui.label(muted(
            "Year-month-day. Every body part starts at 0% on this date.",
        ));
        ui.add_space(10.0);
        ui.label(strong("How do you count alcohol?", 16.0));
        unit_choice(ui, &mut self.setup.units);
        ui.add_space(12.0);

        let start = parse_start(&self.setup.start, now.date());
        if let Err(message) = &start {
            ui.label(RichText::new(message).color(SETBACK));
        }
        if theme::primary_button(ui, "Start tracking").clicked()
            && let Ok(start) = start
        {
            let data = SaveData {
                start,
                units: self.setup.units,
                drinks: Vec::new(),
            };
            if self.commit(data) {
                self.notice = None;
                self.screen = Screen::Body;
            }
        }
    }

    /// The part to read about today, one at a time.
    fn body_screen(&mut self, ui: &mut Ui, data: &SaveData, now: NaiveDateTime) {
        let recovery = recovery::replay(start_time(data), &data.drinks, now).now;
        let index = self.selected;
        let (part, progress) = (&PARTS[index], recovery.0[index]);
        let read = part.read_for(day_number(now.date()));
        let chosen = Cell::new(index);
        with_footer(
            ui,
            self.side_by_side,
            |ui| {
                ui.label(
                    RichText::new(part.name)
                        .font(FontId::new(42.0, theme::reading()))
                        .color(TEXT),
                );
                ui.label(
                    strong(format!("{} recovered", percent(progress)), 18.0).color(LIVING[index]),
                );
                ui.label(muted(part.stage(progress)));
                ui.add_space(18.0);
                ui.label(
                    RichText::new(read.text)
                        .font(FontId::new(22.0, theme::reading()))
                        .line_height(Some(33.0))
                        .color(TEXT),
                );
                ui.hyperlink_to(RichText::new(read.source.name).size(14.5), read.source.url);
                ui.add_space(12.0);
                let next = (index + 1) % PART_COUNT;
                if ui
                    .button(format!("Next read: {}", PARTS[next].name))
                    .clicked()
                {
                    chosen.set(next);
                }
            },
            |ui| {
                if let Some(index) = part_grid(ui, &recovery, Grid::Choose(index)) {
                    chosen.set(index);
                }
            },
        );
        self.selected = chosen.get();
    }

    fn log_screen(&mut self, ui: &mut Ui, data: &SaveData, now: NaiveDateTime) {
        if !self.form.backdated {
            self.form.date = now.format(DATE_FORMAT).to_string();
            self.form.time = now.format(TIME_FORMAT).to_string();
        }
        let start = start_time(data);
        let shown = self.preview;
        let side_by_side = self.side_by_side;
        let mut drink = None;
        with_footer(
            ui,
            side_by_side,
            |ui| drink = self.drink_form(ui, data, now),
            |ui| {
                if let Some((impact, grams)) = shown {
                    let amount = data.units.describe(grams);
                    ui.label(strong(format!("What {amount} would change today"), 17.0));
                    let compare = Grid::Compare(&impact.before, change_text);
                    part_grid(ui, &impact.after, compare);
                } else {
                    ui.label(strong("Your recovery today", 17.0));
                    let today = recovery::replay(start, &data.drinks, now).now;
                    part_grid(ui, &today, Grid::Show);
                }
            },
        );
        let preview = drink.map(|drink| {
            let grams = drink.grams;
            (recovery::preview(start, &data.drinks, drink, now), grams)
        });
        if self.preview != preview {
            self.preview = preview;
            // The figure and the grid may already be drawn for this frame.
            ui.ctx().request_repaint();
        }
    }

    /// Returns the drink described by the form, if it is complete.
    fn drink_form(&mut self, ui: &mut Ui, data: &SaveData, now: NaiveDateTime) -> Option<Drink> {
        let form = &mut self.form;
        ui.heading("How much did you drink?");
        ui.add_space(4.0);
        let label = ui.label(match data.units {
            UnitSystem::Uk => "Units",
            UnitSystem::Us => "US standard drinks",
        });
        ui.horizontal(|ui| {
            ui.add(
                TextEdit::singleline(&mut form.amount)
                    .font(FontId::new(40.0, theme::semibold()))
                    .margin(Margin::symmetric(18, 8))
                    .desired_width(110.0),
            )
            .labelled_by(label.id);
            let shot = egui::Button::new(strong("+1 shot", 19.0))
                .corner_radius(CornerRadius::same(32))
                .min_size(vec2(124.0, 64.0));
            if ui.add(shot).clicked() {
                form.add_shot();
            }
            if !form.amount.is_empty() && ui.button("Clear").clicked() {
                form.amount.clear();
                form.tried_to_save = false;
            }
        });
        ui.label(muted(format!(
            "One shot counts as {}.",
            data.units.describe(data.units.to_grams(1.0))
        )));

        let amount = parse_amount(&form.amount);
        if let Err(message) = &amount
            && (form.tried_to_save || !form.amount.trim().is_empty())
        {
            ui.label(RichText::new(message).color(SETBACK));
        }

        ui.add_space(12.0);
        ui.horizontal(|ui| {
            let label = ui.label("Date");
            let date = text_box(ui, &mut form.date, 116.0).labelled_by(label.id);
            let label = ui.label("Time");
            let time = text_box(ui, &mut form.time, 70.0).labelled_by(label.id);
            if date.changed() || time.changed() {
                form.backdated = true;
            }
            if form.backdated && ui.button("Use now").clicked() {
                form.backdated = false;
            }
        });
        let when = form.when(data.start, now);
        if let Err(message) = &when {
            ui.label(RichText::new(message).color(SETBACK));
        }

        ui.add_space(12.0);
        let save = theme::primary_button(ui, "Save drink").clicked();
        let (Ok(amount), Ok(at)) = (amount, when) else {
            form.tried_to_save |= save;
            return None;
        };
        let drink = Drink {
            id: data.next_id(),
            at,
            grams: data.units.to_grams(amount),
        };
        if save {
            let mut data = data.clone();
            let text = format!("Saved {}.", data.units.describe(drink.grams));
            data.drinks.push(drink);
            if self.commit(data) {
                self.form = DrinkForm::default();
                self.notice = Some(Notice::info(text));
            }
            return None;
        }
        Some(drink)
    }

    fn history_screen(&mut self, ui: &mut Ui, data: &SaveData, now: NaiveDateTime) {
        ui.heading("History");
        if data.drinks.is_empty() {
            ui.label("Nothing logged yet. Each drink you log appears here with what it changed.");
            if ui.button("Log your first drink").clicked() {
                self.screen = Screen::Log;
            }
            return;
        }
        let timeline = recovery::replay(start_time(data), &data.drinks, now);
        let mut drinks: Vec<&Drink> = data.drinks.iter().collect();
        drinks.sort_by_key(|drink| std::cmp::Reverse((drink.at, drink.id)));

        let mut delete = None;
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.add_space(4.0);
            for drink in drinks {
                let impact = timeline
                    .impacts
                    .iter()
                    .find(|(id, _)| *id == drink.id)
                    .map(|(_, impact)| impact);
                let when = drink.at.format("%a %-d %b %Y, %H:%M").to_string();
                let amount = data.units.describe(drink.grams);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let button = ui.button("Delete");
                        button.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::Role::Button,
                                true,
                                format!("Delete {amount}, {when}"),
                            )
                        });
                        if button.clicked() {
                            delete = Some(drink.id);
                        }
                        ui.with_layout(Layout::top_down(Align::Min), |ui| {
                            ui.spacing_mut().item_spacing.y = 3.0;
                            ui.horizontal_wrapped(|ui| {
                                ui.label(strong(&amount, 18.0));
                                ui.label(muted(&when));
                            });
                            ui.label(impact.map_or_else(
                                || "Dated in the future, so it is not counted yet.".to_owned(),
                                impact_text,
                            ));
                        });
                    });
                });
                ui.add_space(4.0);
                ui.separator();
            }
        });
        if let Some(id) = delete {
            self.delete(data.clone(), id);
        }
    }

    fn settings_screen(&mut self, ui: &mut Ui, data: &SaveData, now: NaiveDateTime) {
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.heading("Settings");
            ui.label(strong("Units", 16.0));
            let mut units = data.units;
            unit_choice(ui, &mut units);
            ui.label(muted(
                "Changing this converts what you see. Your history stays the same.",
            ));
            if units != data.units {
                let mut data = data.clone();
                data.units = units;
                // The amount in the form was typed in the old units.
                if self.commit(data) {
                    self.form.amount.clear();
                    self.form.tried_to_save = false;
                }
            }

            ui.add_space(8.0);
            let label = ui.label(strong("Start date", 16.0));
            ui.horizontal(|ui| {
                text_box(ui, &mut self.start_text, 140.0).labelled_by(label.id);
                if ui.button("Change start date").clicked() {
                    self.change_start(data.clone(), now.date());
                }
            });

            ui.add_space(20.0);
            ui.heading("About");
            safety_note(ui);
            ui.label(
                "The percentages are estimates, not medical measurements. They cannot tell you \
                 whether you are healthy, and no amount shown here is a safe amount to drink.",
            );
            ui.label(
                "How fast each part recovers is our reading of published research, mostly on \
                 people who drank heavily. How much a drink sets each part back is our own design \
                 choice: there is no agreed medical figure for it.",
            );
            ui.label(
                "Everything stays on this computer. The app has no account and does not send your \
                 data anywhere. The file is not encrypted, so anyone who can use this computer \
                 account can read it.",
            );
            if let Some(store) = &self.store {
                ui.label(muted(format!("Saved at {}", store.path().display())));
            }
        });
    }
}

impl App {
    /// The figure beside the words, or above them in a narrow window.
    fn stage(
        &mut self,
        ui: &mut Ui,
        recovery: &Recovery,
        headline: Option<Headline>,
        words: impl FnOnce(&mut Self, &mut Ui),
    ) {
        let selected = (headline.is_some() && self.screen == Screen::Body).then_some(self.selected);
        let mut clicked = None;
        let width = ui.available_width();
        self.side_by_side = width >= SIDE_BY_SIDE_WIDTH;
        if self.side_by_side {
            let sheet = Frame::new()
                .fill(SHEET)
                .corner_radius(CornerRadius {
                    nw: 28,
                    ..CornerRadius::ZERO
                })
                .inner_margin(Margin {
                    left: 36,
                    right: 28,
                    top: 28,
                    bottom: 20,
                });
            Panel::right("sheet")
                .resizable(false)
                .exact_size((width * 0.45).clamp(420.0, 600.0))
                .show_separator_line(false)
                .frame(sheet)
                .show(ui, |ui| words(self, ui));
            CentralPanel::default().frame(Frame::new()).show(ui, |ui| {
                let space = ui.max_rect();
                clicked = self
                    .figure
                    .show(ui, space, recovery, headline.is_some(), selected);
                if let Some(headline) = headline {
                    // The space beside the head.
                    let corner = space.min + vec2(28.0, 12.0);
                    let area = Rect::from_min_size(corner, vec2(space.width() * 0.32, 200.0));
                    ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
                        headline.show(ui);
                    });
                }
            });
        } else {
            let sheet = Frame::new()
                .fill(SHEET)
                .inner_margin(Margin::symmetric(20, 20));
            let shows_figure =
                headline.is_some() && matches!(self.screen, Screen::Body | Screen::Log);
            if shows_figure || headline.is_none() {
                ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                    if let Some(headline) = headline {
                        Frame::new()
                            .inner_margin(Margin::symmetric(20, 4))
                            .show(ui, |ui| headline.show(ui));
                        let size = vec2(ui.available_width(), (width * 1.1).min(460.0));
                        let (space, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                        clicked = self.figure.show(ui, space, recovery, true, None);
                    }
                    sheet.show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        words(self, ui);
                    });
                });
            } else {
                CentralPanel::default()
                    .frame(sheet)
                    .show(ui, |ui| words(self, ui));
            }
        }
        if let Some(index) = clicked
            && selected.is_some() | !self.side_by_side
        {
            self.selected = index;
        }
    }

    fn tracking_screen(&mut self, ui: &mut Ui, data: &SaveData, now: NaiveDateTime) {
        if self.screen != Screen::Log {
            self.preview = None;
        }
        let today = recovery::replay(start_time(data), &data.drinks, now).now;
        let shown = self.preview.map_or(today, |(impact, _)| impact.after);
        let headline = Headline {
            today: today.overall(),
            shown: shown.overall(),
            since: since_text(data, now),
        };
        self.stage(ui, &shown, Some(headline), |app, ui| match app.screen {
            Screen::Body => app.body_screen(ui, data, now),
            Screen::Log => app.log_screen(ui, data, now),
            Screen::History => app.history_screen(ui, data, now),
            Screen::Settings => app.settings_screen(ui, data, now),
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        ui.ctx().request_repaint_after(REFRESH);
        let now = (self.clock)();
        let window = ui.max_rect();
        ui.painter().rect_filled(window, 0.0, GROUND);
        // Centred on the figure, which is on the left when there is room.
        let share = if window.width() >= SIDE_BY_SIDE_WIDTH {
            0.275
        } else {
            0.5
        };
        let center = window.min + window.size() * vec2(share, 0.5);
        figure::backlight(ui.painter(), center, window.height() * 0.75);

        let bar = Frame::new().inner_margin(Margin::symmetric(14, 12));
        if matches!(self.phase, Phase::Tracking(_)) {
            Panel::top("navigation")
                .frame(bar)
                .show_separator_line(false)
                .show(ui, |ui| self.navigation(ui));
        }
        if self.notice.is_some() {
            Panel::top("notice")
                .frame(bar.fill(SHEET).inner_margin(Margin::symmetric(28, 8)))
                .show_separator_line(false)
                .show(ui, |ui| self.notice(ui));
        }

        match &self.phase {
            Phase::Blocked(message) => {
                let message = message.clone();
                CentralPanel::default()
                    .frame(Frame::new().fill(GROUND).inner_margin(Margin::same(28)))
                    .show(ui, |ui| {
                        ui.heading("Your data can't be opened");
                        ui.label(message);
                        if theme::primary_button(ui, "Try again").clicked() {
                            self.load();
                        }
                    });
            }
            Phase::Setup => self.stage(ui, &Recovery::NONE, None, |app, ui| {
                if app.side_by_side {
                    ScrollArea::vertical()
                        .auto_shrink(false)
                        .show(ui, |ui| app.setup_screen(ui, now));
                } else {
                    app.setup_screen(ui, now);
                }
            }),
            Phase::Tracking(data) => {
                let data = data.clone();
                self.tracking_screen(ui, &data, now);
            }
        }
    }
}

/// The words beside the figure's head.
struct Headline {
    today: f64,
    /// Lower than today while a drink is being entered.
    shown: f64,
    since: String,
}

impl Headline {
    fn show(self, ui: &mut Ui) {
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.label(strong(percent(self.shown), 58.0));
        ui.label(strong("recovered overall", 17.0));
        if self.shown < self.today {
            let text = format!("Down from {}", percent(self.today));
            ui.label(strong(text, 16.0).color(SETBACK));
        } else {
            ui.label(muted(self.since));
        }
    }
}

/// Keeps the footer at the bottom when there is room. Otherwise it follows
/// the content, and both scroll.
fn with_footer(
    ui: &mut Ui,
    side_by_side: bool,
    content: impl FnOnce(&mut Ui),
    footer: impl FnOnce(&mut Ui),
) {
    if !side_by_side {
        content(ui);
        ui.add_space(24.0);
        footer(ui);
    } else if ui.available_height() < 560.0 {
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            content(ui);
            ui.add_space(24.0);
            footer(ui);
        });
    } else {
        Panel::bottom("footer")
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::new().inner_margin(Margin {
                top: 16,
                ..Margin::ZERO
            }))
            .show(ui, footer);
        CentralPanel::default().frame(Frame::new()).show(ui, |ui| {
            ScrollArea::vertical().auto_shrink(false).show(ui, content);
        });
    }
}

fn text_box(ui: &mut Ui, text: &mut String, width: f32) -> egui::Response {
    ui.add(
        TextEdit::singleline(text)
            .desired_width(width)
            .margin(Margin::symmetric(10, 8)),
    )
}

fn unit_choice(ui: &mut Ui, units: &mut UnitSystem) {
    for choice in UnitSystem::ALL {
        ui.radio_value(units, choice, choice.setting_label());
    }
}

fn safety_note(ui: &mut Ui) {
    Frame::new()
        .fill(theme::WARNING)
        .corner_radius(14)
        .inner_margin(Margin::symmetric(18, 14))
        .show(ui, |ui| {
            ui.label(RichText::new(SAFETY).color(TEXT));
        });
}

fn start_time(data: &SaveData) -> NaiveDateTime {
    data.start.and_time(NaiveTime::MIN)
}

fn parse_date(text: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(text.trim(), DATE_FORMAT)
        .ok()
        // Catches "26-01-05", which would otherwise mean the year 26.
        .filter(|date| date.year() >= 1900)
        .ok_or_else(|| "Write the date as year-month-day, such as 2026-01-31.".to_owned())
}

fn parse_start(text: &str, today: NaiveDate) -> Result<NaiveDate, String> {
    let start = parse_date(text)?;
    if start > today {
        Err("The start date can't be in the future.".to_owned())
    } else {
        Ok(start)
    }
}

/// Decides which read is shown.
fn day_number(date: NaiveDate) -> i64 {
    i64::from(date.num_days_from_ce())
}

fn since_text(data: &SaveData, now: NaiveDateTime) -> String {
    let start = start_time(data);
    let since = recovery::alcohol_free_since(start, &data.drinks, now);
    if since == start && now.date() == data.start {
        // Only the date is known, so counting hours would be a guess.
        "Today is your first day".to_owned()
    } else {
        alcohol_free_text(recovery::days_between(since, now))
    }
}

fn percent(value: f64) -> String {
    format!("{:.0}%", value * 100.0)
}

/// "62% to 53%", with a decimal when whole numbers would hide the change.
fn change_text(before: f64, after: f64) -> String {
    if percent(before) == percent(after) {
        format!("{:.1}% to {:.1}%", before * 100.0, after * 100.0)
    } else {
        format!("{} to {}", percent(before), percent(after))
    }
}

fn impact_text(impact: &Impact) -> String {
    let overall = change_text(impact.before.overall(), impact.after.overall());
    let loss = |index: usize| impact.before.0[index] - impact.after.0[index];
    let hardest = (0..PARTS.len())
        .max_by(|a, b| loss(*a).total_cmp(&loss(*b)))
        .unwrap_or(0);
    format!(
        "Overall {overall}. Hit hardest: {} {}",
        PARTS[hardest].name,
        change_text(impact.before.0[hardest], impact.after.0[hardest])
    )
}

fn alcohol_free_text(days: f64) -> String {
    let hours = (days * 24.0) as i64;
    match (days as i64, hours) {
        (0, 0) => "Less than an hour without alcohol".to_owned(),
        (0, 1) => "1 hour without alcohol".to_owned(),
        (0, hours) => format!("{hours} hours without alcohol"),
        (1, _) => "1 day without alcohol".to_owned(),
        (days, _) => format!("{days} days without alcohol"),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;
    use std::rc::Rc;

    use super::*;
    use egui::Role;
    use egui_kittest::{Harness, kittest::Queryable};

    type TestApp = Harness<'static, App>;

    fn noon(day: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 3, day)
            .unwrap()
            .and_hms_opt(12, 0, 0)
            .unwrap()
    }

    fn open_at(folder: &Path, clock: Clock, size: [f32; 2]) -> TestApp {
        let store = Store::in_folder(folder);
        let mut app = Harness::builder()
            .with_size(size)
            // Enough for the figure to finish changing colour.
            .with_max_steps(20)
            .build_eframe(move |context| App::new(&context.egui_ctx, Some(store), clock));
        app.run();
        app
    }

    fn open(folder: &Path) -> TestApp {
        open_at(folder, Box::new(|| noon(31)), [1080.0, 740.0])
    }

    /// Tracking since 1 March, with today being 31 March.
    fn tracking(folder: &Path) -> TestApp {
        let data = SaveData {
            start: noon(1).date(),
            units: UnitSystem::Uk,
            drinks: Vec::new(),
        };
        Store::in_folder(folder).save(&data).unwrap();
        open(folder)
    }

    fn click(app: &mut TestApp, button: &str) {
        app.get_by_role_and_label(Role::Button, button).click();
        app.run();
    }

    fn type_into(app: &mut TestApp, field: &str, text: &str) {
        app.get_by_role_and_label(Role::TextInput, field)
            .set_text_value_accesskit(text);
        app.run();
    }

    fn data(app: &TestApp) -> &SaveData {
        match &app.state().phase {
            Phase::Tracking(data) => data,
            _ => panic!("not tracking"),
        }
    }

    fn on_disk(folder: &Path) -> SaveData {
        match Store::in_folder(folder).load().unwrap() {
            Loaded::Ready(data) => data,
            other => panic!("unexpected {other:?}"),
        }
    }

    fn recovery_now(data: &SaveData) -> Recovery {
        recovery::replay(start_time(data), &data.drinks, noon(31)).now
    }

    fn log(app: &mut TestApp, amount: &str) {
        click(app, "Log a drink");
        type_into(app, "Units", amount);
        click(app, "Save drink");
    }

    #[test]
    fn first_launch_warns_and_starts_tracking() {
        let folder = tempfile::tempdir().unwrap();
        let mut app = open(folder.path());
        app.get_by_label(SAFETY);
        assert!(app.query_by_label("History").is_none());

        type_into(&mut app, "When did your recovery start?", "2026-04-01");
        app.get_by_label("The start date can't be in the future.");
        click(&mut app, "Start tracking");
        assert!(matches!(app.state().phase, Phase::Setup));

        type_into(&mut app, "When did your recovery start?", "2026-03-01");
        click(&mut app, "Start tracking");
        assert_eq!(on_disk(folder.path()).start, noon(1).date());
        app.get_by_label("30 days without alcohol");
        for part in &PARTS {
            app.get_by_label_contains(&format!("Show {}", part.name));
        }
    }

    #[test]
    fn shots_add_one_unit_each() {
        let folder = tempfile::tempdir().unwrap();
        let mut app = tracking(folder.path());
        click(&mut app, "Log a drink");
        for _ in 0..3 {
            click(&mut app, "+1 shot");
        }
        app.get_by_label("What 3 units would change today");
        assert!(data(&app).drinks.is_empty(), "nothing is saved yet");
        click(&mut app, "Save drink");
        app.get_by_label("Saved 3 units.");
        assert_eq!(on_disk(folder.path()).drinks[0].grams, 24.0);
        assert_eq!(app.state().form.amount, "", "ready for the next drink");
    }

    #[test]
    fn preview_shows_what_saving_will_do() {
        let folder = tempfile::tempdir().unwrap();
        let mut app = tracking(folder.path());
        let before = recovery_now(data(&app));
        click(&mut app, "Log a drink");
        type_into(&mut app, "Units", "4.5");
        type_into(&mut app, "Date", "2026-03-20");
        type_into(&mut app, "Time", "21:30");
        let drink = Drink {
            id: 1,
            at: noon(20).date().and_hms_opt(21, 30, 0).unwrap(),
            grams: 36.0,
        };
        let start = start_time(data(&app));
        let expected = recovery::preview(start, &[], drink.clone(), noon(31)).after;
        for (index, part) in PARTS.iter().enumerate() {
            let change = change_text(before.0[index], expected.0[index]);
            app.get_by_label(&format!("{} {change}", part.name));
        }
        app.get_by_label(&format!("Down from {}", percent(before.overall())));
        click(&mut app, "Save drink");
        assert_eq!(on_disk(folder.path()).drinks, [drink]);
        assert_eq!(recovery_now(data(&app)), expected);
    }

    #[test]
    fn invalid_input_is_explained_and_not_saved() {
        let folder = tempfile::tempdir().unwrap();
        let mut app = tracking(folder.path());
        click(&mut app, "Log a drink");
        click(&mut app, "Save drink");
        app.get_by_label("Enter how much you drank.");
        for (amount, message) in [
            ("lots", "Use a number, such as 2 or 1.5."),
            ("-2", "The amount must be more than 0."),
        ] {
            type_into(&mut app, "Units", amount);
            app.get_by_label(message);
            click(&mut app, "Save drink");
        }
        type_into(&mut app, "Units", "2");
        for (date, time, message) in [
            ("2026-03-31", "12:01", "That time is in the future."),
            (
                "2026-03-31",
                "9pm",
                "Write the time as HH:MM, such as 21:30.",
            ),
            (
                "31/03/2026",
                "11:00",
                "Write the date as year-month-day, such as 2026-01-31.",
            ),
            (
                "2026-02-28",
                "11:00",
                "That is before your start date, 2026-03-01. You can change the start date in \
                 Settings.",
            ),
        ] {
            type_into(&mut app, "Date", date);
            type_into(&mut app, "Time", time);
            app.get_by_label(message);
            click(&mut app, "Save drink");
        }
        assert!(on_disk(folder.path()).drinks.is_empty());
        click(&mut app, "Use now");
        click(&mut app, "Save drink");
        assert_eq!(on_disk(folder.path()).drinks[0].at, noon(31));
    }

    #[test]
    fn delete_can_be_undone() {
        let folder = tempfile::tempdir().unwrap();
        let mut app = tracking(folder.path());
        let clean = recovery_now(data(&app));
        log(&mut app, "6");
        let saved = on_disk(folder.path());
        click(&mut app, "History");
        click(&mut app, "Delete 6 units, Tue 31 Mar 2026, 12:00");
        assert!(on_disk(folder.path()).drinks.is_empty());
        assert_eq!(recovery_now(data(&app)), clean);
        click(&mut app, "Undo");
        assert_eq!(on_disk(folder.path()), saved);
    }

    #[test]
    fn switching_units_keeps_history() {
        let folder = tempfile::tempdir().unwrap();
        let mut app = tracking(folder.path());
        log(&mut app, "7");
        let before = data(&app).drinks.clone();
        click(&mut app, "Settings");
        app.get_by_label("US standard drinks (14 g)").click();
        app.run();
        assert_eq!(on_disk(folder.path()).units, UnitSystem::Us);
        assert_eq!(on_disk(folder.path()).drinks, before);
        click(&mut app, "History");
        app.get_by_label("4 US drinks");
    }

    #[test]
    fn data_survives_reopening() {
        let folder = tempfile::tempdir().unwrap();
        let mut app = tracking(folder.path());
        log(&mut app, "2");
        let before = data(&app).clone();
        drop(app);
        let mut app = open(folder.path());
        assert_eq!(data(&app), &before);
        click(&mut app, "History");
        app.get_by_label("2 units");
    }

    #[test]
    fn damaged_file_is_reported_with_its_backup() {
        let folder = tempfile::tempdir().unwrap();
        fs::write(Store::in_folder(folder.path()).path(), "oops").unwrap();
        let app = open(folder.path());
        let backup = folder.path().join("recovery.damaged-1.json");
        assert_eq!(fs::read_to_string(&backup).unwrap(), "oops");
        app.get_by_label_contains(&backup.display().to_string());
        app.get_by_label("Start tracking");
    }

    #[test]
    fn unreadable_file_blocks_saving() {
        let folder = tempfile::tempdir().unwrap();
        let path = Store::in_folder(folder.path()).path().to_owned();
        fs::create_dir(&path).unwrap();
        let mut app = open(folder.path());
        assert!(app.query_by_label("Start tracking").is_none());
        click(&mut app, "Try again");
        assert!(matches!(app.state().phase, Phase::Blocked(_)));
        assert!(path.is_dir());
    }

    #[test]
    fn failed_save_is_reported_and_keeps_the_form() {
        let folder = tempfile::tempdir().unwrap();
        let mut app = tracking(folder.path());
        // A folder where the file belongs makes every save fail.
        let path = Store::in_folder(folder.path()).path().to_owned();
        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap();
        log(&mut app, "2");
        app.get_by_label_contains("Not saved.");
        assert!(data(&app).drinks.is_empty());
        assert_eq!(app.state().form.amount, "2");
    }

    #[test]
    fn start_date_cannot_hide_drinks() {
        let folder = tempfile::tempdir().unwrap();
        let mut app = tracking(folder.path());
        log(&mut app, "2");
        let mut older = data(&app).clone();
        older.drinks[0].at = noon(10);
        Store::in_folder(folder.path()).save(&older).unwrap();

        let mut app = open(folder.path());
        click(&mut app, "Settings");
        type_into(&mut app, "Start date", "2026-03-11");
        click(&mut app, "Change start date");
        app.get_by_label_contains("Start date not changed: 1 logged drink is older");
        assert_eq!(on_disk(folder.path()).start, noon(1).date());

        type_into(&mut app, "Start date", "2026-03-10");
        click(&mut app, "Change start date");
        assert_eq!(on_disk(folder.path()).start, noon(10).date());
    }

    #[test]
    fn about_explains_the_limits() {
        let folder = tempfile::tempdir().unwrap();
        let mut app = tracking(folder.path());
        click(&mut app, "Settings");
        app.get_by_label(SAFETY);
        app.get_by_label_contains("estimates, not medical measurements");
        app.get_by_label_contains("our own design choice");
    }

    #[test]
    fn parts_are_chosen_by_mouse_and_keyboard() {
        let folder = tempfile::tempdir().unwrap();
        let mut app = tracking(folder.path());
        app.get_by_label_contains("Show Liver").click();
        app.run();
        assert_eq!(app.state().selected, 4);
        app.get_by_label(PARTS[4].read_for(day_number(noon(31).date())).text);
        click(&mut app, "Next read: Stomach & gut");
        assert_eq!(app.state().selected, 5);
        app.get_by_label_contains("Show Skin").focus();
        app.run();
        app.key_press(egui::Key::Enter);
        app.run();
        assert_eq!(app.state().selected, 7);
    }

    #[test]
    fn recovery_rises_while_the_app_stays_open() {
        let folder = tempfile::tempdir().unwrap();
        drop(tracking(folder.path()));
        let now = Rc::new(Cell::new(noon(1)));
        let clock = now.clone();
        let mut app = open_at(folder.path(), Box::new(move || clock.get()), [900.0, 640.0]);
        app.get_by_label("Today is your first day");
        let delay = app.output().viewport_output[&egui::ViewportId::ROOT].repaint_delay;
        assert!(delay > Duration::from_secs(1) && delay <= REFRESH);
        now.set(noon(5));
        app.run();
        app.get_by_label("4 days without alcohol");
    }

    #[test]
    fn every_screen_works_in_a_small_window() {
        let folder = tempfile::tempdir().unwrap();
        drop(tracking(folder.path()));
        let mut app = open_at(folder.path(), Box::new(|| noon(31)), [420.0, 360.0]);
        for screen in ["Log a drink", "History", "Settings", "Body"] {
            click(&mut app, screen);
        }
    }

    #[test]
    fn small_changes_stay_visible() {
        assert_eq!(change_text(0.62, 0.53), "62% to 53%");
        assert_eq!(change_text(0.622, 0.619), "62.2% to 61.9%");
    }
}
