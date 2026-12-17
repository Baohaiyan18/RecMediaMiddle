//! Địa chỉ backtrace trong file crash và giải mã lại trên máy dev.
//!
//! Máy khách không có PDB nên backtrace của std chỉ là `<unknown>`. File crash ghi thêm
//! từng frame dạng `middle-control.exe+0x<RVA>` (không phụ thuộc ASLR). Trên máy dev, đặt
//! exe và PDB của đúng build đó cạnh nhau rồi chạy
//! `middle-control.exe --symbolize <crash.txt>`: kết quả ghi ra `<crash>.symbols.txt`.

use std::fmt::Write;
use std::path::{Path, PathBuf};

const MODULE: &str = "middle-control.exe";

fn exe_base() -> usize {
    #[cfg(windows)]
    unsafe {
        windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(std::ptr::null()) as usize
    }
    #[cfg(not(windows))]
    0
}

/// Phần "Địa chỉ" của file crash.
pub fn addresses() -> String {
    let base = exe_base();
    let trace = backtrace::Backtrace::new_unresolved();
    let mut out = format!(
        "Địa chỉ (giải mã: {MODULE} --symbolize <file này>, cần exe + PDB build {}):\n",
        crate::logging::BUILD
    );
    for (i, frame) in trace.frames().iter().enumerate() {
        let ip = frame.ip() as usize;
        let module = frame.module_base_address().map(|b| b as usize);
        let _ = match module {
            Some(m) if m == base && base != 0 => {
                writeln!(out, "#{i:02} {MODULE}+0x{:x}", ip - base)
            }
            Some(m) => writeln!(out, "#{i:02} 0x{ip:x} (module 0x{m:x})"),
            None => writeln!(out, "#{i:02} 0x{ip:x}"),
        };
    }
    out
}

/// Lấy các frame `#NN middle-control.exe+0xRVA` trong file crash.
fn frames(text: &str) -> Vec<(String, usize)> {
    let marker = format!(" {MODULE}+0x");
    text.lines()
        .filter_map(|line| {
            let line = line.trim();
            let (label, rva) = line.split_once(&marker)?;
            if !label.starts_with('#') {
                return None;
            }
            let rva = usize::from_str_radix(rva.split_whitespace().next()?, 16).ok()?;
            Some((label.to_owned(), rva))
        })
        .collect()
}

fn symbolize_text(text: &str) -> String {
    let base = exe_base();
    let mut out = format!(
        "Giải mã bằng {} (build {})\n\n",
        std::env::current_exe().unwrap_or_default().display(),
        crate::logging::BUILD
    );
    let list = frames(text);
    if list.is_empty() {
        out.push_str("Không thấy dòng nào dạng #NN middle-control.exe+0x... trong file.\n");
    }
    for (label, rva) in list {
        let mut found = false;
        backtrace::resolve((base + rva) as *mut std::ffi::c_void, |symbol| {
            found = true;
            let name = symbol
                .name()
                .map(|n| format!("{n:#}"))
                .unwrap_or_else(|| "<không tên>".into());
            let place = match (symbol.filename(), symbol.lineno()) {
                (Some(f), Some(l)) => format!("\n      tại {}:{l}", f.display()),
                (Some(f), None) => format!("\n      tại {}", f.display()),
                _ => String::new(),
            };
            let _ = writeln!(out, "{label} +0x{rva:x} {name}{place}");
        });
        if !found {
            let _ = writeln!(
                out,
                "{label} +0x{rva:x} <không giải được: thiếu PDB hoặc khác build>"
            );
        }
    }
    out
}

/// Chế độ dòng lệnh `--symbolize <crash.txt>`. Trả về mã thoát.
pub fn symbolize_cli(input: Option<std::ffi::OsString>) -> i32 {
    let Some(input) = input.map(PathBuf::from) else {
        return 2;
    };
    let Ok(text) = std::fs::read_to_string(&input) else {
        return 1;
    };
    let output = output_path(&input);
    match std::fs::write(&output, symbolize_text(&text)) {
        Ok(()) => 0,
        Err(_) => 1,
    }
}

fn output_path(input: &Path) -> PathBuf {
    let stem = input.file_stem().unwrap_or_default().to_string_lossy();
    input.with_file_name(format!("{stem}.symbols.txt"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_module_frames_only() {
        let text = "Lỗi: x\n#00 middle-control.exe+0x1a2b\n  #01 middle-control.exe+0xFF00 \n\
                    #02 0x7ffb0000 (module 0x7ffa0000)\nmiddle-control.exe+0x10\n#03 middle-control.exe+0xzz\n";
        assert_eq!(
            frames(text),
            [("#00".to_owned(), 0x1a2b), ("#01".to_owned(), 0xff00)]
        );
    }

    #[test]
    fn writes_symbols_next_to_crash_file() {
        assert_eq!(
            output_path(Path::new(r"C:\logs\crash-20261217-000000-000.txt")),
            PathBuf::from(r"C:\logs\crash-20261217-000000-000.symbols.txt")
        );
    }

    #[test]
    fn addresses_resolve_back_to_this_code() {
        // Vòng kín trong cùng tiến trình: ghi địa chỉ rồi giải mã lại phải ra hàm của crate.
        let text = addresses();
        assert!(!frames(&text).is_empty(), "{text}");
        let symbols = symbolize_text(&text);
        assert!(symbols.contains("middle_control::crash"), "{symbols}");
    }
}
