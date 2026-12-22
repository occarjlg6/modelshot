//! Whether somebody still reads what this program prints.

/// Whether the program that read the output, such as `head` or a pager, has
/// closed it. A write would tell as well, but a run prints nothing between two
/// requests, and each of them can cost money.
#[cfg(unix)]
pub fn gone() -> bool {
    use rustix::event::{PollFd, PollFlags, Timespec, poll};
    let out = std::io::stdout();
    // Linux tells it without a question. macOS answers only about what is asked.
    let mut asked = [PollFd::new(&out, PollFlags::OUT)];
    let at_once = Timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    let closed = PollFlags::ERR | PollFlags::HUP;
    poll(&mut asked, Some(&at_once)).is_ok() && asked[0].revents().intersects(closed)
}

/// Windows tells only when something is written.
#[cfg(not(unix))]
pub fn gone() -> bool {
    false
}
