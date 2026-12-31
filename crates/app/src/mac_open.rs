//! Books that are double-clicked in the Finder or dropped on the Dock icon.
//!
//! macOS hands them to the delegate of the application. That is winit's, which ignores them and
//! cannot be replaced, so the missing method is added to its class. If anything is not as
//! expected, nothing is changed: StoryLoom starts, and books open from inside.
#![allow(unsafe_code)] // Only the Objective-C runtime can add a method to a class.

use std::{
    ffi::{CStr, OsStr, c_char, c_void},
    os::unix::ffi::OsStrExt,
    panic::catch_unwind,
    ptr::null,
};

type Id = *const c_void;

#[link(name = "objc")]
unsafe extern "C" {
    fn objc_getClass(name: *const c_char) -> Id;
    fn object_getClass(object: Id) -> Id;
    fn sel_registerName(name: *const c_char) -> Id;
    /// Has to be called with the types of the method it stands for.
    fn objc_msgSend();
    /// Does nothing if the class has the method already.
    fn class_addMethod(class: Id, name: Id, method: OpenUrls, types: *const c_char) -> i8;
}
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFNotificationCenterGetLocalCenter() -> Id;
    fn CFNotificationCenterAddObserver(
        center: Id,
        observer: Id,
        callback: extern "C" fn(Id, Id, Id, Id, Id),
        name: Id,
        object: Id,
        behaviour: isize,
    );
    fn CFStringCreateWithCString(allocator: Id, text: *const c_char, encoding: u32) -> Id;
    fn CFStringGetCString(string: Id, buffer: *mut c_char, size: isize, encoding: u32) -> u8;
    fn CFArrayGetCount(array: Id) -> isize;
    fn CFArrayGetValueAtIndex(array: Id, index: isize) -> Id;
    fn CFURLCopyFileSystemPath(url: Id, style: isize) -> Id;
    fn CFRelease(object: Id);
}
const UTF_8: u32 = 0x0800_0100;
const POSIX: isize = 0;
const AT_ONCE: isize = 4;

type OpenUrls = extern "C" fn(Id, Id, Id, Id);

/// To be called on the main thread before the window library starts. winit makes its delegate
/// just before the application finishes launching, and the first book arrives just after that.
pub fn listen() {
    // SAFETY: the types are those of CFNotificationCenter.h and CFString.h; the observer may
    // be null, and the name lives as long as the program.
    unsafe {
        let name = c"NSApplicationWillFinishLaunchingNotification";
        let name = CFStringCreateWithCString(null(), name.as_ptr(), UTF_8);
        let center = CFNotificationCenterGetLocalCenter();
        if !name.is_null() && !center.is_null() {
            CFNotificationCenterAddObserver(center, null(), launching, name, null(), AT_ONCE);
        }
    }
}

extern "C" fn launching(_: Id, _: Id, _: Id, _: Id, _: Id) {
    // SAFETY: AppKit posts the notification on the main thread. Every pointer is checked before
    // it is used, `objc_msgSend` has the types of the three methods, and the added method has
    // those of `application:openURLs:`: no result, self, selector and two objects.
    unsafe {
        let get: extern "C" fn(Id, Id) -> Id = std::mem::transmute(objc_msgSend as *const c_void);
        let set: extern "C" fn(Id, Id, Id) = std::mem::transmute(objc_msgSend as *const c_void);
        let class = objc_getClass(c"NSApplication".as_ptr());
        if class.is_null() {
            return;
        }
        let app = get(class, sel_registerName(c"sharedApplication".as_ptr()));
        if app.is_null() {
            return;
        }
        let delegate = get(app, sel_registerName(c"delegate".as_ptr()));
        if delegate.is_null() {
            return;
        }
        let name = sel_registerName(c"application:openURLs:".as_ptr());
        if class_addMethod(object_getClass(delegate), name, open_urls, c"v@:@@".as_ptr()) != 0 {
            // AppKit may have noted what the delegate can do when it was set.
            set(app, sel_registerName(c"setDelegate:".as_ptr()), delegate);
        }
    }
}

/// `- (void)application:(NSApplication *)app openURLs:(NSArray<NSURL *> *)urls`
extern "C" fn open_urls(_delegate: Id, _name: Id, _app: Id, urls: Id) {
    // A panic must not reach Objective-C.
    _ = catch_unwind(|| {
        if urls.is_null() {
            return;
        }
        // SAFETY: AppKit passes an array of URLs, which stay valid during this call; NSArray and
        // NSURL are the same objects as CFArray and CFURL.
        let count = unsafe { CFArrayGetCount(urls) };
        for i in 0..count {
            if let Some(path) = unsafe { path_of(CFArrayGetValueAtIndex(urls, i)) } {
                crate::INBOX.deliver(OsStr::from_bytes(&path).into());
            }
        }
    });
}

/// The path as the file dialog gives it, with "ş" as one letter if the file has it so. The
/// call for file system paths would take it apart, and the book would be twice in the list.
///
/// # Safety
/// `url` is null or a valid CFURL.
unsafe fn path_of(url: Id) -> Option<Vec<u8>> {
    if url.is_null() {
        return None;
    }
    // More than the longest path of macOS.
    let mut buffer = [0; 4096];
    // SAFETY: the buffer is as long as it says and ends with a zero if the call succeeds; the
    // copied string is released once.
    unsafe {
        let path = CFURLCopyFileSystemPath(url, POSIX);
        if path.is_null() {
            return None;
        }
        let fits = CFStringGetCString(path, buffer.as_mut_ptr(), buffer.len() as isize, UTF_8) != 0;
        CFRelease(path);
        fits.then(|| CStr::from_ptr(buffer.as_ptr()).to_bytes().to_vec())
    }
}
