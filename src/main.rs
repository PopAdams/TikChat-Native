#![windows_subsystem = "windows"]
mod audio;
mod live;
mod model;
mod options;
mod paint;
mod storage;
#[cfg(test)]
mod test;
mod ui;
mod window;
fn main() -> windows::core::Result<()> {
    std::panic::set_hook(Box::new(|_| storage::log("unexpected_exit")));
    unsafe { window::run() }
}
