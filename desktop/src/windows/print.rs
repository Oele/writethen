//! Printing: the dialog of Windows, on paper of the document's own size. WebView2 makes a PDF of each sheet,
//! where text is text, and Windows draws that for the printer.

use std::cell::{Cell, RefCell};
use std::iter;
use std::rc::Rc;

use serde_json::json;
use windows::Data::Pdf::PdfDocument;
use windows::Win32::Foundation::{
    ERROR_CANCELLED, ERROR_PRINT_CANCELLED, HGLOBAL, HMODULE, HWND, LPARAM, POINT, WPARAM,
};
use windows::Win32::Graphics::Direct2D::Common::D2D_SIZE_F;
use windows::Win32::Graphics::Direct2D::{
    D2D1_COLOR_SPACE_SRGB, D2D1_DEVICE_CONTEXT_OPTIONS_NONE, D2D1_FACTORY_TYPE_MULTI_THREADED,
    D2D1_PRINT_CONTROL_PROPERTIES, D2D1_PRINT_FONT_SUBSET_MODE_DEFAULT, D2D1CreateFactory, ID2D1Factory1,
};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_WARP;
use windows::Win32::Graphics::Direct3D11::{
    D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION, D3D11CreateDevice,
};
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::Graphics::Gdi::{
    CreateICW, DEVMODEW, DM_FORMNAME, DM_IN_BUFFER, DM_ORIENTATION, DM_OUT_BUFFER, DM_PAPERLENGTH,
    DM_PAPERSIZE, DM_PAPERWIDTH, DMORIENT_LANDSCAPE, DMORIENT_PORTRAIT, DeleteDC, GetDeviceCaps, LOGPIXELSX,
    LOGPIXELSY, PHYSICALHEIGHT, PHYSICALWIDTH,
};
use windows::Win32::Graphics::Imaging::{CLSID_WICImagingFactory, IWICImagingFactory};
use windows::Win32::Graphics::Printing::PrintTicket::{
    PTCloseProvider, PTConvertDevModeToPrintTicket, PTOpenProvider, kPTJobScope,
};
use windows::Win32::Graphics::Printing::{ClosePrinter, DocumentPropertiesW, OpenPrinterW, PRINTER_HANDLE};
use windows::Win32::Storage::Xps::Printing::{
    IPrintDocumentPackageTargetFactory, PrintDocumentPackageTargetFactory,
};
use windows::Win32::Storage::Xps::{DC_PAPERS, DC_PAPERSIZE, DeviceCapabilitiesW};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, STREAM_SEEK_SET,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::WinRT::Pdf::PdfCreateRenderer;
use windows::Win32::System::WinRT::{BSOS_DEFAULT, CreateRandomAccessStreamOverStream};
use windows::Win32::UI::Controls::Dialogs::{
    DEVNAMES, PD_HIDEPRINTTOFILE, PD_NOCURRENTPAGE, PD_NOPAGENUMS, PD_NOSELECTION, PD_PAGENUMS,
    PD_RESULT_CANCEL, PD_RESULT_PRINT, PD_RETURNDEFAULT, PD_USEDEVMODECOPIESANDCOLLATE, PRINTDLGEXW,
    PRINTPAGERANGE, PrintDlgExW, START_PAGE_GENERAL,
};
use windows::Win32::UI::Controls::{
    BST_CHECKED, CheckDlgButton, CheckRadioButton, CreatePropertySheetPageW, DLG_BUTTON_CHECK_STATE,
    IsDlgButtonChecked, PROPSHEETPAGEW, PROPSHEETPAGEW_0, PSP_DLGINDIRECT,
};
use windows::Win32::UI::Shell::SHCreateMemStream;
use windows::Win32::UI::WindowsAndMessaging::{
    BS_AUTOCHECKBOX, BS_AUTORADIOBUTTON, BS_GROUPBOX, DS_FIXEDSYS, DS_SETFONT, GWLP_USERDATA,
    GetWindowLongPtrW, SetWindowLongPtrW, WM_COMMAND, WM_INITDIALOG, WS_CAPTION, WS_CHILD, WS_DISABLED,
    WS_GROUP, WS_TABSTOP, WS_VISIBLE,
};
use windows::core::{Error, HSTRING, Interface, PCWSTR, PWSTR, Result};
use windows_numerics::Matrix3x2;

use super::{clipboard::Memory, turns};
use crate::window::Window;
use crate::words::say;

/// A printer with its settings, as the dialog gives them: a `DEVNAMES` and a `DEVMODEW`, each with what
/// comes behind it.
#[derive(Clone, Default)]
pub struct Chosen {
    names: Vec<u8>,
    mode: Vec<u8>,
}

#[derive(Default)]
pub struct Printing {
    /// What was chosen in the dialog the last time.
    pub chosen: RefCell<Chosen>,
}

/// Prints what the page of a window shows for paper: so many pages, of this size in points.
pub async fn print(window: &Rc<Window>, size: (f64, f64), pages: u32) -> std::result::Result<(), String> {
    let printing = &window.app.system.printing;
    let (owner, before) = (window.hwnd, printing.chosen.borrow().clone());
    window.print_dialog.set(true);
    let answer = turns::apart(move || dialog(owner, before, size, pages)).await;
    window.print_dialog.set(false);
    let (chosen, pages) = match answer {
        Some(Ok(answer)) => answer,
        Some(Err(error)) => return Err(wrong(&error)),
        None => return Ok(()),
    };
    *printing.chosen.borrow_mut() = chosen.clone();
    let Some(wanted) = pages else { return Ok(()) };
    if wanted.is_empty() {
        return Err("Nothing was printed: there is no such page.".into());
    }
    let mut sheets = Vec::new();
    for (nth, number) in wanted.iter().enumerate() {
        let sheet = json!({ "sheet": number - 1, "nth": nth, "count": wanted.len() });
        window.run(&format!("writethenHost.sheet = {sheet}")).await?;
        let Some(view) = window.view.borrow().clone() else { return Ok(()) };
        sheets.push(view.pdf(size).await.map_err(|error| wrong(&error))?);
    }
    let title = window.name();
    match turns::aside(move || bring(&chosen, &title, &sheets)).await {
        // Whom it asks for the name of a file may say Cancel.
        Some(Err(error))
            if ![ERROR_CANCELLED, ERROR_PRINT_CANCELLED]
                .map(|code| code.to_hresult())
                .contains(&error.code()) =>
        {
            Err(wrong(&error))
        }
        _ => Ok(()),
    }
}

fn wrong(error: &Error) -> String {
    format!("Printing went wrong: {}.", error.message().trim_end_matches('.'))
}

impl Chosen {
    /// What Windows prints with unless something else is chosen; nothing without a printer.
    pub fn usual(owner: HWND) -> Self {
        let mut ask = PRINTDLGEXW {
            lStructSize: size_of::<PRINTDLGEXW>() as u32,
            hwndOwner: owner,
            // Without a list of pages it answers only when it is told that there are none.
            Flags: PD_RETURNDEFAULT | PD_NOPAGENUMS,
            nStartPage: START_PAGE_GENERAL,
            ..Default::default()
        };
        // SAFETY: it only asks; what it gives is this program's.
        match unsafe { PrintDlgExW(&mut ask) } {
            Ok(()) => Self::take(&ask),
            Err(_) => Self::default(),
        }
    }

    /// The printer of this name, for the self-test.
    pub fn named(printer: &str, port: &str) -> Option<Self> {
        let texts = format!("\0{printer}\0{port}\0");
        let start = size_of::<DEVNAMES>() as u16 / 2;
        let (device, output) = (start + 1, start + 2 + printer.encode_utf16().count() as u16);
        let units = [start, device, output, 0].into_iter().chain(texts.encode_utf16());
        let names = units.flat_map(u16::to_ne_bytes).collect();
        Some(Self { names, mode: agreed(&printer.into(), None)? })
    }

    fn take(ask: &PRINTDLGEXW) -> Self {
        let taken = |memory: HGLOBAL| Memory(memory).bytes().unwrap_or_default();
        Self { names: taken(ask.hDevNames), mode: taken(ask.hDevMode) }
    }

    /// The printer and its port.
    pub fn printer(&self) -> Option<[HSTRING; 2]> {
        if self.names.len() < size_of::<DEVNAMES>() {
            return None;
        }
        // SAFETY: there are as many bytes; so below.
        let at: DEVNAMES = unsafe { self.names.as_ptr().cast::<DEVNAMES>().read_unaligned() };
        let units: Vec<_> = self.names.as_chunks().0.iter().map(|two| u16::from_ne_bytes(*two)).collect();
        let text = |start: u16| {
            let text = units.get(start.into()..).unwrap_or_default();
            HSTRING::from_wide(text.split(|unit| *unit == 0).next().unwrap_or_default())
        };
        Some([text(at.wDeviceOffset), text(at.wOutputOffset)])
    }

    fn mode(&self) -> Option<DEVMODEW> {
        (self.mode.len() >= size_of::<DEVMODEW>())
            .then(|| unsafe { self.mode.as_ptr().cast::<DEVMODEW>().read_unaligned() })
    }

    /// Chooses paper of this size in points, and how it lies.
    fn on(&mut self, (width, height): (f64, f64)) -> Option<()> {
        let [printer, port] = self.printer()?;
        let mut mode = self.mode()?;
        // Windows counts in tenths of a millimetre.
        let [across, down] =
            [width.min(height), width.max(height)].map(|points| (points * 254. / 72.).round() as i32);
        let known = papers(&printer, &port)
            .into_iter()
            .find(|(_, size)| (size.x - across).abs() < 8 && (size.y - down).abs() < 8);
        mode.dmFields &= !(DM_FORMNAME | DM_PAPERSIZE | DM_PAPERLENGTH | DM_PAPERWIDTH);
        mode.dmFields |= DM_ORIENTATION | DM_PAPERSIZE;
        // SAFETY: a printer has this half of the union.
        let paper = unsafe { &mut mode.Anonymous1.Anonymous1 };
        paper.dmOrientation = if width > height { DMORIENT_LANDSCAPE } else { DMORIENT_PORTRAIT } as i16;
        match known {
            Some((number, _)) => paper.dmPaperSize = number as i16,
            None => {
                const OWN: i16 = 256;
                (paper.dmPaperSize, paper.dmPaperWidth, paper.dmPaperLength) =
                    (OWN, across as i16, down as i16);
                mode.dmFields |= DM_PAPERLENGTH | DM_PAPERWIDTH;
            }
        }
        unsafe { self.mode.as_mut_ptr().cast::<DEVMODEW>().write_unaligned(mode) };
        // The driver makes its own part fit to that.
        self.mode = agreed(&printer, Some(&self.mode))?;
        Some(())
    }

    /// The size of the paper as it lies, in the dots of 1/96 inch that Direct2D has.
    fn paper(&self) -> Option<D2D_SIZE_F> {
        let [printer, _] = self.printer()?;
        // SAFETY: the settings are there until it is asked.
        unsafe {
            let context =
                CreateICW(PCWSTR::null(), &printer, PCWSTR::null(), Some(self.mode.as_ptr().cast()));
            let [width, height] =
                [(PHYSICALWIDTH, LOGPIXELSX), (PHYSICALHEIGHT, LOGPIXELSY)].map(|(length, inch)| {
                    GetDeviceCaps(Some(context), length) as f32 * 96.
                        / GetDeviceCaps(Some(context), inch).max(1) as f32
                });
            let _ = DeleteDC(context);
            (width > 0. && height > 0.).then_some(D2D_SIZE_F { width, height })
        }
    }
}

/// The settings of a printer: those that it has by itself, or these as its driver takes them.
fn agreed(printer: &HSTRING, mode: Option<&[u8]>) -> Option<Vec<u8>> {
    let mut handle = PRINTER_HANDLE::default();
    // SAFETY: with as much room as it asks for.
    unsafe {
        OpenPrinterW(printer, &mut handle, None).ok()?;
        let given = mode.map(|mode| mode.as_ptr().cast());
        let room = DocumentPropertiesW(None, handle, printer, None, None, 0);
        let mut agreed = vec![0u8; room.max(0) as usize];
        let what = if given.is_some() { DM_IN_BUFFER | DM_OUT_BUFFER } else { DM_OUT_BUFFER };
        let done =
            DocumentPropertiesW(None, handle, printer, Some(agreed.as_mut_ptr().cast()), given, what.0);
        let _ = ClosePrinter(handle);
        (room > 0 && done >= 0).then_some(agreed)
    }
}

/// The kinds of paper that a printer knows, by their numbers, standing.
fn papers(printer: &HSTRING, port: &HSTRING) -> Vec<(u16, POINT)> {
    // SAFETY: with as much room as it asks for.
    unsafe {
        let count = DeviceCapabilitiesW(printer, port, DC_PAPERS, None, None).max(0) as usize;
        let (mut numbers, mut sizes) = (vec![0u16; count], vec![POINT::default(); count]);
        let into = |list: *mut std::ffi::c_void| Some(PWSTR(list.cast()));
        let sized = DeviceCapabilitiesW(printer, port, DC_PAPERSIZE, None, None);
        if sized != count as i32
            || DeviceCapabilitiesW(printer, port, DC_PAPERS, into(numbers.as_mut_ptr().cast()), None) != sized
            || DeviceCapabilitiesW(printer, port, DC_PAPERSIZE, into(sizes.as_mut_ptr().cast()), None)
                != sized
        {
            return Vec::new();
        }
        iter::zip(numbers, sizes).collect()
    }
}

/// What the tab in the dialog that is WriteThen's own asks: which of the pages, and in which order. Odd and even
/// are their places, as in the dialog's own ranges: so they are the sides of sheets of paper, whatever number
/// is printed on the first. It is new each time, so that nobody misses pages for what was chosen for another
/// document.
#[derive(Clone, Copy)]
struct Order {
    only: u16,
    reversed: bool,
}
/// The buttons of the tab.
const ALL: u16 = 101;
const ODD: u16 = 102;
const EVEN: u16 = 103;
const REVERSED: u16 = 104;

impl Order {
    fn of(self, mut pages: Vec<u32>) -> Vec<u32> {
        pages.retain(|page| match self.only {
            ODD => page % 2 == 1,
            EVEN => page % 2 == 0,
            _ => true,
        });
        if self.reversed {
            pages.reverse();
        }
        pages
    }

    /// The tab as a resource file would have it, a `DLGTEMPLATEEX`: numbers of 16 bits, two in each.
    fn tab() -> Vec<u32> {
        let first = BS_AUTORADIOBUTTON as u32 | (WS_GROUP | WS_TABSTOP).0;
        let check = BS_AUTOCHECKBOX as u32 | (WS_GROUP | WS_TABSTOP).0;
        let buttons = [
            (0, BS_GROUPBOX as u32, [7, 7, 273, 62], "Of the pages chosen under General"),
            (ALL, first, [16, 21, 255, 10], "A&ll"),
            (ODD, BS_AUTORADIOBUTTON as u32, [16, 36, 255, 10], "&Odd pages only"),
            (EVEN, BS_AUTORADIOBUTTON as u32, [16, 51, 255, 10], "&Even pages only"),
            (REVERSED, check, [16, 79, 255, 10], "&Reverse order, the last page first"),
        ];
        let long = |number: u32| [number as u16, (number >> 16) as u16];
        let style = (WS_CHILD | WS_CAPTION | WS_DISABLED).0 | (DS_SETFONT | DS_FIXEDSYS) as u32;
        let mut tab: Vec<u16> = [[1, 0xffff], [0, 0], [0, 0], long(style)].concat();
        tab.extend([buttons.len() as u16, 0, 0, 287, 110, 0, 0]);
        tab.extend(say("Pages").encode_utf16().chain([0]));
        // The font: 8 points, as heavy as usual, in any alphabet.
        tab.extend([8, 400, 0x100]);
        tab.extend("MS Shell Dlg".encode_utf16().chain([0]));
        for (id, style, place, name) in buttons {
            tab.resize(tab.len().next_multiple_of(2), 0);
            tab.extend([[0, 0], [0, 0], long(style | (WS_CHILD | WS_VISIBLE).0)].concat());
            tab.extend(place);
            // The class of all buttons, and nothing behind the name.
            tab.extend([id, 0, 0xffff, 0x80]);
            tab.extend(say(name).encode_utf16().chain([0, 0]));
        }
        let two = |two: &[u16]| u32::from(two[0]) | u32::from(two.get(1).copied().unwrap_or_default()) << 16;
        tab.chunks(2).map(two).collect()
    }
}

/// Works the tab, which has a `Cell<Order>` as its own. What is chosen counts at once: after Cancel nobody asks.
unsafe extern "system" fn order(tab: HWND, message: u32, _: WPARAM, about: LPARAM) -> isize {
    // SAFETY: the page and the cell are there as long as the dialog; so below.
    unsafe {
        match message {
            WM_INITDIALOG => {
                let own = (*(about.0 as *const PROPSHEETPAGEW)).lParam.0;
                let Order { only, reversed } = (*(own as *const Cell<Order>)).get();
                let _ = CheckRadioButton(tab, ALL.into(), EVEN.into(), only.into());
                let _ = CheckDlgButton(tab, REVERSED.into(), DLG_BUTTON_CHECK_STATE(reversed.into()));
                SetWindowLongPtrW(tab, GWLP_USERDATA, own);
                1
            }
            WM_COMMAND => {
                let on = |button: u16| IsDlgButtonChecked(tab, button.into()) == BST_CHECKED.0;
                if let Some(order) = (GetWindowLongPtrW(tab, GWLP_USERDATA) as *const Cell<Order>).as_ref() {
                    let only = [ODD, EVEN].into_iter().find(|button| on(*button)).unwrap_or(ALL);
                    order.set(Order { only, reversed: on(REVERSED) });
                }
                1
            }
            _ => 0,
        }
    }
}

/// With what is to be printed, and which pages; none if nothing is.
type Answer = (Chosen, Option<Vec<u32>>);

/// Shows the dialog, and gives what is chosen there.
fn dialog(owner: HWND, mut before: Chosen, size: (f64, f64), pages: u32) -> Result<Answer> {
    if before.mode.is_empty() {
        before = Chosen::usual(owner);
    }
    let told = |what: &str, chosen: &Chosen| {
        use std::io::Write;
        let log = std::fs::OpenOptions::new().append(true).create(true).open("C:\\Users\\Public\\print.log");
        let mode = chosen.mode().map(|m| unsafe {
            let p = m.Anonymous1.Anonymous1;
            (m.dmSize, m.dmDriverExtra, m.dmFields.0, p.dmOrientation, p.dmPaperSize, p.dmPaperWidth, p.dmPaperLength)
        });
        if let Ok(mut log) = log {
            let _ = writeln!(log, "{what}: names {:?} len {} mode {mode:?}", chosen.printer(), chosen.mode.len());
        }
    };
    told("before", &before);
    let done = before.on(size);
    told(&format!("on {size:?} {done:?}"), &before);
    if let Some([printer, port]) = before.printer() {
        let known = papers(&printer, &port);
        told(&format!("papers {} {:?}", known.len(), known.iter().filter(|p| p.0 == 9).collect::<Vec<_>>()), &before);
    }
    let mut ranges = [PRINTPAGERANGE { nFromPage: 1, nToPage: pages }; 20];
    let given = |bytes: &[u8]| Memory::new(bytes).map(|memory| memory.0);
    let some = !before.mode.is_empty();
    let (own, mut template) = (Cell::new(Order { only: ALL, reversed: false }), Order::tab());
    let mut page = PROPSHEETPAGEW {
        dwSize: size_of::<PROPSHEETPAGEW>() as u32,
        dwFlags: PSP_DLGINDIRECT,
        // SAFETY: it only asks for this program's own.
        hInstance: unsafe { GetModuleHandleW(None)? }.into(),
        Anonymous1: PROPSHEETPAGEW_0 { pResource: template.as_mut_ptr().cast() },
        pfnDlgProc: Some(order),
        lParam: LPARAM((&raw const own) as isize),
        ..Default::default()
    };
    // SAFETY: what it points to is there as long as the dialog, which takes the page away.
    let mut tabs = [unsafe { CreatePropertySheetPageW(&mut page) }];
    let mut ask = PRINTDLGEXW {
        lStructSize: size_of::<PRINTDLGEXW>() as u32,
        hwndOwner: owner,
        hDevMode: if some { given(&before.mode)? } else { HGLOBAL::default() },
        hDevNames: if some { given(&before.names)? } else { HGLOBAL::default() },
        Flags: PD_USEDEVMODECOPIESANDCOLLATE | PD_NOSELECTION | PD_NOCURRENTPAGE | PD_HIDEPRINTTOFILE,
        nPageRanges: 1,
        nMaxPageRanges: ranges.len() as u32,
        lpPageRanges: ranges.as_mut_ptr(),
        nMinPage: 1,
        nMaxPage: pages,
        nCopies: 1,
        nPropertyPages: tabs.iter().filter(|tab| !tab.is_invalid()).count() as u32,
        lphPropertyPages: tabs.as_mut_ptr(),
        nStartPage: START_PAGE_GENERAL,
        ..Default::default()
    };
    // SAFETY: all it points to is there until it returns.
    unsafe { PrintDlgExW(&mut ask)? };
    let chosen = Chosen::take(&ask);
    told(&format!("after {}", ask.dwResultAction), &chosen);
    let wanted: Vec<_> = match ask.dwResultAction {
        PD_RESULT_PRINT if ask.Flags.contains(PD_PAGENUMS) => ranges[..ask.nPageRanges as usize]
            .iter()
            .flat_map(|range| range.nFromPage.min(range.nToPage)..=range.nFromPage.max(range.nToPage))
            .filter(|page| (1..=pages).contains(page))
            .collect(),
        PD_RESULT_PRINT => (1..=pages).collect(),
        PD_RESULT_CANCEL => return Ok((before, None)),
        // Closed after Apply: what was chosen is for the next time.
        _ => return Ok((chosen, None)),
    };
    Ok((chosen, Some(own.get().of(wanted))))
}

/// Brings sheets, each a PDF file with one page, to the printer.
fn bring(chosen: &Chosen, title: &str, sheets: &[Vec<u8>]) -> Result<()> {
    let ([printer, _], paper) = chosen.printer().zip(chosen.paper()).ok_or_else(Error::from_thread)?;
    // SAFETY: on a thread of its own, on which nothing else has COM; and what is made here stays here.
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        let ticket = SHCreateMemStream(None).ok_or_else(Error::from_thread)?;
        let provider = PTOpenProvider(&printer, 1)?;
        let mode = (chosen.mode.len() as u32, chosen.mode.as_ptr().cast());
        let done = PTConvertDevModeToPrintTicket(provider, mode.0, mode.1, kPTJobScope, &ticket);
        PTCloseProvider(provider)?;
        done?;
        ticket.Seek(0, STREAM_SEEK_SET, None)?;
        let factory: IPrintDocumentPackageTargetFactory =
            CoCreateInstance(&PrintDocumentPackageTargetFactory, None, CLSCTX_INPROC_SERVER)?;
        let job =
            factory.CreateDocumentPackageTargetForPrintJob(&printer, &HSTRING::from(title), None, &ticket)?;

        // Nothing of this is for a screen, so it needs no graphics card.
        let mut device = None;
        D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_WARP,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            None,
        )?;
        let device: IDXGIDevice = device.expect("a device").cast()?;
        let drawing: ID2D1Factory1 = D2D1CreateFactory(D2D1_FACTORY_TYPE_MULTI_THREADED, None)?;
        let drawing = drawing.CreateDevice(&device)?;
        let pictures: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let how = D2D1_PRINT_CONTROL_PROPERTIES {
            fontSubset: D2D1_PRINT_FONT_SUBSET_MODE_DEFAULT,
            // For what cannot be drawn any other way.
            rasterDPI: 300.,
            colorSpace: D2D1_COLOR_SPACE_SRGB,
        };
        let control = drawing.CreatePrintControl(&pictures, &job, Some(&how))?;
        let context = drawing.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
        let renderer = PdfCreateRenderer(&device)?;
        for sheet in sheets {
            let page = first_page(sheet)?.0;
            let size = page.Size()?;
            let list = context.CreateCommandList()?;
            context.SetTarget(&list);
            context.BeginDraw();
            context.SetTransform(&placed((size.Width, size.Height), (paper.width, paper.height)));
            let drawn = renderer.RenderPageToDeviceContext(&page, &context, None);
            context.EndDraw(None, None)?;
            drawn?;
            list.Close()?;
            control.AddPage(&list, paper, None, None, None)?;
        }
        control.Close()
    }
}

/// A page on paper: as large as it is and in the same place, unless the paper has another size. Then it is
/// in the middle of that, and smaller if need be.
fn placed(page: (f32, f32), paper: (f32, f32)) -> Matrix3x2 {
    // The names of papers stand for sizes that differ by a dot or two.
    const SAME: f32 = 3.;
    if (page.0 - paper.0).abs() < SAME && (page.1 - paper.1).abs() < SAME {
        return Matrix3x2::identity();
    }
    let scale = (paper.0 / page.0).min(paper.1 / page.1).min(1.);
    Matrix3x2 {
        M11: scale,
        M12: 0.,
        M21: 0.,
        M22: scale,
        M31: (paper.0 - page.0 * scale) / 2.,
        M32: (paper.1 - page.1 * scale) / 2.,
    }
}

/// The first page of a PDF file, and how many there are. It waits, so not on the thread with the windows.
pub fn first_page(pdf: &[u8]) -> Result<(windows::Data::Pdf::PdfPage, u32)> {
    // SAFETY: the stream has a copy.
    let stream = unsafe {
        let stream = SHCreateMemStream(Some(pdf)).ok_or_else(Error::from_thread)?;
        CreateRandomAccessStreamOverStream::<_, windows::Storage::Streams::IRandomAccessStream>(
            &stream,
            BSOS_DEFAULT,
        )?
    };
    let document = PdfDocument::LoadFromStreamAsync(&stream)?.join()?;
    Ok((document.GetPage(0)?, document.PageCount()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn odd_or_even_pages_and_the_last_one_first() {
        let of = |only, reversed| Order { only, reversed }.of(vec![2, 3, 4, 7]);
        assert_eq!(of(ALL, false), [2, 3, 4, 7]);
        assert_eq!(of(ODD, false), [3, 7]);
        assert_eq!(of(EVEN, true), [4, 2]);
        assert!(Order { only: EVEN, reversed: true }.of(vec![1]).is_empty());
    }

    #[test]
    fn a_printer_by_name() {
        let printer =
            Chosen { mode: Vec::new(), ..Chosen::named("Microsoft Print to PDF", "PORTPROMPT:").unwrap() };
        assert_eq!(printer.printer().unwrap(), ["Microsoft Print to PDF", "PORTPROMPT:"]);
        assert!(printer.mode().is_none());
        assert!(Chosen::named("No such printer", "LPT9:").is_none());
    }

    #[test]
    fn a_page_is_where_it_belongs() {
        let letter = (816., 1056.);
        assert_eq!(placed(letter, letter), Matrix3x2::identity());
        assert_eq!(placed((793.3, 1122.7), (793.7, 1122.5)), Matrix3x2::identity());
        let small = placed(letter, (408., 1056.));
        assert_eq!((small.M11, small.M31, small.M32), (0.5, 0., 264.));
        let large = placed((400., 400.), letter);
        assert_eq!((large.M11, large.M31, large.M32), (1., 208., 328.));
    }
}
