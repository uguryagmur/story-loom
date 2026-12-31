//! StoryLoom cannot open an internet connection, even if some code in it tried to.
//! Only addresses of this computer are used here.
#![cfg(any(target_os = "linux", target_os = "macos"))]
#![allow(unsafe_code)]

use std::{
    io::ErrorKind,
    net::{TcpListener, TcpStream, UdpSocket},
    os::unix::net::UnixStream,
};
use storyloom::guard::{Guard, block_network};

#[test]
fn the_guard_refuses_the_internet_and_nothing_else() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let here = listener.local_addr().unwrap();
    TcpStream::connect(here).expect("before the guard a connection works");

    assert_eq!(block_network(), Guard::Enforced);

    let refused = |r: std::io::Result<()>| assert_eq!(r.unwrap_err().kind(), ErrorKind::PermissionDenied);
    refused(TcpStream::connect(here).map(drop));
    refused(TcpStream::connect(("::1", here.port())).map(drop));
    refused(UdpSocket::bind("127.0.0.1:0").and_then(|s| s.send_to(b"?", here)).map(drop));
    // The desktop needs these for windows and file dialogs.
    UnixStream::pair().expect("local sockets still work");
    #[cfg(target_os = "linux")]
    no_way_around();
}

/// Sockets can be opened without the system call `socket` of 64-bit programs.
#[cfg(target_os = "linux")]
fn no_way_around() {
    let error = |result: i64| (result, std::io::Error::last_os_error().raw_os_error());
    let mut settings = [0_u8; 120];
    // SAFETY: the kernel writes at most the 120 bytes of its io_uring_params.
    let ring = error(unsafe { libc::syscall(libc::SYS_io_uring_setup, 1, settings.as_mut_ptr()) });
    assert_eq!(ring, (-1, Some(libc::ENOSYS)));
    #[cfg(target_arch = "x86_64")]
    {
        // SAFETY: opens a socket, or fails.
        let x32 = error(unsafe { libc::syscall(0x4000_0000 | libc::SYS_socket, libc::AF_INET, 1, 0) });
        assert_eq!(x32, (-1, Some(libc::EACCES)));
        // Only where the kernel knows 32-bit programs; elsewhere the instruction ends the process.
        if std::path::Path::new("/proc/sys/abi/vsyscall32").exists() {
            let mut result = 20_i64; // getpid
            // SAFETY: getpid takes nothing and changes nothing but the result.
            unsafe {
                std::arch::asm!("int 0x80", inout("rax") result, out("r8") _, out("r9") _, out("r10") _, out("r11") _);
            }
            assert_eq!(result as i32, -libc::EACCES);
        }
    }
}

#[cfg(target_os = "linux")]
mod real_program {
    use super::*;
    use std::{
        fs,
        io::{BufRead, BufReader},
        os::unix::net::UnixListener,
        path::Path,
        process::{Child, Command, Stdio},
        time::{Duration, Instant},
    };
    use tempfile::TempDir;

    /// Ends with the test, also when the test fails.
    struct Running(Child);
    impl Drop for Running {
        fn drop(&mut self) {
            _ = self.0.kill();
            _ = self.0.wait();
        }
    }

    /// The program as it is shipped, with a home of its own and no screen yet.
    fn storyloom(home: &Path) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_storyloom"));
        for name in ["DISPLAY", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "XAUTHORITY"] {
            command.env_remove(name);
        }
        command
            .env("HOME", home)
            .env("XDG_RUNTIME_DIR", home)
            .env("STORYLOOM_DATA", home.join("data"))
            .env("DBUS_SESSION_BUS_ADDRESS", "unix:path=/nowhere")
            .env("LIBGL_ALWAYS_SOFTWARE", "1");
        command
    }
    fn until(what: &str, mut done: impl FnMut() -> bool) {
        let start = Instant::now();
        while !done() {
            assert!(start.elapsed() < Duration::from_secs(30), "waiting for: {what}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    /// A screen in memory; its name is what `DISPLAY` needs.
    fn screen() -> Option<(Running, String)> {
        let mut xvfb = Command::new("Xvfb");
        xvfb.args(["-displayfd", "1", "-noreset", "-screen", "0", "1280x820x24"]);
        let started = xvfb.stdout(Stdio::piped()).stderr(Stdio::null()).spawn();
        if started.as_ref().is_err_and(|e| e.kind() == ErrorKind::NotFound) {
            return None;
        }
        let mut child = Running(started.unwrap());
        let mut number = String::new();
        BufReader::new(child.0.stdout.take().unwrap()).read_line(&mut number).unwrap();
        Some((child, format!(":{}", number.trim())))
    }

    /// Every thread has the filter, and no open file is an internet socket.
    fn is_offline(program: &Running) {
        let process = Path::new("/proc").join(program.0.id().to_string());
        for thread in fs::read_dir(process.join("task")).unwrap() {
            // A thread may end while we look.
            let Ok(status) = fs::read_to_string(thread.unwrap().path().join("status")) else { continue };
            assert!(status.contains("\nSeccomp:\t2\n"), "a thread without the guard:\n{status}");
        }
        let mut internet = String::new();
        for table in ["tcp", "tcp6", "udp", "udp6", "raw", "raw6"] {
            internet += &fs::read_to_string(process.join("net").join(table)).unwrap_or_default();
        }
        for file in fs::read_dir(process.join("fd")).unwrap() {
            let Ok(target) = fs::read_link(file.unwrap().path()) else { continue };
            let target = target.to_string_lossy();
            if let Some(socket) = target.strip_prefix("socket:[").and_then(|t| t.strip_suffix(']')) {
                let known = internet.lines().any(|l| l.split_whitespace().nth(9) == Some(socket));
                assert!(!known, "an internet socket is open");
            }
        }
    }

    /// The window system can live on another computer, and libX11 connects to it over TCP. That
    /// makes the program itself try, with code that is really in it.
    #[test]
    fn storyloom_does_not_reach_a_screen_over_tcp() {
        // Screen n listens on port 6000 + n.
        let (screen, listener) = (100..200)
            .find_map(|n| Some((n, TcpListener::bind(("127.0.0.1", 6000 + n)).ok()?)))
            .expect("a free port");
        listener.set_nonblocking(true).unwrap();
        let home = TempDir::new().unwrap();

        let mut command = storyloom(home.path());
        command.env("DISPLAY", format!("127.0.0.1:{screen}")).stderr(Stdio::null());
        let mut program = Running(command.spawn().unwrap());
        let mut ended = None;
        until("the program gives up or connects", || {
            ended = program.0.try_wait().unwrap();
            let connected = listener.accept();
            assert_eq!(connected.unwrap_err().kind(), ErrorKind::WouldBlock, "StoryLoom has connected");
            ended.is_some()
        });
        assert!(!ended.unwrap().success(), "there is no other screen");
    }

    #[test]
    fn storyloom_is_guarded_while_a_book_is_open() {
        let home = TempDir::new().unwrap();
        let book = home.path().join("Kış Güneşi.loom");
        let mut content = storyloom::sample::book();
        loom_core::store::BookFile::create(&book, &mut content, None, false).unwrap();
        let mut command = storyloom(home.path());
        command.arg(&book);

        if let Some((_screen, name)) = screen() {
            let mut program = Running(command.env("DISPLAY", name).spawn().unwrap());
            until("the book is in the list of the first screen", || {
                assert_eq!(program.0.try_wait().unwrap(), None, "the program has ended");
                let settings = fs::read_to_string(home.path().join("data/settings.json"));
                settings.is_ok_and(|s| s.contains("Kış Güneşi.loom"))
            });
            is_offline(&program);
        } else {
            assert!(std::env::var_os("CI").is_none(), "Xvfb is missing, so no book can be opened");
            // A screen that never answers holds the program where it asks for a window.
            let silent = UnixListener::bind(home.path().join("silent")).unwrap();
            let program = Running(command.env("WAYLAND_DISPLAY", "silent").spawn().unwrap());
            let _asks = silent.accept().unwrap();
            is_offline(&program);
        }
    }
}
