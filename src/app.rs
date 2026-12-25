//! The screens.

use std::time::Duration;

use chrono::{Datelike, NaiveDate, NaiveDateTime, NaiveTime};
use eframe::egui::{
    self, Align, CentralPanel, Color32, FontId, Frame, Layout, Margin, Panel, RichText, ScrollArea,
    Stroke, TextEdit, Ui, vec2,
};

use crate::body::PARTS;
use crate::figure;
use crate::recovery::{self, Drink, Impact};
use crate::storage::{Loaded, SaveData, Store};
use crate::theme::{self, INK, MUTED, SETBACK, SURFACE, strong};
use crate::units::{UnitSystem, format_amount, parse_amount};

pub const TITLE: &str = "Alcohol Recovery Tracker";

/// How often an open window works the percentages out again.
const REFRESH: Duration = Duration::from_secs(30);
/// Below this width the figure moves above the list.
const TWO_COLUMN_WIDTH: f32 = 780.0;
const TEXT_WIDTH: f32 = 620.0;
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
    selected: Option<usize>,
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
        let today = clock().date().format(DATE_FORMAT).to_string();
        let mut app = Self {
            store,
            clock,
            phase: Phase::Setup,
            screen: Screen::Body,
            notice: None,
            selected: None,
            setup: Setup {
                start: today,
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
        ui.horizontal_wrapped(|ui| {
            ui.label(strong(TITLE, 17.0));
            ui.add_space(12.0);
            for (screen, name) in Screen::ALL {
                let current = self.screen == screen;
                let text = if current {
                    RichText::new(name)
                        .family(theme::bold())
                        .color(Color32::WHITE)
                } else {
                    RichText::new(name).color(INK)
                };
                let mut button = egui::Button::new(text).selected(current);
                if current {
                    button = button.fill(INK);
                }
                if ui.add(button).clicked() && !current {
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
        let color = if notice.is_error { SETBACK } else { INK };
        Frame::new()
            .fill(SURFACE)
            .stroke(Stroke::new(1.5, color))
            .corner_radius(6)
            .inner_margin(Margin::symmetric(12, 6))
            .show(ui, |ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    close = ui.button("Dismiss").clicked();
                    undo = notice.undo.is_some() && ui.button("Undo").clicked();
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.add(egui::Label::new(RichText::new(&notice.text).color(color)).wrap());
                    });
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
        ui.set_max_width(TEXT_WIDTH);
        ui.add_space(16.0);
        ui.heading("See how your body recovers from alcohol");
        ui.label(
            "Each part of your body heals at its own pace. This app estimates how far each one \
             has come, and what every drink changes.",
        );
        ui.add_space(8.0);
        safety_note(ui);
        ui.add_space(8.0);

        let label = ui.label(strong("When did your recovery start?", 16.0));
        text_box(ui, &mut self.setup.start, 140.0).labelled_by(label.id);
        ui.label(
            RichText::new("Year-month-day. Every body part starts at 0% on this date.")
                .color(MUTED),
        );
        ui.add_space(4.0);
        ui.label(strong("How do you count alcohol?", 16.0));
        unit_choice(ui, &mut self.setup.units);
        ui.add_space(8.0);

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

    fn body_screen(&mut self, ui: &mut Ui, data: &SaveData, now: NaiveDateTime) {
        let start = start_time(data);
        let recovery = recovery::replay(start, &data.drinks, now).now;
        let since = recovery::alcohol_free_since(start, &data.drinks, now);
        let summary = |ui: &mut Ui| {
            ui.heading(format!(
                "Your body is about {} recovered",
                percent(recovery.overall())
            ));
            ui.label(if since == start && now.date() == data.start {
                // Only the date is known, so counting hours would be a guess.
                "Today is your first day".to_owned()
            } else {
                alcohol_free_text(recovery::days_between(since, now))
            });
        };

        if ui.available_width() < TWO_COLUMN_WIDTH {
            ScrollArea::vertical().show(ui, |ui| {
                summary(ui);
                let size = vec2(ui.available_width(), 400.0);
                let clicked = ui
                    .allocate_ui(size, |ui| figure::show(ui, &recovery, self.selected))
                    .inner;
                self.part_list(ui, &recovery, now, clicked);
            });
            return;
        }

        let mut clicked = None;
        let width = (ui.available_width() * 0.4).clamp(330.0, 520.0);
        Panel::left("figure")
            .resizable(false)
            .exact_size(width)
            .show_separator_line(false)
            .frame(Frame::new().inner_margin(Margin {
                right: 24,
                ..Margin::ZERO
            }))
            .show(ui, |ui| {
                ScrollArea::vertical().show(ui, |ui| {
                    summary(ui);
                    ui.add_space(8.0);
                    clicked = figure::show(ui, &recovery, self.selected);
                });
            });
        CentralPanel::default().frame(Frame::new()).show(ui, |ui| {
            ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| self.part_list(ui, &recovery, now, clicked));
        });
    }

    fn part_list(
        &mut self,
        ui: &mut Ui,
        recovery: &recovery::Recovery,
        now: NaiveDateTime,
        clicked: Option<usize>,
    ) {
        if clicked.is_some() {
            self.selected = clicked;
        }
        let day = i64::from(now.date().num_days_from_ce());
        for (index, (part, progress)) in PARTS.iter().zip(recovery.0).enumerate() {
            let selected = self.selected == Some(index);
            let frame = Frame::new()
                .fill(if selected { SURFACE } else { theme::GROUND })
                .corner_radius(8)
                .inner_margin(Margin::symmetric(16, 12));
            let row = frame.show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                split_row(ui, strong(part.name, 18.0), strong(percent(progress), 18.0));
                theme::bar(ui, progress, None);
                ui.label(RichText::new(part.stage(progress)).color(MUTED));
                let read = part.read_for(day);
                ui.label(RichText::new(read.text).color(INK));
                ui.hyperlink_to(RichText::new(read.source.name).size(13.5), read.source.url);
            });
            if clicked == Some(index) {
                row.response.scroll_to_me(Some(Align::Center));
            }
        }
    }

    fn log_screen(&mut self, ui: &mut Ui, data: &SaveData, now: NaiveDateTime) {
        if !self.form.backdated {
            self.form.date = now.format(DATE_FORMAT).to_string();
            self.form.time = now.format(TIME_FORMAT).to_string();
        }
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            if ui.available_width() < TWO_COLUMN_WIDTH {
                let drink = self.drink_form(ui, data, now);
                ui.add_space(20.0);
                impact_preview(ui, data, drink, now);
            } else {
                ui.columns_const(|[left, right]| {
                    let drink = self.drink_form(left, data, now);
                    impact_preview(right, data, drink, now);
                });
            }
        });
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
                    .font(FontId::new(28.0, theme::bold()))
                    .margin(Margin::symmetric(12, 8))
                    .desired_width(110.0),
            )
            .labelled_by(label.id);
            let shot = egui::Button::new(strong("+1 shot", 18.0)).min_size(vec2(110.0, 52.0));
            if ui.add(shot).clicked() {
                form.add_shot();
            }
            if !form.amount.is_empty() && ui.button("Clear").clicked() {
                form.amount.clear();
                form.tried_to_save = false;
            }
        });
        ui.label(
            RichText::new(format!(
                "One shot counts as {}.",
                data.units.describe(data.units.to_grams(1.0))
            ))
            .color(MUTED),
        );

        let amount = parse_amount(&form.amount);
        if let Err(message) = &amount
            && (form.tried_to_save || !form.amount.trim().is_empty())
        {
            ui.label(RichText::new(message).color(SETBACK));
        }

        ui.add_space(12.0);
        ui.horizontal(|ui| {
            let label = ui.label("Date");
            let date = text_box(ui, &mut form.date, 110.0).labelled_by(label.id);
            let label = ui.label("Time");
            let time = text_box(ui, &mut form.time, 64.0).labelled_by(label.id);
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
        // In a row of its own, so the column does not stretch it.
        let save = ui
            .horizontal(|ui| theme::primary_button(ui, "Save drink").clicked())
            .inner;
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
            ui.set_max_width(760.0);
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
                                ui.label(RichText::new(&when).color(MUTED));
                            });
                            ui.label(impact.map_or_else(
                                || "Dated in the future, so it is not counted yet.".to_owned(),
                                impact_text,
                            ));
                        });
                    });
                });
                ui.separator();
            }
        });
        if let Some(id) = delete {
            self.delete(data.clone(), id);
        }
    }

    fn settings_screen(&mut self, ui: &mut Ui, data: &SaveData, now: NaiveDateTime) {
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.set_max_width(TEXT_WIDTH);
            ui.heading("Settings");
            ui.label(strong("Units", 16.0));
            let mut units = data.units;
            unit_choice(ui, &mut units);
            ui.label(
                RichText::new("Changing this converts what you see. Your history stays the same.")
                    .color(MUTED),
            );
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
                ui.label(
                    RichText::new(format!("Saved at {}", store.path().display())).color(MUTED),
                );
            }
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        ui.ctx().request_repaint_after(REFRESH);
        let now = (self.clock)();

        let bar = Frame::new()
            .fill(theme::GROUND)
            .inner_margin(Margin::symmetric(24, 12));
        if matches!(self.phase, Phase::Tracking(_)) {
            Panel::top("navigation")
                .frame(bar)
                .show_separator_line(false)
                .show(ui, |ui| self.navigation(ui));
        }
        if self.notice.is_some() {
            Panel::top("notice")
                .frame(bar)
                .show_separator_line(false)
                .show(ui, |ui| self.notice(ui));
        }

        let content = Frame::new().fill(theme::GROUND).inner_margin(Margin {
            left: 24,
            right: 16,
            top: 8,
            bottom: 12,
        });
        CentralPanel::default().frame(content).show(ui, |ui| {
            let data = match &self.phase {
                Phase::Blocked(message) => {
                    ui.heading("Your data can't be opened");
                    ui.label(message);
                    if theme::primary_button(ui, "Try again").clicked() {
                        self.load();
                    }
                    return;
                }
                Phase::Setup => {
                    ScrollArea::vertical()
                        .auto_shrink(false)
                        .show(ui, |ui| self.setup_screen(ui, now));
                    return;
                }
                Phase::Tracking(data) => data.clone(),
            };
            match self.screen {
                Screen::Body => self.body_screen(ui, &data, now),
                Screen::Log => self.log_screen(ui, &data, now),
                Screen::History => self.history_screen(ui, &data, now),
                Screen::Settings => self.settings_screen(ui, &data, now),
            }
        });
    }
}

fn impact_preview(ui: &mut Ui, data: &SaveData, drink: Option<Drink>, now: NaiveDateTime) {
    let impact = match &drink {
        Some(drink) => recovery::preview(start_time(data), &data.drinks, drink.clone(), now),
        None => {
            let current = recovery::replay(start_time(data), &data.drinks, now).now;
            Impact {
                before: current,
                after: current,
            }
        }
    };
    theme::surface().show(ui, |ui| {
        ui.label(strong(
            match &drink {
                Some(drink) => format!(
                    "What {} would change today",
                    data.units.describe(drink.grams)
                ),
                None => "Your recovery today".to_owned(),
            },
            18.0,
        ));
        for (part, (before, after)) in PARTS
            .iter()
            .zip(impact.before.0.into_iter().zip(impact.after.0))
        {
            ui.spacing_mut().item_spacing.y = 5.0;
            ui.add_space(3.0);
            let (text, color) = match &drink {
                Some(_) => (change_text(before, after), SETBACK),
                None => (percent(before), INK),
            };
            split_row(
                ui,
                RichText::new(part.name).color(INK),
                RichText::new(text).family(theme::bold()).color(color),
            );
            theme::bar(ui, after, drink.as_ref().map(|_| before));
        }
    });
}

fn split_row(ui: &mut Ui, left: RichText, right: RichText) {
    ui.horizontal(|ui| {
        ui.spacing_mut().interact_size.y = 0.0;
        ui.label(left);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.label(right));
    });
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
        .fill(SURFACE)
        .stroke(Stroke::new(1.5, SETBACK))
        .corner_radius(6)
        .inner_margin(Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.label(RichText::new(SAFETY).color(INK));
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
    use std::cell::Cell;
    use std::fs;
    use std::path::Path;
    use std::rc::Rc;

    use super::*;
    use crate::recovery::Recovery;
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
            app.get_by_label(part.name);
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
        for (before, after) in before.0.iter().zip(expected.0) {
            let text = change_text(*before, after);
            assert!(app.query_all_by_label(&text).next().is_some(), "{text}");
        }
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
    fn figure_selects_a_part_by_mouse_and_keyboard() {
        let folder = tempfile::tempdir().unwrap();
        let mut app = tracking(folder.path());
        app.get_by_label_contains("Show Liver").click();
        app.run();
        assert_eq!(app.state().selected, Some(4));
        app.get_by_label_contains("Show Skin").focus();
        app.run();
        app.key_press(egui::Key::Enter);
        app.run();
        assert_eq!(app.state().selected, Some(7));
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
