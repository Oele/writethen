//! The one thread that has the windows: what waits for something (`async`) gets its turns between the
//! messages of Windows. All of it comes to a window that nobody sees, so that it goes on while a dialog
//! has a loop for messages of its own.

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::future::{Future, poll_fn};
use std::pin::{Pin, pin};
use std::sync::Arc;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::task::{Context, Poll, Wake, Waker};
use std::thread;
use std::time::Duration;

use futures_channel::oneshot;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, HWND_MESSAGE, KillTimer, MSG,
    PostMessageW, RegisterClassW, SetTimer, TranslateMessage, WM_APP, WM_TIMER, WNDCLASSW,
};
use windows::core::w;

/// The turn of a task, by its number.
const TURN: u32 = WM_APP;
/// Something that is to be done when no task has its turn.
const APART: u32 = WM_APP + 1;

#[derive(Default)]
struct Task {
    /// It is not here while it has its turn.
    future: Option<Pin<Box<dyn Future<Output = ()>>>>,
    /// It was woken during that.
    again: bool,
}

thread_local! {
    static OWN: OnceCell<HWND> = const { OnceCell::new() };
    static TASKS: RefCell<HashMap<usize, Task>> = RefCell::default();
    static TIMES: RefCell<HashMap<usize, oneshot::Sender<()>>> = RefCell::default();
    static WORK: RefCell<VecDeque<Box<dyn FnOnce()>>> = RefCell::default();
    static NUMBER: Cell<usize> = const { Cell::new(1) };
}
/// The same window, for other threads.
static POST: AtomicIsize = AtomicIsize::new(0);
/// For tests, which have a thread each: only one can be that with the windows.
#[cfg(test)]
pub static ALONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The window that nobody sees.
pub fn window() -> HWND {
    OWN.with(|own| {
        *own.get_or_init(|| {
            let class = WNDCLASSW {
                lpfnWndProc: Some(heard),
                lpszClassName: w!("WriteThen.Turns"),
                ..Default::default()
            };
            // SAFETY: `heard` is there as long as the program.
            let window = unsafe {
                RegisterClassW(&class);
                CreateWindowExW(
                    Default::default(),
                    class.lpszClassName,
                    None,
                    Default::default(),
                    0,
                    0,
                    0,
                    0,
                    Some(HWND_MESSAGE),
                    None,
                    None,
                    None,
                )
            };
            let window = window.expect("a window for messages");
            POST.store(window.0 as isize, Ordering::Release);
            window
        })
    })
}

fn post(message: u32, number: usize) {
    let window = HWND(POST.load(Ordering::Acquire) as _);
    // SAFETY: it only puts numbers in a queue. It fails when the program ends.
    let _ = unsafe { PostMessageW(Some(window), message, WPARAM(number), LPARAM(0)) };
}

/// One that nothing else has.
pub fn number() -> usize {
    NUMBER.replace(NUMBER.get() + 1)
}

struct Turn(usize);

impl Wake for Turn {
    fn wake(self: Arc<Self>) {
        post(TURN, self.0);
    }
}

unsafe extern "system" fn heard(window: HWND, message: u32, first: WPARAM, second: LPARAM) -> LRESULT {
    match message {
        TURN => turn(first.0),
        APART => {
            if let Some(work) = WORK.with_borrow_mut(VecDeque::pop_front) {
                work();
            }
        }
        WM_TIMER => {
            // SAFETY: the timer is this window's.
            let _ = unsafe { KillTimer(Some(window), first.0) };
            if let Some(time) = TIMES.with_borrow_mut(|times| times.remove(&first.0)) {
                let _ = time.send(());
            }
        }
        // SAFETY: with what Windows has given.
        _ => return unsafe { DefWindowProcW(window, message, first, second) },
    }
    LRESULT(0)
}

fn turn(number: usize) {
    let Some(mut future) = TASKS.with_borrow_mut(|tasks| {
        let task = tasks.get_mut(&number)?;
        task.again = task.future.is_none();
        task.future.take()
    }) else {
        return;
    };
    let waker = Waker::from(Arc::new(Turn(number)));
    let done = future.as_mut().poll(&mut Context::from_waker(&waker)).is_ready();
    let over = TASKS.with_borrow_mut(|tasks| {
        if done {
            return tasks.remove(&number);
        }
        let task = tasks.get_mut(&number)?;
        task.future = Some(future);
        if task.again {
            post(TURN, number);
        }
        None
    });
    // What a task leaves may start another one.
    drop(over);
}

pub fn spawn(future: impl Future<Output = ()> + 'static) {
    window();
    let number = number();
    let task = Task { future: Some(Box::pin(future)), again: false };
    TASKS.with_borrow_mut(|tasks| tasks.insert(number, task));
    post(TURN, number);
}

/// Passes the messages of Windows on until it is `done`, and then drops what still waits.
pub fn until(done: impl Fn() -> bool) {
    let mut message = MSG::default();
    // SAFETY: each message goes where it is meant for.
    while !done() && unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {
        unsafe {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    drop(TASKS.take());
    drop(WORK.take());
}

pub async fn pause(time: Duration) {
    let (sender, receiver) = oneshot::channel();
    let number = number();
    TIMES.with_borrow_mut(|times| times.insert(number, sender));
    // SAFETY: `heard` gets its message.
    unsafe { SetTimer(Some(window()), number, time.as_millis() as u32, None) };
    let _ = receiver.await;
}

/// What comes of it, or nothing if that takes longer.
pub async fn within<T>(time: Duration, future: impl Future<Output = T>) -> Option<T> {
    let (mut future, mut late) = (pin!(future), pin!(pause(time)));
    poll_fn(|context| match future.as_mut().poll(context) {
        Poll::Ready(done) => Poll::Ready(Some(done)),
        Poll::Pending => late.as_mut().poll(context).map(|()| None),
    })
    .await
}

/// Does what waits for the disk where it holds up no window.
pub async fn aside<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    let (sender, receiver) = oneshot::channel();
    thread::spawn(move || drop(sender.send(work())));
    receiver.await.ok()
}

/// Does what has a loop for messages of its own, as dialogs do: not in the turn of a task, nor while
/// WebView2 waits for an answer.
pub async fn apart<T: 'static>(work: impl FnOnce() -> T + 'static) -> Option<T> {
    let (sender, receiver) = oneshot::channel();
    WORK.with_borrow_mut(|list| list.push_back(Box::new(move || drop(sender.send(work())))));
    window();
    post(APART, 0);
    receiver.await.ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    #[test]
    fn tasks_take_turns() {
        let _alone = ALONE.lock();
        let told: Rc<RefCell<Vec<&str>>> = Rc::default();
        let (one, two) = (told.clone(), told.clone());
        spawn(async move {
            one.borrow_mut().push("one");
            pause(Duration::from_millis(60)).await;
            assert_eq!(aside(|| 1 + 1).await, Some(2));
            assert_eq!(within(Duration::from_millis(20), pause(Duration::from_secs(9))).await, None);
            // A task goes on while another has a loop of its own in between.
            let inner = one.clone();
            let nested = move || {
                let start = std::time::Instant::now();
                until_some(|| inner.borrow().len() > 2 || start.elapsed() > Duration::from_secs(9));
            };
            one.borrow_mut().push("three");
            let within_it = one.clone();
            spawn(async move { within_it.borrow_mut().push("four") });
            apart(nested).await;
            one.borrow_mut().push("five");
        });
        spawn(async move { two.borrow_mut().push("two") });
        let last = told.clone();
        until(|| last.borrow().last() == Some(&"five"));
        assert_eq!(*told.borrow(), ["one", "two", "three", "four", "five"]);
    }

    /// A loop as a dialog has it, which drops nothing.
    fn until_some(done: impl Fn() -> bool) {
        let mut message = MSG::default();
        // SAFETY: as in `until`.
        while !done() && unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {
            unsafe { DispatchMessageW(&message) };
        }
    }
}
