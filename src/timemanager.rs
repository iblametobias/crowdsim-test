use std::time::{Duration, Instant};

pub struct TimeManager {
    _profiler: Profiler,
    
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
            _profiler: Profiler::new(),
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
        while self.tick_accumulator >= self.tick_time {
            f(self.tick_time_f32);

            self.tick_accumulator -= self.tick_time;
        }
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
}


struct Profiler {
    
}

impl Profiler {
    fn new() -> Self {
        Self {  }
    }
}