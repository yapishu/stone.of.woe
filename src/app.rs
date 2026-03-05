use crate::facts::{Facts, WrappedFact};

const SURFACE_FRAMES: u16 = 48;
const HOLD_FRAMES: u16 = 150;
const SUBMERGE_FRAMES: u16 = 96;
const TOUCH_COOLDOWN_FRAMES: u8 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Idle,
    Surfacing,
    Holding,
    Submerging,
}

pub struct App {
    facts: Facts,
    current_fact_index: Option<usize>,
    current_fact: WrappedFact,
    phase: Phase,
    phase_frame: u16,
    tick: u32,
    touch_cooldown: u8,
    seed: u32,
}

pub struct View<'a> {
    pub tick: u32,
    pub focus: u8,
    pub orbit_intensity: u8,
    pub ring_radius: i32,
    pub text_sink: i32,
    pub fact: Option<&'a WrappedFact>,
}

impl App {
    pub fn new() -> Self {
        let facts = Facts::new();
        let current_fact = facts.wrapped(0);
        Self {
            facts,
            current_fact_index: None,
            current_fact,
            phase: Phase::Idle,
            phase_frame: 0,
            tick: 0,
            touch_cooldown: 0,
            seed: 0xA341_316C,
        }
    }

    pub fn update(&mut self, touched: bool) {
        self.tick = self.tick.wrapping_add(1);
        if self.touch_cooldown > 0 {
            self.touch_cooldown -= 1;
        }

        if touched && self.touch_cooldown == 0 {
            self.surface_next_fact();
            self.touch_cooldown = TOUCH_COOLDOWN_FRAMES;
        }

        match self.phase {
            Phase::Idle => {}
            Phase::Surfacing => {
                self.phase_frame = self.phase_frame.saturating_add(1);
                if self.phase_frame >= SURFACE_FRAMES {
                    self.phase = Phase::Holding;
                    self.phase_frame = 0;
                }
            }
            Phase::Holding => {
                self.phase_frame = self.phase_frame.saturating_add(1);
                if self.phase_frame >= HOLD_FRAMES {
                    self.phase = Phase::Submerging;
                    self.phase_frame = 0;
                }
            }
            Phase::Submerging => {
                self.phase_frame = self.phase_frame.saturating_add(1);
                if self.phase_frame >= SUBMERGE_FRAMES {
                    self.phase = Phase::Idle;
                    self.phase_frame = 0;
                }
            }
        }
    }

    pub fn view(&self) -> View<'_> {
        let (focus, ring_radius, text_sink, orbit_intensity, fact) = match self.phase {
            Phase::Idle => (0, 0, 18, 255, None),
            Phase::Surfacing => {
                let focus = scale_progress(self.phase_frame, SURFACE_FRAMES);
                let sink = 18 - ((i32::from(focus) * 18) / 255);
                let radius = 22 + ((i32::from(focus) * 88) / 255);
                let orbit = 255 - ((u16::from(focus) * 140) / 255) as u8;
                (focus, radius, sink, orbit, Some(&self.current_fact))
            }
            Phase::Holding => (255, 112, 0, 96, Some(&self.current_fact)),
            Phase::Submerging => {
                let fading = 255 - scale_progress(self.phase_frame, SUBMERGE_FRAMES);
                let sink = 18 - ((i32::from(fading) * 18) / 255);
                let radius = 22 + ((i32::from(fading) * 88) / 255);
                let orbit = 96 + ((u16::from(255 - fading) * 96) / 255) as u8;
                (fading, radius, sink, orbit, Some(&self.current_fact))
            }
        };

        View {
            tick: self.tick,
            focus,
            orbit_intensity,
            ring_radius,
            text_sink,
            fact,
        }
    }

    fn surface_next_fact(&mut self) {
        if self.facts.total() == 0 {
            self.phase = Phase::Surfacing;
            self.phase_frame = 0;
            return;
        }

        self.seed = mix(self
            .seed
            .wrapping_add(self.tick.wrapping_mul(17))
            .wrapping_add(1));
        let total = self.facts.total();
        let mut index = (self.seed as usize) % total;

        if total > 1 && Some(index) == self.current_fact_index {
            index = (index + 1 + ((self.seed >> 7) as usize % (total - 1))) % total;
        }

        self.current_fact_index = Some(index);
        self.current_fact = self.facts.wrapped(index);
        self.phase = Phase::Surfacing;
        self.phase_frame = 0;
    }
}

fn scale_progress(frame: u16, total: u16) -> u8 {
    if total == 0 {
        return 255;
    }
    let clamped = frame.min(total);
    ((u32::from(clamped) * 255) / u32::from(total)) as u8
}

fn mix(mut value: u32) -> u32 {
    value ^= value << 13;
    value ^= value >> 17;
    value ^= value << 5;
    if value == 0 {
        0xA341_316C
    } else {
        value
    }
}
