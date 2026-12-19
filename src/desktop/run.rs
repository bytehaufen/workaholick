use chrono::{Local, TimeZone};
use eframe::egui::{self, Style};

use crate::{App, store::RecordRepository};

#[derive(Debug, thiserror::Error)]
pub enum DesktopError {
    #[error(transparent)]
    Egui(#[from] eframe::Error),
}

#[derive(Debug)]
struct AppState<S: RecordRepository> {
    _app: App<S>,
}

impl<S: RecordRepository> eframe::App for AppState<S> {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let _ = egui::menu::MenuBar::new().ui(ui, |ui| {
            let _ = ui.label("menu bar label");
            if ui.button("Toggle theme").clicked() {
                ui.ctx().set_theme(egui::Theme::from_dark_mode(!ui.visuals().dark_mode));
            };
        });
        let _ = egui::CentralPanel::default().show(ui, |ui| {
            let _ = ui.heading("Workaholick");
            let day_overview =
                self._app.day(Local.with_ymd_and_hms(2026, 10, 23, 0, 0, 0).unwrap().date_naive());

            log::debug!("{day_overview:?}");

            let _ = egui::ScrollArea::vertical().show(ui, |ui| {
                day_overview.absence_records.iter().for_each(|absence_record| {
                    let _ = ui.label(format!("{absence_record:?}"));
                });
            });
        });
    }
}

pub(crate) fn run<S: RecordRepository + 'static>(app: App<S>) -> Result<(), DesktopError> {
    env_logger::init();

    let options =
        eframe::NativeOptions { viewport: egui::ViewportBuilder::default(), ..Default::default() };
    eframe::run_native(
        "Workaholick",
        options,
        Box::new(|creation_context| {
            let style = Style {
                // visuals: todo!(),
                // override_text_style: todo!(),
                // override_font_id: todo!(),
                // override_text_valign: todo!(),
                // text_styles: todo!(),
                // drag_value_text_style: todo!(),
                // number_formatter: todo!(),
                // wrap_mode: todo!(),
                // spacing: todo!(),
                // interaction: todo!(),
                // animation_time: todo!(),
                // debug: todo!(),
                // explanation_tooltips: todo!(),
                // url_in_tooltip: todo!(),
                // always_scroll_the_only_direction: todo!(),
                // scroll_animation: todo!(),
                // compact_menu_style: todo!(),
                ..Default::default()
            };

            creation_context.egui_ctx.set_global_style(style);

            Ok(Box::new(AppState { _app: app }))
        }),
    )?;

    Ok(())
}

#[cfg(test)]
mod tests {}
