//! The processes and the clipboard of Windows, for the checks.

use windows::Win32::Foundation::{CloseHandle, HANDLE, HGLOBAL};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_TERMINATE, TerminateProcess};

const UNICODE_TEXT: u32 = 13;

pub fn children(parent: u32) -> Vec<u32> {
    let mut found = Vec::new();
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    // SAFETY: the entry carries its size, and the snapshot is closed once.
    unsafe {
        let snapshot =
            CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).expect("a list of processes");
        let mut next = Process32FirstW(snapshot, &mut entry);
        while next.is_ok() {
            if entry.th32ParentProcessID == parent {
                found.push(entry.th32ProcessID);
            }
            next = Process32NextW(snapshot, &mut entry);
        }
        let _ = CloseHandle(snapshot);
    }
    found
}

pub fn kill(process: u32) {
    // SAFETY: only children of this program are passed, and the handle is closed once.
    unsafe {
        if let Ok(handle) = OpenProcess(PROCESS_TERMINATE, false, process) {
            let _ = TerminateProcess(handle, 1);
            let _ = CloseHandle(handle);
        }
    }
}

pub fn clipboard_text() -> String {
    // SAFETY: the text is read while the clipboard is open, up to its zero.
    unsafe {
        if OpenClipboard(None).is_err() {
            return String::new();
        }
        let text = GetClipboardData(UNICODE_TEXT).map(|data| {
            let start = GlobalLock(HGLOBAL(data.0)).cast::<u16>();
            let text = windows::core::PCWSTR(start).to_string().unwrap_or_default();
            let _ = GlobalUnlock(HGLOBAL(data.0));
            text
        });
        let _ = CloseClipboard();
        text.unwrap_or_default()
    }
}

pub fn set_clipboard_text(text: &str) {
    let text: Vec<u16> = text.encode_utf16().chain([0]).collect();
    // SAFETY: the memory has room for the text, and the clipboard takes it over.
    unsafe {
        if OpenClipboard(None).is_err() {
            return;
        }
        let _ = EmptyClipboard();
        if let Ok(memory) = GlobalAlloc(GMEM_MOVEABLE, text.len() * 2) {
            let start = GlobalLock(memory).cast::<u16>();
            start.copy_from_nonoverlapping(text.as_ptr(), text.len());
            let _ = GlobalUnlock(memory);
            let _ = SetClipboardData(UNICODE_TEXT, Some(HANDLE(memory.0)));
        }
        let _ = CloseClipboard();
    }
}
