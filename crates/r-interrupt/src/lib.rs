/// Run in a short-lived copy of the desktop executable. Attaching the UI
/// itself would detach its terminal and race other concurrent R sessions.
#[cfg(windows)]
#[allow(unsafe_code)]
pub fn r_interrupt_helper() -> Option<std::process::ExitCode> {
    let pid = std::env::var("FIGUREIDE_INTERRUPT_GROUP").ok()?.parse::<u32>().ok()?;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn FreeConsole() -> i32;
        fn AttachConsole(pid: u32) -> i32;
        fn GenerateConsoleCtrlEvent(event: u32, group: u32) -> i32;
    }
    // SAFETY: scalar Win32 arguments only. Never broadcast to group zero.
    let sent = unsafe {
        FreeConsole();
        pid != 0 && AttachConsole(pid) != 0 && GenerateConsoleCtrlEvent(1, pid) != 0
    };
    Some(if sent { std::process::ExitCode::SUCCESS } else { std::process::ExitCode::FAILURE })
}
