//! Asks the operating system to refuse internet connections to this process, before anything
//! else runs. StoryLoom contains no networking code; this makes sure of it from the outside.
#![allow(unsafe_code)]

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Guard {
    /// The system refuses every internet connection of this process.
    Enforced,
    /// This system offers no such switch to normal programs (Windows), or it failed.
    Unavailable,
}

/// Linux: a seccomp filter that lets `socket()` fail for IPv4 and IPv6. Local sockets, which
/// the desktop needs for windows and file dialogs, keep working. The ways around `socket()` are
/// closed too: `io_uring`, and system calls by the numbers of 32-bit programs.
#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
pub fn block_network() -> Guard {
    use libc::{
        AF_INET, AF_INET6, EACCES, ENOSYS, PR_SET_NO_NEW_PRIVS, PR_SET_SECCOMP, SECCOMP_MODE_FILTER,
        SYS_io_uring_setup, SYS_socket,
    };
    use libc::{
        BPF_ABS, BPF_JEQ, BPF_JGE, BPF_JMP, BPF_K, BPF_LD, BPF_RET, BPF_W, SECCOMP_RET_ALLOW,
        SECCOMP_RET_ERRNO,
    };
    /// The processor as linux/audit.h numbers it.
    const ARCH: u32 = if cfg!(target_arch = "x86_64") { 0xC000_003E } else { 0xC000_00B7 };
    /// From here on the numbers belong to the x32 variant of x86_64.
    const X32: u32 = 0x4000_0000;
    let op = |code: u32, k: u32, jt: u8, jf: u8| libc::sock_filter { code: code as u16, jt, jf, k };
    let load = |offset: u32| op(BPF_LD | BPF_W | BPF_ABS, offset, 0, 0);
    let equal = |k: u32, jt: u8, jf: u8| op(BPF_JMP | BPF_JEQ | BPF_K, k, jt, jf);
    // struct seccomp_data { int nr; u32 arch; u64 instruction_pointer; u64 args[6]; }
    // args[0] is the address family; both supported processors are little-endian.
    let mut filter = [
        load(4),
        equal(ARCH, 0, 8),
        load(0),
        op(BPF_JMP | BPF_JGE | BPF_K, X32, 6, 0),
        equal(SYS_io_uring_setup as u32, 6, 0),
        equal(SYS_socket as u32, 0, 3),
        load(16),
        equal(AF_INET as u32, 2, 0),
        equal(AF_INET6 as u32, 1, 0),
        op(BPF_RET | BPF_K, SECCOMP_RET_ALLOW, 0, 0),
        op(BPF_RET | BPF_K, SECCOMP_RET_ERRNO | EACCES as u32, 0, 0),
        op(BPF_RET | BPF_K, SECCOMP_RET_ERRNO | ENOSYS as u32, 0, 0),
    ];
    let program = libc::sock_fprog { len: filter.len() as u16, filter: filter.as_mut_ptr() };
    // SAFETY: plain prctl calls; `program` and `filter` outlive them.
    let ok = unsafe {
        libc::prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) == 0
            && libc::prctl(PR_SET_SECCOMP, SECCOMP_MODE_FILTER, &raw const program) == 0
    };
    if ok { Guard::Enforced } else { Guard::Unavailable }
}

/// macOS: the system's own "no internet" sandbox profile.
#[cfg(target_os = "macos")]
pub fn block_network() -> Guard {
    use std::ffi::{c_char, c_int};
    unsafe extern "C" {
        /// In C this is an array, so its address is the text.
        static kSBXProfileNoInternet: c_char;
        fn sandbox_init(profile: *const c_char, flags: u64, error: *mut *mut c_char) -> c_int;
    }
    const SANDBOX_NAMED: u64 = 1;
    let mut error = std::ptr::null_mut();
    // SAFETY: documented in sandbox_init(3); the profile name is a constant of libSystem. An
    // error message would leak once, which does not matter.
    let ok = unsafe { sandbox_init(&raw const kSBXProfileNoInternet, SANDBOX_NAMED, &raw mut error) == 0 };
    if ok { Guard::Enforced } else { Guard::Unavailable }
}

#[cfg(not(any(
    all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")),
    target_os = "macos"
)))]
pub fn block_network() -> Guard {
    Guard::Unavailable
}
