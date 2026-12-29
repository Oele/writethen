//! Printing: the system's dialog, on paper of the document's own size and with nothing round the
//! pages.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use futures_channel::oneshot;
use gtk::glib::GStr;
use gtk::{PageOrientation, PageSetup, PaperSize, PrintSettings, Unit, glib};
use webkit2gtk::{PrintOperation, PrintOperationExt, PrintOperationResponse};

use crate::window::Window;

/// Prints what the page of a window shows for paper, of this size in points. How many pages that are GTK
/// finds itself.
pub async fn print(window: &Rc<Window>, size: (f64, f64), _: u32) -> Result<(), String> {
    window.app.system.printing.print(window, size).await
}

#[derive(Default)]
pub struct Printing {
    /// What was chosen in the dialog the last time, but for what is a document's own: the printer above all.
    pub settings: RefCell<Option<PrintSettings>>,
    /// The self-test prints without the dialog where that is not the program's own.
    pub unasked: Cell<bool>,
}

/// What is chosen for one document only: nobody is to miss pages of the next one for it.
const OF_ONE: [&GStr; 9] = [
    gtk::PRINT_SETTINGS_PRINT_PAGES,
    gtk::PRINT_SETTINGS_PAGE_RANGES,
    gtk::PRINT_SETTINGS_PAGE_SET,
    gtk::PRINT_SETTINGS_REVERSE,
    gtk::PRINT_SETTINGS_N_COPIES,
    gtk::PRINT_SETTINGS_COLLATE,
    gtk::PRINT_SETTINGS_NUMBER_UP,
    gtk::PRINT_SETTINGS_SCALE,
    gtk::PRINT_SETTINGS_OUTPUT_URI,
];

/// The sizes of Page Setup… that printers know by a name, in points.
const PAPERS: [(&str, f64, f64); 4] =
    [("na_letter", 612., 792.), ("na_legal", 612., 1008.), ("iso_a4", 595., 842.), ("iso_b5", 499., 708.)];

/// A sheet, with the pages as large as itself.
fn sheet(width: f64, height: f64) -> PageSetup {
    let (across, down) = (width.min(height), width.max(height));
    let known = PAPERS.iter().find(|(_, w, h)| (w - across).abs() < 2. && (h - down).abs() < 2.);
    let paper = match known {
        Some((name, ..)) => PaperSize::new(Some(name)),
        None => PaperSize::new_custom("writethen", "WriteThen", across, down, Unit::Points),
    };
    let sheet = PageSetup::new();
    sheet.set_paper_size(&paper);
    sheet.set_orientation(if width > height {
        PageOrientation::Landscape
    } else {
        PageOrientation::Portrait
    });
    for set in [
        PageSetup::set_top_margin,
        PageSetup::set_bottom_margin,
        PageSetup::set_left_margin,
        PageSetup::set_right_margin,
    ] {
        set(&sheet, 0., Unit::Points);
    }
    sheet
}

/// WebKitGTK asks GTK whether to turn the pages of a sheet that lies, which GTK wants for a printer.
/// Since version 2.46 it turns them the wrong way, so that nothing of them is on the paper. It gets
/// this answer in place of GTK's, as a program's functions go before those of its libraries; CUPS
/// turns such a page itself, as it does for other programs.
#[unsafe(no_mangle)]
extern "C" fn gtk_print_job_get_rotate(_: *const std::ffi::c_void) -> std::ffi::c_int {
    0
}

impl Printing {
    /// Prints what the page shows for paper, and ends when that is with the printer.
    pub async fn print(&self, window: &Rc<Window>, (width, height): (f64, f64)) -> Result<(), String> {
        let operation = PrintOperation::new(&window.web);
        operation.set_page_setup(&sheet(width, height));
        if let Some(settings) = &*self.settings.borrow() {
            operation.set_print_settings(settings);
        }
        let (sender, receiver) = oneshot::channel();
        let sender = Rc::new(RefCell::new(Some(sender)));
        let tell = move |result: Result<(), String>| {
            if let Some(sender) = sender.take() {
                let _ = sender.send(result);
            }
        };
        let failed = tell.clone();
        operation.connect_failed(move |_, error| failed(Err(format!("Printing went wrong: {error}."))));
        operation.connect_finished(move |_| tell(Ok(())));
        if self.unasked.get() {
            operation.print();
        } else if !dialog(&operation, window).await {
            return Ok(());
        } else {
            // A copy, as WebKitGTK is still printing with its own.
            let kept = operation.print_settings().and_then(|settings| settings.copy());
            if let Some(kept) = &kept {
                OF_ONE.iter().for_each(|key| kept.unset(key));
            }
            *self.settings.borrow_mut() = kept;
        }
        receiver.await.unwrap_or(Ok(()))
    }
}

/// Shows the system's dialog: whether it is to be printed.
async fn dialog(operation: &PrintOperation, window: &Rc<Window>) -> bool {
    let (sender, receiver) = oneshot::channel();
    let (operation, window) = (operation.clone(), window.clone());
    // The dialog has a main loop of its own, in which futures run on. That must not be inside
    // another future, where the program would end at the first of them; so it starts from here.
    glib::idle_add_local_once(move || {
        window.print_dialog.set(true);
        let answer = operation.run_dialog(Some(&window.gtk));
        window.print_dialog.set(false);
        let _ = sender.send(answer == PrintOperationResponse::Print);
    });
    receiver.await.unwrap_or(false)
}
