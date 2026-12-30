//! Zero-dependency offline voice coach using Windows SAPI (`System.Speech`).
//! Non-blocking, control-character sanitized, and silently skipped on non-Windows.

use std::sync::atomic::{AtomicBool, Ordering};

static MUTED: AtomicBool = AtomicBool::new(false);

pub fn set_muted(muted: bool) {
    MUTED.store(muted, Ordering::Release);
}

pub fn is_muted() -> bool {
    MUTED.load(Ordering::Acquire)
}

/// Strip control characters and escape single quotes for safe PowerShell string literals.
pub fn sanitize_speech(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_control())
        .take(240)
        .collect::<String>()
        .replace('\'', "''")
}

/// Speak a short coaching hint or blunder warning asynchronously without blocking UI/engine.
pub fn speak(text: &str) {
    if is_muted() {
        return;
    }
    let clean = sanitize_speech(text);
    if clean.trim().is_empty() {
        return;
    }
    #[cfg(windows)]
    {
        use std::{os::windows::process::CommandExt, process::Command};
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let script = format!(
            "Add-Type -AssemblyName System.Speech; \
             $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; \
             $s.Rate = 1; \
             $s.Speak('{clean}');"
        );
        let _ = std::thread::Builder::new()
            .name("chesspilot-voice".into())
            .spawn(move || {
                let _ = Command::new("powershell.exe")
                    .args([
                        "-NoProfile",
                        "-NonInteractive",
                        "-WindowStyle",
                        "Hidden",
                        "-Command",
                        &script,
                    ])
                    .creation_flags(CREATE_NO_WINDOW)
                    .status();
            });
    }
    #[cfg(not(windows))]
    {
        let _ = clean;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_quotes_and_control_characters() {
        assert_eq!(sanitize_speech("Knight's\n\tfork!"), "Knight''sfork!");
    }
}
