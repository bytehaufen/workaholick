use std::sync::mpsc::{self, Receiver, Sender};

use eframe::egui;

use crate::{
    App,
    app::AppError,
    domain::{Timesheet, reporting::DateScope},
    store::RecordRepository,
};

enum Request {
    Timesheet(DateScope),
}

enum Response {
    Timesheet(Result<Timesheet, AppError>),
}

fn spawn_worker<S: RecordRepository + Send + 'static>(
    app: App<S>,
    ctx: egui::Context,
) -> (Sender<Request>, Receiver<Response>) {
    let (request_tx, request_rx) = mpsc::channel();
    let (response_tx, response_rx) = mpsc::channel();

    let _worker = std::thread::spawn(move || {
        while let Ok(request) = request_rx.recv() {
            let response = match request {
                Request::Timesheet(scope) => Response::Timesheet(app.timesheet(scope)),
            };

            if let Err(error) = response_tx.send(response) {
                log::error!("cannot send response: {error}");
            };

            ctx.request_repaint();
        }
    });

    (request_tx, response_rx)
}
