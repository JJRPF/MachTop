//! MachTop: High-Performance System Monitor built with MachTUI.

use machtui::core::Renderer;
use machtui::core::components::{Component, ProgressBar, BoxComponent};
use machtui::vision::charts::Sparkline;
use machtui::vision::icons::Icons;
use sysinfo::System;
use crossterm::event::{Event, KeyCode, KeyEvent};
use crossterm::style::Color;
use std::io;
use std::time::Duration;

#[tokio::main]
async fn main() -> io::Result<()> {
    let mut renderer = Renderer::new()?;
    let mut sys = System::new_all();
    let mut cpu_history = vec![0.0; 60];

    loop {
        if let Some(event) = renderer.poll_event(Duration::from_millis(200))? {
            if let Event::Key(KeyEvent { code, .. }) = event {
                if code == KeyCode::Char('q') { break; }
            }
        }

        sys.refresh_cpu_usage();
        sys.refresh_memory();

        let canvas = renderer.canvas_mut();
        canvas.clear();

        let cpus = sys.cpus();
        let avg_cpu: f32 = if !cpus.is_empty() {
            cpus.iter().map(|c| c.cpu_usage()).sum::<f32>() / cpus.len() as f32
        } else {
            0.0
        };
        cpu_history.remove(0);
        cpu_history.push(avg_cpu);

        // --- HEADER ---
        canvas.draw_gradient_text(2, 1, &format!("{} MACHTOP SYSTEM ENGINE", Icons::GEAR), (255, 100, 0), (255, 255, 0));

        // --- CPU CORES GRID ---
        let cpu_box = BoxComponent { title: format!("{} CPU UTILIZATION", Icons::CPU), border_color: Color::Green };
        cpu_box.render(canvas, 2, 3, 40, 12);
        
        for (i, cpu) in sys.cpus().iter().take(8).enumerate() {
            let usage = cpu.cpu_usage() / 100.0;
            let bar = ProgressBar {
                progress: usage,
                label: format!("C{}", i),
                start_color: (50, 255, 50),
                end_color: (255, 50, 50),
            };
            bar.render(canvas, 4, 5 + i as u16, 34, 1);
        }

        // --- ACTIVITY CHART ---
        let chart_box = BoxComponent::new(&format!("{} REAL-TIME LOAD ", Icons::CHART));
        chart_box.render(canvas, 44, 3, 34, 12);
        let spark = Sparkline::new(cpu_history.clone(), Color::Cyan);
        spark.render(canvas, 46, 5, 30, 8);

        // --- MEMORY ---
        let mem_box = BoxComponent { title: format!("{} MEMORY", Icons::RAM), border_color: Color::Magenta };
        mem_box.render(canvas, 2, 16, 76, 5);
        let mem_usage = if sys.total_memory() > 0 { sys.used_memory() as f32 / sys.total_memory() as f32 } else { 0.0 };
        let mem_bar = ProgressBar::new(&format!("{:.1}GB / {:.1}GB", sys.used_memory() as f32 / 1024.0 / 1024.0 / 1024.0, sys.total_memory() as f32 / 1024.0 / 1024.0 / 1024.0), mem_usage);
        mem_bar.render(canvas, 4, 18, 72, 1);

        canvas.draw_text(2, 22, "Press 'q' to exit | Powered by MachTUI", Some(Color::DarkGrey));

        renderer.render()?;
    }

    renderer.shutdown()?;
    Ok(())
}
