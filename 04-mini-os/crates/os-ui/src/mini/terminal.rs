//! Terminal sederhana: jalankan satu perintah shell, tampilkan keluarannya baris demi baris.

use mini_ui_kit::components::{draw_field, Caret, FieldHits, FieldView};
use super::painter_adapter::BackbufferFont;
use std::collections::VecDeque;
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

use super::settings::segmented;
use super::state::{Field, MiniAction};
use super::ui::Ui;

const MAX_LINES: usize = 200;
const LINE_H: i32 = 28;

/// Perintah tombol cepat, sesuai urutan `MiniAction::TermRun`.
const PRESETS: [&str; 3] = [
    "ping google.com",
    "ping 8.8.8.8",
    "ping $(ip route | awk '/^default/{print $3; exit}')",
];

#[derive(Default)]
struct Output {
    lines: Mutex<VecDeque<String>>,
    revision: AtomicUsize,
}

impl Output {
    fn push(&self, line: String) {
        if let Ok(mut lines) = self.lines.lock() {
            lines.push_back(line);
            while lines.len() > MAX_LINES {
                lines.pop_front();
            }
        }
        self.revision.fetch_add(1, Ordering::SeqCst);
    }
}

#[derive(Default)]
pub(super) struct Terminal {
    pub input: String,
    out: Arc<Output>,
    child: Option<Child>,
}

/// Kebiasaan Windows `ping host -t`: di Linux ping sudah jalan terus, dan `-t` berarti TTL.
fn clean_command(cmd: &str) -> String {
    let cmd = cmd.trim();
    if cmd.starts_with("ping ") {
        cmd.split_whitespace().filter(|&w| w != "-t").collect::<Vec<_>>().join(" ")
    } else {
        cmd.to_string()
    }
}

impl Terminal {
    pub fn revision(&self) -> usize {
        self.out.revision.load(Ordering::SeqCst)
    }

    pub fn run_preset(&mut self, i: usize) {
        if let Some(cmd) = PRESETS.get(i) {
            self.run(cmd);
        }
    }

    pub fn run(&mut self, cmd: &str) {
        let cmd = clean_command(cmd);
        if cmd.is_empty() {
            return;
        }
        self.stop();
        self.out.push(format!("$ {cmd}"));

        #[cfg(unix)]
        let mut command = {
            use std::os::unix::process::CommandExt;
            let mut c = Command::new("/bin/sh");
            c.arg("-c").arg(format!("{{ {cmd}\n}} 2>&1"));
            // Grup proses sendiri supaya Stop ikut mematikan anak-anaknya.
            c.process_group(0);
            c
        };
        #[cfg(not(unix))]
        let mut command = {
            let mut c = Command::new("cmd");
            c.args(["/C", &format!("{cmd} 2>&1")]);
            c
        };

        match command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() {
            Ok(mut child) => {
                if let Some(pipe) = child.stdout.take() {
                    let out = Arc::clone(&self.out);
                    thread::spawn(move || {
                        for line in BufReader::new(pipe).split(b'\n').map_while(Result::ok) {
                            out.push(String::from_utf8_lossy(&line).trim_end().to_string());
                        }
                        out.push("[selesai]".into());
                    });
                }
                self.child = Some(child);
            }
            Err(e) => self.out.push(format!("failed to run: {e}")),
        }
    }

    /// Jalankan isi kotak ketik.
    pub fn submit(&mut self) {
        let cmd = std::mem::take(&mut self.input);
        self.run(&cmd);
    }

    pub fn stop(&mut self) {
        let Some(mut child) = self.child.take() else { return };
        if matches!(child.try_wait(), Ok(None)) {
            #[cfg(unix)]
            let _ = Command::new("kill").args(["-TERM", "--", &format!("-{}", child.id())]).status();
            let _ = child.kill();
        }
        let _ = child.wait();
    }

    pub fn clear(&mut self) {
        if let Ok(mut lines) = self.out.lines.lock() {
            lines.clear();
        }
        self.out.revision.fetch_add(1, Ordering::SeqCst);
    }

    /// Gambar tombol, kotak perintah, lalu baris terbaru sampai `bottom`. Hasil: tinggi terpakai.
    pub fn render(&self, ui: &mut Ui<'_>, x: i32, y: i32, w: i32, bottom: i32, typing: Option<Caret>) -> (i32, FieldHits) {
        let t = ui.t;
        let mut cy = segmented(ui, x, y, w, &[("Ping Google", false, MiniAction::TermRun(0)), ("Ping 8.8.8.8", false, MiniAction::TermRun(1))]);
        cy = segmented(ui, x, cy, w, &[("Ping router", false, MiniAction::TermRun(2)), ("Stop", false, MiniAction::TermStop), ("Clear", false, MiniAction::TermClear)]);

        let view = FieldView {
            text: &self.input,
            placeholder: "Tap to type a command",
            caret: typing,
            password: false,
            toggle: None,
            error: None,
            lead: 30,
            px: 24,
        };
        let found = draw_field(ui.bb, &mut BackbufferFont(ui.fonts), &t, (x, cy, w, 68), &view);
        ui.text(x + 24, cy + 20, "$", 24, t.fg_sec);
        ui.hit(x, cy, w, 68, MiniAction::Focus(Field::Terminal));
        cy += 80;

        let h = (bottom - cy - 8).max(LINE_H + 24);
        ui.card(x, cy, w, h);
        let fit = ((h - 24) / LINE_H).max(1) as usize;
        if let Ok(lines) = self.out.lines.lock() {
            for (i, line) in lines.iter().skip(lines.len().saturating_sub(fit)).enumerate() {
                ui.text_fit(x + 14, cy + 12 + i as i32 * LINE_H, w - 28, line, 20, t.fg);
            }
        }
        (cy + h - y, found)
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn windows_style_ping_flag_is_dropped() {
        assert_eq!(clean_command(" ping google.com -t "), "ping google.com");
        assert_eq!(clean_command("ls -t"), "ls -t");
    }

    #[test]
    fn command_output_is_collected() {
        let mut term = Terminal::default();
        term.run("echo halo");
        for _ in 0..100 {
            if term.out.lines.lock().unwrap().iter().any(|l| l == "[selesai]") {
                break;
            }
            thread::sleep(Duration::from_millis(20));
        }
        assert!(term.out.lines.lock().unwrap().iter().any(|l| l == "halo"));
    }
}
