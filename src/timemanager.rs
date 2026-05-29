use std::time::{Duration, Instant};

use macroquad::{color::RED, text::draw_text};

pub struct TimeManager {
    profiler: Profiler,
    
    frame_start: Instant,
    frame_time: Duration,
    
    tps: f32,
    tick_time: Duration,
    tick_time_f32: f32,
    
    tick_accumulator: Duration,
}

#[allow(dead_code)]
impl TimeManager {
    pub fn new(tps: f32) -> Self {
        debug_assert!(tps > 0.0);
        let tick = Duration::from_secs_f32(1.0 / tps);

        Self {
            profiler: Profiler::new(),
            frame_start: Instant::now(),
            frame_time: Duration::ZERO,
            tps, tick_time: tick,
            tick_time_f32: tick.as_secs_f32(),
            tick_accumulator: Duration::ZERO,
        }
    }

    pub fn get_frame_time(&self) -> f32 {
        self.frame_time.as_secs_f32()
    }

    pub fn begin_frame(&mut self) {
        self.frame_time = self.frame_start.elapsed();
        self.tick_accumulator += self.frame_time;

        self.frame_start = Instant::now();
    }

    pub fn tick(&mut self, mut f: impl FnMut(f32)) {
        let n = (self.tick_accumulator.as_nanos() / self.tick_time.as_nanos())
            .min(3) as u32;

        for _ in 0..n {
            self.profiler.measure_tick(|| {
                f(self.tick_time_f32);
            });
        }

        self.tick_accumulator -= self.tick_time * n;
    }

    pub fn set_tps(&mut self, new_tps: f32) {
        debug_assert!(new_tps > 0.0);

        self.tps = new_tps;
        self.tick_time = Duration::from_secs_f32(1.0 / new_tps);
        self.tick_time_f32 = self.tick_time.as_secs_f32();
    }

    pub fn get_alpha(&self) -> f32 {
        self.tick_accumulator.as_secs_f32() / self.tick_time_f32
    }

    pub fn profiler(&mut self) -> &mut Profiler { &mut self.profiler }
}


pub struct Profiler {
    tick_times: Vec<Duration>,
    text_update: Instant,
    text_value: f32,
}

impl Profiler {
    pub fn new() -> Self {
        Self { 
            tick_times: Vec::new(),
            text_update: Instant::now(),
            text_value: 0.0
        }
    }

    pub fn update_and_draw(&mut self) {
        if self.text_update.elapsed().as_millis() > 200 {
            self.text_update = Instant::now();
            self.text_value = self.tick_times.last()
                .map(|d| d.as_secs_f32() * 1000.0).unwrap_or_default();
        }

        draw_text(
            format!("{} ms", self.text_value),
            12.0, 22.0, 20.0, RED
        );
    }

    fn measure_tick(&mut self, mut tick: impl FnMut()) {
        let t = Instant::now();
        tick();
        self.tick_times.push(t.elapsed());
    }

    /// NOTE: This function is very expensive to call, avoid calling in a loop
    pub fn get_stats(&self) -> PerformanceStats {
        let mut stats = PerformanceStats::default();
        let mut t = self.tick_times.clone();
        
        if t.is_empty() { return stats; }

        t.sort_unstable();

        let n = t.len();

        stats.avg = t.iter().sum::<Duration>() / n as u32;
        stats.med = t[n / 2];
        stats.p99 = t[n * 99 / 100];

        stats
    }
}

#[derive(Default)]
pub struct PerformanceStats {
    pub avg: Duration,
    pub med: Duration,
    pub p99: Duration,
}