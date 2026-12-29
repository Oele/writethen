//! The page in a window, shown by WebView2: the engine of Edge, which Windows 11 has and Windows 10 gets
//! with its updates.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use futures_channel::oneshot;
use serde_json::{Value, json};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::{
    AddScriptToExecuteOnDocumentCreatedCompletedHandler, CallDevToolsProtocolMethodCompletedHandler,
    ContextMenuRequestedEventHandler, CoreWebView2CustomSchemeRegistration, CoreWebView2EnvironmentOptions,
    CreateCoreWebView2ControllerCompletedHandler, CreateCoreWebView2EnvironmentCompletedHandler,
    DocumentTitleChangedEventHandler, NavigationCompletedEventHandler, NavigationStartingEventHandler,
    NewWindowRequestedEventHandler, PermissionRequestedEventHandler, PrintToPdfStreamCompletedHandler,
    ProcessFailedEventHandler, WebMessageReceivedEventHandler, WebResourceRequestedEventHandler, take_pwstr,
};
use windows::Win32::Foundation::{E_ABORT, E_POINTER, ERROR_FILE_NOT_FOUND, ERROR_PRODUCT_UNINSTALLED};
use windows::Win32::System::Com::IStream;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetFocus, SetFocus};
use windows::Win32::UI::Shell::SHCreateMemStream;
use windows::Win32::UI::WindowsAndMessaging::{
    IsChild, IsWindow, SPI_GETSCREENREADER, SetWindowTextW, SystemParametersInfoW,
};
use windows::core::{BOOL, Error, HSTRING, Interface, PCWSTR, PWSTR, Result, w};

use super::{Frame, dialogs, pause, spawn, turns};
use crate::page::{self, Response};
use crate::window::Window;

/// The first version with what is used here: `ICoreWebView2WebMessageReceivedEventArgs2` is the newest.
const OLDEST: &str = "113.0.1774.30";

#[derive(Clone)]
pub struct View {
    pub controller: ICoreWebView2Controller,
    environment: ICoreWebView2Environment10,
    page: ICoreWebView2,
    /// Who waits for an answer of the page.
    asked: Rc<RefCell<HashMap<usize, oneshot::Sender<Result<String>>>>>,
}

/// Where Microsoft has the program that installs it, which a user may do.
const GET: &str = "https://go.microsoft.com/fwlink/p/?LinkId=2124703";

/// Starts the engine, or finds the one that runs, not older than `oldest`. It keeps its files in `folder`.
async fn environment(folder: &Path, oldest: &str) -> Result<ICoreWebView2Environment10> {
    let options = CoreWebView2EnvironmentOptions::default();
    let scheme = CoreWebView2CustomSchemeRegistration::new(page::SCHEME.into());
    // SAFETY: nothing else has them yet.
    unsafe {
        options.set_target_compatible_browser_version(oldest.into());
        scheme.set_has_authority_component(true);
        scheme.set_treat_as_secure(true);
        // Else the page could not even ask itself anything.
        scheme.set_allowed_origins(vec![page::HOME.trim_end_matches('/').into()]);
        options.set_scheme_registrations(vec![Some(scheme.into())]);
        // After a fault nothing of the document goes to Microsoft.
        options.set_is_custom_crash_reporting_enabled(true);
    }
    let options: ICoreWebView2EnvironmentOptions = options.into();
    let (sender, receiver) = oneshot::channel();
    let handler = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(move |done, made| {
        let _ = sender.send(done.and_then(|()| made.ok_or_else(|| E_POINTER.into())));
        Ok(())
    }));
    // SAFETY: on the thread with the windows, as all of this.
    unsafe {
        CreateCoreWebView2EnvironmentWithOptions(None, &HSTRING::from(folder), &options, &handler)?;
    }
    let environment = receiver.await.map_err(|_| gone())??;
    // An older one starts as well, whatever the options say.
    let version = text(|text| unsafe { environment.BrowserVersionString(text) });
    let mut order = 0;
    // SAFETY: it only compares.
    unsafe { CompareBrowserVersions(&HSTRING::from(version), &HSTRING::from(oldest), &mut order)? };
    if order < 0 {
        return Err(ERROR_FILE_NOT_FOUND.to_hresult().into());
    }
    environment.cast()
}

fn gone() -> Error {
    E_ABORT.into()
}

/// Puts the page in a window. `script` runs before the page's own.
pub async fn begin(window: &Rc<Window>, script: &str) -> Result<()> {
    let environment = environment(&window.app.system.web, OLDEST).await?;
    let (sender, receiver) = oneshot::channel();
    let handler = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |done, made| {
        let _ = sender.send(done.and_then(|()| made.ok_or_else(|| E_POINTER.into())));
        Ok(())
    }));
    // SAFETY: what is asked of WebView2 here has no conditions beside the thread.
    unsafe {
        let options = environment.CreateCoreWebView2ControllerOptions()?;
        // It keeps nothing on the disk: that is for `Kept`.
        options.SetIsInPrivateModeEnabled(true)?;
        environment.CreateCoreWebView2ControllerWithOptions(window.hwnd, &options, &handler)?;
    }
    let controller = receiver.await.map_err(|_| gone())??;
    let page = unsafe { controller.CoreWebView2()? };
    if !window.guide {
        let [red, green, blue] = super::DESK;
        let colour = COREWEBVIEW2_COLOR { A: 255, R: red, G: green, B: blue };
        unsafe { controller.cast::<ICoreWebView2Controller2>()?.SetDefaultBackgroundColor(colour)? };
    }
    settings(&page)?;
    listen(window, &environment, &page)?;
    let (sender, receiver) = oneshot::channel();
    let handler = AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(move |done, _| {
        let _ = sender.send(done);
        Ok(())
    }));
    unsafe { page.AddScriptToExecuteOnDocumentCreated(&HSTRING::from(script), &handler)? };
    receiver.await.map_err(|_| gone())??;
    // It may have been closed meanwhile.
    if !unsafe { IsWindow(Some(window.hwnd)) }.as_bool() {
        return unsafe { controller.Close() };
    }
    window.view.replace(Some(View { controller, environment, page: page.clone(), asked: Rc::default() }));
    window.fill();
    window.focus();
    unsafe { page.Navigate(&HSTRING::from(window.home())) }
}

/// What a browser has round a page goes, with its keys: Ctrl+F and F5 are the page's or nobody's.
fn settings(page: &ICoreWebView2) -> Result<()> {
    unsafe {
        let settings: ICoreWebView2Settings8 = page.Settings()?.cast()?;
        settings.SetAreDevToolsEnabled(false)?;
        settings.SetIsStatusBarEnabled(false)?;
        settings.SetIsZoomControlEnabled(false)?;
        settings.SetAreBrowserAcceleratorKeysEnabled(false)?;
        settings.SetIsPinchZoomEnabled(false)?;
        settings.SetIsSwipeNavigationEnabled(false)?;
        // It offers to load the page anew.
        settings.SetIsBuiltInErrorPageEnabled(false)?;
        settings.SetIsGeneralAutofillEnabled(false)?;
        settings.SetIsPasswordAutosaveEnabled(false)?;
        // Which would ask Microsoft about addresses.
        settings.SetIsReputationCheckingRequired(false)
    }
}

/// A text that WebView2 gives.
fn text(get: impl FnOnce(*mut PWSTR) -> Result<()>) -> String {
    let mut text = PWSTR::null();
    if get(&mut text).is_ok() { take_pwstr(text) } else { String::new() }
}

/// What happens to a page goes to the document in it.
fn listen(window: &Rc<Window>, environment: &ICoreWebView2Environment10, page: &ICoreWebView2) -> Result<()> {
    let mut token = 0;
    let this = Rc::downgrade(window);
    let environment = environment.clone();
    let requested =
        WebResourceRequestedEventHandler::create(Box::new(move |_, about| match (this.upgrade(), about) {
            (Some(window), Some(about)) => serve(&window, &environment, about),
            _ => Ok(()),
        }));
    let this = Rc::downgrade(window);
    let starting = NavigationStartingEventHandler::create(Box::new(move |_, about| {
        let (Some(window), Some(about)) = (this.upgrade(), about) else { return Ok(()) };
        let address = text(|text| unsafe { about.Uri(text) });
        unsafe { about.SetCancel(!window.may_go(&address)) }
    }));
    let this = Rc::downgrade(window);
    let opening = NewWindowRequestedEventHandler::create(Box::new(move |_, about| {
        let (Some(window), Some(about)) = (this.upgrade(), about) else { return Ok(()) };
        let address = text(|text| unsafe { about.Uri(text) });
        spawn(async move { window.browse(&address) });
        unsafe { about.SetHandled(true) }
    }));
    // Its own menu would load the page anew and lose the document; in a field it is of use.
    let menu = ContextMenuRequestedEventHandler::create(Box::new(move |_, about| {
        let Some(about) = about else { return Ok(()) };
        let mut editable = false.into();
        unsafe {
            about.ContextMenuTarget()?.IsEditable(&mut editable)?;
            about.SetHandled(!editable.as_bool())
        }
    }));
    let asking = PermissionRequestedEventHandler::create(Box::new(move |_, about| {
        about.map_or(Ok(()), |about| unsafe { about.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY) })
    }));
    let hwnd = window.hwnd;
    let titled = DocumentTitleChangedEventHandler::create(Box::new(move |page, _| {
        let title = page.map(|page| text(|text| unsafe { page.DocumentTitle(text) })).unwrap_or_default();
        // Before the page has one it is its address.
        if title.is_empty() || title.starts_with(page::SCHEME) {
            return Ok(());
        }
        unsafe { SetWindowTextW(hwnd, &HSTRING::from(title)) }
    }));
    let this = Rc::downgrade(window);
    let failed = ProcessFailedEventHandler::create(Box::new(move |_, about| {
        let (Some(window), Some(about)) = (this.upgrade(), about) else { return Ok(()) };
        let mut kind = Default::default();
        unsafe { about.ProcessFailedKind(&mut kind)? };
        // Others start again by themselves, and one that is slow may come back.
        if [
            COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED,
            COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED,
        ]
        .contains(&kind)
        {
            spawn(window.page_is_gone());
        }
        Ok(())
    }));
    let this = Rc::downgrade(window);
    let completed = NavigationCompletedEventHandler::create(Box::new(move |_, _| {
        let this = this.clone();
        spawn(async move {
            // It has to have heard of the first time by then.
            pause(Duration::from_millis(700)).await;
            if let Some(window) = this.upgrade() {
                window.focus_anew();
            }
        });
        Ok(())
    }));
    let this = Rc::downgrade(window);
    let told = WebMessageReceivedEventHandler::create(Box::new(move |_, about| {
        let (Some(window), Some(about)) = (this.upgrade(), about) else { return Ok(()) };
        *window.app.system.dragged.borrow_mut() = Some(dropped(&about.cast()?)?);
        Ok(())
    }));
    unsafe {
        page.add_WebMessageReceived(&told, &mut token)?;
        page.add_WebResourceRequested(&requested, &mut token)?;
        page.AddWebResourceRequestedFilter(w!("*"), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)?;
        page.add_NavigationStarting(&starting, &mut token)?;
        page.add_NavigationCompleted(&completed, &mut token)?;
        page.add_NewWindowRequested(&opening, &mut token)?;
        page.cast::<ICoreWebView2_11>()?.add_ContextMenuRequested(&menu, &mut token)?;
        page.add_PermissionRequested(&asking, &mut token)?;
        page.add_DocumentTitleChanged(&titled, &mut token)?;
        page.add_ProcessFailed(&failed, &mut token)
    }
}

/// Where the files are that the page passes on.
fn dropped(about: &ICoreWebView2WebMessageReceivedEventArgs2) -> Result<Vec<PathBuf>> {
    unsafe {
        let (files, mut count) = (about.AdditionalObjects()?, 0);
        files.Count(&mut count)?;
        let file = |n| files.GetValueAtIndex(n)?.cast::<ICoreWebView2File>();
        (0..count).map(|n| file(n).map(|file| text(|text| file.Path(text)).into())).collect()
    }
}

/// Answers the page: with a file of its own, or with what the program does for it. What is elsewhere is
/// not there.
fn serve(
    window: &Rc<Window>,
    environment: &ICoreWebView2Environment10,
    about: ICoreWebView2WebResourceRequestedEventArgs,
) -> Result<()> {
    let request = unsafe { about.Request()? };
    let address = text(|text| unsafe { request.Uri(text) });
    let path = address.strip_prefix(page::HOME).unwrap_or("?");
    let Some(ask) = path.strip_prefix("host/").map(str::to_owned) else {
        return respond(environment, &about, Response::file(path));
    };
    // There is none when the page sends nothing.
    let body = unsafe { request.Content() }.ok().map(|body| read(&body)).transpose()?;
    let later = unsafe { about.GetDeferral()? };
    let (window, environment) = (window.clone(), environment.clone());
    spawn(async move {
        let answer = window.app.answer(Some(window.clone()), &ask, body.unwrap_or_default()).await;
        let done = respond(&environment, &about, answer).and_then(|()| unsafe { later.Complete() });
        if let Err(error) = done {
            eprintln!("writethen: an answer: {error}");
        }
    });
    Ok(())
}

fn respond(
    environment: &ICoreWebView2Environment10,
    about: &ICoreWebView2WebResourceRequestedEventArgs,
    answer: Response,
) -> Result<()> {
    let headers: Vec<_> = answer.headers().iter().map(|(name, value)| format!("{name}: {value}")).collect();
    let headers = HSTRING::from(headers.join("\r\n"));
    // Without any words here the page would wait for the answer for ever.
    let status = if answer.status < 400 { w!("OK") } else { w!("Refused") };
    unsafe {
        let bytes = SHCreateMemStream(Some(&answer.bytes));
        let answer =
            environment.CreateWebResourceResponse(bytes.as_ref(), answer.status as i32, status, &headers)?;
        about.SetResponse(&answer)
    }
}

/// All that a stream has.
pub fn read(stream: &IStream) -> Result<Vec<u8>> {
    let (mut bytes, mut part) = (Vec::new(), vec![0u8; 1 << 16]);
    loop {
        let mut count = 0;
        // SAFETY: `part` has the room that is told.
        unsafe { stream.Read(part.as_mut_ptr().cast(), part.len() as u32, Some(&mut count)) }.ok()?;
        if count == 0 {
            return Ok(bytes);
        }
        bytes.extend_from_slice(&part[..count as usize]);
    }
}

impl View {
    /// Asks the engine something as the tools for developers do.
    pub async fn call(&self, method: PCWSTR, about: &Value) -> std::result::Result<Value, String> {
        let (sender, receiver) = oneshot::channel();
        let (number, asked) = (turns::number(), self.asked.clone());
        asked.borrow_mut().insert(number, sender);
        let handler = CallDevToolsProtocolMethodCompletedHandler::create(Box::new(move |done, answer| {
            let sender = asked.borrow_mut().remove(&number);
            sender.map(|sender| sender.send(done.map(|()| answer)));
            Ok(())
        }));
        let about = HSTRING::from(about.to_string());
        let asked = unsafe { self.page.CallDevToolsProtocolMethod(method, &about, &handler) };
        asked.map_err(|error| error.to_string())?;
        let answer = receiver.await.map_err(|_| gone()).flatten().map_err(|error| error.to_string())?;
        serde_json::from_str(&answer).map_err(|error| error.to_string())
    }

    /// Lets the page work out an expression, and waits for it if it is a promise: its value.
    pub async fn run(&self, script: &str) -> std::result::Result<Value, String> {
        // `ExecuteScript` waits for no promise.
        let about = json!({ "expression": script, "awaitPromise": true, "returnByValue": true });
        let mut answer = self.call(w!("Runtime.evaluate"), &about).await?;
        match answer.get("exceptionDetails") {
            Some(wrong) => {
                let what = wrong.pointer("/exception/description").unwrap_or(&wrong["text"]);
                Err(what.as_str().unwrap_or_default().to_owned())
            }
            None => Ok(answer["result"]["value"].take()),
        }
    }

    /// What the page shows for paper of this size in points, as a PDF file.
    pub async fn pdf(&self, (width, height): (f64, f64)) -> Result<Vec<u8>> {
        let (sender, receiver) = oneshot::channel();
        let handler = PrintToPdfStreamCompletedHandler::create(Box::new(move |done, file| {
            let _ = sender.send(done.and_then(|()| read(&file.ok_or_else(|| Error::from(E_POINTER))?)));
            Ok(())
        }));
        unsafe {
            let how = self.environment.CreatePrintSettings()?;
            how.SetPageWidth(width / 72.)?;
            how.SetPageHeight(height / 72.)?;
            for set in [
                ICoreWebView2PrintSettings::SetMarginTop,
                ICoreWebView2PrintSettings::SetMarginBottom,
                ICoreWebView2PrintSettings::SetMarginLeft,
                ICoreWebView2PrintSettings::SetMarginRight,
            ] {
                set(&how, 0.)?;
            }
            how.SetShouldPrintBackgrounds(true)?;
            how.SetShouldPrintHeaderAndFooter(false)?;
            self.page.cast::<ICoreWebView2_16>()?.PrintToPdfStream(&how, &handler)?;
        }
        receiver.await.map_err(|_| gone())?
    }

    /// Ends it, and what still waits for its answers: WebView2 leaves that alone.
    pub fn close(&self) {
        let _ = unsafe { self.controller.Close() };
        drop(self.asked.take());
    }
}

/// Whether that is what is wrong when WebView2 is not there, or only an older one.
fn is_missing(error: &Error) -> bool {
    [ERROR_FILE_NOT_FOUND, ERROR_PRODUCT_UNINSTALLED].map(|code| code.to_hresult()).contains(&error.code())
}

/// Says why a window has no page.
pub async fn tell(window: &Rc<Window>, error: &Error) {
    if !is_missing(error) {
        let what = format!("Microsoft Edge WebView2 does not start: {}", error.message());
        return dialogs::tell(Some(window), "WriteThen cannot show this window.", &what).await;
    }
    // Once is enough when more windows open.
    if window.app.system.missing.replace(true) {
        return;
    }
    let more = "This part of Windows is not on this computer, or only an old version of it. Once it is \
                installed, start WriteThen again.";
    let question = "WriteThen needs Microsoft Edge WebView2.";
    if dialogs::ask(window, question, more, "_Download from Microsoft").await {
        window.browse(GET);
    }
}

impl Frame {
    /// Gives the page the room that the window has.
    pub fn fill(&self) {
        if let Some(view) = &*self.view.borrow() {
            let _ = unsafe { view.controller.SetBounds(self.inside()) };
        }
    }

    /// Gives the page the keyboard, if the window has it. That may be before the window is in front: Windows does
    /// not tell it again then.
    pub fn focus(&self) {
        // SAFETY: it only asks.
        let has_it = unsafe { GetFocus() } == self.hwnd;
        if let Some(view) = self.view.borrow().as_ref().filter(|_| has_it) {
            let _ = unsafe { view.controller.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC) };
        }
    }

    /// Takes the keyboard from the page and gives it back, for a screen reader. NVDA cannot reach into a program that
    /// has just been started, as WebView2 has, and reads the page in another way then, one step behind with each
    /// key, until the keyboard comes there anew.
    pub(super) fn focus_anew(&self) {
        // SAFETY: it asks, and moves the keyboard between this window and what is in it.
        unsafe {
            let mut read = BOOL(0);
            let about = Some((&raw mut read).cast());
            let _ = SystemParametersInfoW(SPI_GETSCREENREADER, 0, about, Default::default());
            if read.as_bool() && IsChild(self.hwnd, GetFocus()).as_bool() {
                let _ = SetFocus(Some(self.hwnd));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_old_webview2_is_as_good_as_none() {
        let _alone = turns::ALONE.lock();
        super::super::prepare();
        let there: Rc<RefCell<Vec<_>>> = Rc::default();
        let told = there.clone();
        spawn(async move {
            let folder = std::env::temp_dir().join("WriteThen WebView2");
            for oldest in [OLDEST, "9999.0.0.0"] {
                let done = environment(&folder, oldest).await.map(|_| ()).map_err(|error| is_missing(&error));
                told.borrow_mut().push(done);
            }
        });
        turns::until(|| there.borrow().len() == 2);
        assert_eq!(*there.borrow(), [Ok(()), Err(true)]);
    }
}
