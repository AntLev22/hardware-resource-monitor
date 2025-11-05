use std::{
    collections::VecDeque,
    fs::OpenOptions,
    io::{self, Write},
    time::{Duration, Instant},
};

use anyhow::{Context, Result};
use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, prelude::*, widgets::*};

use crate::metrics::{Metrics, Snapshot};

fn push(buf: &mut VecDeque<f64>, v: f64, cap: usize) {
    if buf.len() >= cap {
        buf.pop_front();
    }
    buf.push_back(v);
}

fn avg(v: &VecDeque<f64>) -> f64 {
    if v.is_empty() {
        0.0
    } else {
        v.iter().sum::<f64>() / v.len() as f64
    }
}

// validate percent
fn sanitize_pct(x: f64) -> (f64, bool) {
    if !x.is_finite() {
        return (0.0, true);
    }
    let c = x.clamp(0.0, 100.0);
    (c, (c - x).abs() > f64::EPSILON)
}

pub fn run_with(interval_ms: u64, history: usize) -> Result<()> {
    // Ctrl+C → graceful exit
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    ctrlc::set_handler(move || {
        let _ = tx.send(());
    })
    .context("ctrlc handler failed")?;

    // Terminal init
    enable_raw_mode().context("raw mode failed")?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen).context("alt screen failed")?;
    let backend = CrosstermBackend::new(stdout);
    let mut term = Terminal::new(backend).context("terminal init failed")?;

    // App state
    let mut m = Metrics::new();
    let mut last_snap: Snapshot = m.sample();

    let cap = history;
    let tick = Duration::from_millis(interval_ms);
    let mut last = Instant::now();

    let mut cpu: VecDeque<f64> = VecDeque::from(vec![0.0; 60]);
    let mut mem: VecDeque<f64> = VecDeque::from(vec![0.0; 60]);
    let mut corrected = false;

    // CSV log
    let mut csv = OpenOptions::new()
        .create(true)
        .append(true)
        .open("metrics.csv")
        .unwrap_or_else(|_| {
            OpenOptions::new()
                .create(true)
                .write(true)
                .open("metrics.csv")
                .expect("open metrics.csv")
        });
    writeln!(csv, "ts_ms,cpu_pct,mem_pct").ok();

    // status helpers
    let started = Instant::now();
    let mut frames: u64 = 0;

    // Main loop
    let res = loop {
        if last.elapsed() >= tick {
            let s = m.sample();
            last_snap = s.clone();

            let (cpu_ok, c1) = sanitize_pct(s.cpu_percent);
            let (mem_ok, c2) = sanitize_pct(s.mem_percent);
            corrected = c1 || c2;

            push(&mut cpu, cpu_ok, cap);
            push(&mut mem, mem_ok, cap);

            let now_ms = chrono::Utc::now().timestamp_millis();
            let _ = writeln!(csv, "{},{:.2},{:.2}", now_ms, cpu_ok, mem_ok);

            last = Instant::now();
        }

        term.draw(|f| {
            frames += 1;

            let area = f.size();
            if area.width < 60 || area.height < 10 {
                let w = Paragraph::new("Enlarge terminal window")
                    .block(Block::default().borders(Borders::ALL).title("Warning"));
                f.render_widget(w, area);
                return;
            }

            let layout = Layout::default()
                .direction(Direction::Vertical)
                .margin(1)
                .constraints(
                    [Constraint::Length(3), Constraint::Length(3), Constraint::Min(5)].as_ref(),
                )
                .split(area);

            let c_now = *cpu.back().unwrap_or(&0.0);
            let m_now = *mem.back().unwrap_or(&0.0);

            let cg = Gauge::default()
                .block(Block::default().borders(Borders::ALL).title("CPU"))
                .ratio((c_now / 100.0).clamp(0.0, 1.0))
                .label(format!("{:.1}%", c_now));
            f.render_widget(cg, layout[0]);

            let mg = Gauge::default()
                .block(Block::default().borders(Borders::ALL).title("Memory"))
                .ratio((m_now / 100.0).clamp(0.0, 1.0))
                .label(format!("{:.1}%", m_now));
            f.render_widget(mg, layout[1]);

            let uptime = started.elapsed().as_secs();
            let fps = (frames as f64 / started.elapsed().as_secs_f64()).round();

            let status_text = if corrected {
                format!("corrected readings | {}s uptime | ~{} fps", uptime, fps as u64)
            } else {
                format!("ok | {}s uptime | ~{} fps", uptime, fps as u64)
            };

            let cpu_avg_s = format!("{:.1}%", avg(&cpu));
            let mem_avg_s = format!("{:.1}%", avg(&mem));
            let mem_now_line =
                format!("{} / {} MB", last_snap.used_mem_mb, last_snap.total_mem_mb);

            let cores = last_snap.per_core.len();
            let cores_avg = if cores > 0 {
                last_snap.per_core.iter().sum::<f64>() / cores as f64
            } else {
                0.0
            };
            let cores_line = format!("{} cores, avg {:.1}%", cores, cores_avg);

            let rows = [
                Row::new(vec![Cell::from("Controls"), Cell::from("q: quit | r: reset")]),
                Row::new(vec![Cell::from("Status"), Cell::from(status_text)]),
                Row::new(vec![Cell::from("CPU avg (60)"), Cell::from(cpu_avg_s)]),
                Row::new(vec![Cell::from("MEM avg (60)"), Cell::from(mem_avg_s)]),
                Row::new(vec![Cell::from("MEM now"), Cell::from(mem_now_line)]),
                Row::new(vec![Cell::from("CPU cores"), Cell::from(cores_line)]),
            ];

            let table = Table::new(rows, [Constraint::Length(16), Constraint::Min(10)])
                .block(Block::default().borders(Borders::ALL).title("Info"));

            f.render_widget(table, layout[2]);
        })
        .context("draw failed")?;

        // events
        if event::poll(Duration::from_millis(50)).unwrap_or(false) {
            match event::read() {
                Ok(Event::Key(k)) => match k.code {
                    KeyCode::Char('q') => break Ok(()),
                    KeyCode::Char('r') => {
                        cpu.clear();
                        mem.clear();
                        corrected = false;
                    }
                    _ => {}
                },
                Ok(_) => {}
                Err(_) => {
                    // ignore input errors
                }
            }
        }
        if rx.try_recv().is_ok() {
            break Ok(());
        }
    };

    // Restore terminal
    disable_raw_mode().ok();
    execute!(term.backend_mut(), LeaveAlternateScreen).ok();
    term.show_cursor().ok();
    res
}

pub fn run() -> Result<()> {
    run_with(500, 120)
}