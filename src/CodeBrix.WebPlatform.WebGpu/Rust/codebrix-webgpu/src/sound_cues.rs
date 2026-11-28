//! Sounds started by a canvas clock at its named points in time ("when the clock reaches "title
//! in", start the sound "whoosh""): the clock's half of the platform's shared timeline, played
//! through the registered sound provider by the names the application gave its sounds, so that
//! this crate knows nothing about any sound library. Not in C#.
//!
//! The arithmetic is here, without a browser: each frame the clock hands over where it stands
//! ([`CueStep`]); the cues decide what to start and stop, at which timeline time. NO SOUND
//! PROVIDER METHOD IS CALLED FROM HERE: every function returns the calls to make ([`SoundStops`],
//! [`CueCall`]) and the clock makes them after releasing its own state, so that a provider (or
//! application code it reaches) may call back into the clock.

use std::collections::VecDeque;
use std::rc::{Rc, Weak};

use codebrix_webplatform_types::timeline::{AudioProvider, SoundId};

use crate::time_points::TimePoints;

/// How many started sounds a clock remembers (for its stop cues and
/// [`CanvasClock::stop_cued_sounds`](crate::CanvasClock::stop_cued_sounds)); when more are
/// started, the oldest is forgotten (it keeps playing; it can no longer be stopped by the clock).
pub(crate) const REMEMBERED_SOUNDS: usize = 64;

/// What a cue does when the clock reaches its point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CueAction {
    /// Start the sound.
    Play,
    /// Stop the sounds of that name the clock started.
    Stop,
}

/// One cue: at the named point, start or stop the named sound.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Cue {
    point: String,
    sound: String,
    action: CueAction,
}

/// A sound started AHEAD of its point (scheduled at the point's future timeline time), which the
/// clock has not reached yet.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pending {
    cue: usize,
    point: f64,
    sound: SoundId,
}

/// A sound the cues started, with the reaching of the point that started it.
#[derive(Clone, Debug, PartialEq)]
struct Started {
    /// The sound's name (what a stop cue names).
    name: String,
    sound: SoundId,
    /// The name and time of the point whose play cue started it.
    point: String,
    at_point: f64,
    /// Which reaching of the clock started it (see [`SoundCues::reaching`]).
    reaching: u64,
}

/// How the clock's time maps onto the shared timeline in a frame: the timeline time of clock time
/// `c` is `timeline + (c - clock) / factor`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TimelineMap {
    /// The clock's time at the frame.
    pub(crate) clock: f64,
    /// The timeline's time at the frame.
    pub(crate) timeline: f64,
    /// Clock seconds per timeline second (a following clock's speed; 1 for the controller).
    pub(crate) factor: f64,
}

impl TimelineMap {
    /// The timeline time of the clock time `clock`; the frame's timeline time when the clock does
    /// not move against the timeline (a factor of 0).
    fn timeline_at(&self, clock: f64) -> f64 {
        if self.factor > 0.0 && self.factor.is_finite() {
            self.timeline + (clock - self.clock) / self.factor
        } else {
            self.timeline
        }
    }
}

/// Where the clock stands in one frame, as the cues need it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CueStep {
    /// The clock's time at the frame.
    pub(crate) time: f64,
    /// The clock was PUT at `time` (its first frame, a seek, a jump of the timeline): a point
    /// exactly at `time` is reached; nothing it jumped over is.
    pub(crate) restart: bool,
    /// The clock is paused: nothing is reached, nothing is started.
    pub(crate) still: bool,
    /// The clock's time against the timeline, when the clock follows or controls one.
    pub(crate) map: Option<TimelineMap>,
    /// The timeline's time at the frame (negative infinity - a time already past, which the
    /// provider takes as now - when no timeline is registered).
    pub(crate) now: f64,
    /// How far ahead, in clock seconds, sounds are started early (0: not at all).
    pub(crate) lead: f64,
}

/// Sound stops to make once the clock's state is released, each on the provider that started
/// the sound.
#[derive(Default)]
#[must_use = "the stops must be run once the clock's state is released"]
pub(crate) struct SoundStops(Vec<(Rc<dyn AudioProvider>, SoundId, f64)>);

impl SoundStops {
    /// Makes the stop calls.
    pub(crate) fn run(self) {
        for (audio, sound, at) in self.0 {
            audio.stop(sound, at);
        }
    }

    fn push(&mut self, audio: Option<&Rc<dyn AudioProvider>>, sound: SoundId, at: f64) {
        if let Some(audio) = audio {
            self.0.push((audio.clone(), sound, at));
        }
    }

    fn append(&mut self, other: SoundStops) {
        self.0.extend(other.0);
    }
}

/// One cue the frame reaches (or reaches ahead of time), to be dealt with in order.
#[derive(Clone, Debug)]
pub(crate) struct Due {
    point: f64,
    index: usize,
    cue: Cue,
}

/// What [`SoundCues::begin`] hands the clock for one frame.
pub(crate) struct CueFrame {
    /// Stops to make first (sounds started ahead that the frame leaves unreached).
    pub(crate) stops: SoundStops,
    /// The cues due, in the order of their points.
    pub(crate) due: Vec<Due>,
    /// The cue generation the frame began with (see [`SoundCues::prepare`]).
    pub(crate) generation: u64,
    /// False when the clock is paused (nothing is reached, and [`SoundCues::finish`] is not run).
    pub(crate) moving: bool,
}

/// The provider call one due cue asks for.
pub(crate) enum CueCall {
    /// Play the named sound at that timeline time, then hand the result to [`SoundCues::record`].
    Play { name: String, at: f64 },
    /// Stop these sounds.
    Stop(SoundStops),
}

/// The sound cues of one clock, the sounds it started, and how far it has reached.
#[derive(Clone, Debug, Default)]
pub(crate) struct SoundCues {
    cues: Vec<Cue>,
    pending: Vec<Pending>,
    started: VecDeque<Started>,
    /// Points at or before `.0` have been dealt with - only those before it while `.1` is true
    /// (the clock was put exactly there). None before the first frame.
    reached: Option<(f64, bool)>,
    /// The sound provider the remembered sounds were started with.
    audio: Option<Weak<dyn AudioProvider>>,
    /// Counts every cancellation of what was started ahead (a pause, seek, speed change, change
    /// of the points or cues, a restart): a sound asked for ahead under an older generation is
    /// no longer wanted (a provider call that changed the clock in the middle of a frame).
    generation: u64,
    /// Counts the restarts (the clock PUT somewhere): a stop cue does not stop the sound a play
    /// cue of the same point started in the same reaching of it.
    reaching: u64,
}

impl SoundCues {
    /// Adds a cue (once: the same cue again changes nothing).
    pub(crate) fn add(&mut self, point: &str, sound: &str, play: bool, now: f64) -> SoundStops {
        let cue = Cue { point: point.to_string(), sound: sound.to_string(), action: if play { CueAction::Play } else { CueAction::Stop } };
        if self.cues.contains(&cue) {
            return SoundStops::default();
        }
        let stops = self.cancel(now);
        self.cues.push(cue);
        stops
    }

    /// Removes every cue of a point; false when it had none.
    pub(crate) fn remove(&mut self, point: &str, now: f64) -> (bool, SoundStops) {
        if !self.cues.iter().any(|c| c.point == point) {
            return (false, SoundStops::default());
        }
        let stops = self.cancel(now);
        self.cues.retain(|c| c.point != point);
        (true, stops)
    }

    /// Stops the sounds started ahead of points the clock has not reached (they would play at
    /// the wrong time after a pause, a seek, a change of speed or of the points); the clock
    /// starts them again when it reaches the points.
    pub(crate) fn cancel(&mut self, now: f64) -> SoundStops {
        self.generation = self.generation.wrapping_add(1);
        let mut stops = SoundStops::default();
        if self.pending.is_empty() {
            return stops;
        }
        let audio = self.audio.as_ref().and_then(Weak::upgrade);
        for pending in std::mem::take(&mut self.pending) {
            stops.push(audio.as_ref(), pending.sound, now);
            self.started.retain(|started| started.sound != pending.sound);
        }
        stops
    }

    /// Stops every sound the cues started (playing, or started ahead) and forgets them.
    pub(crate) fn stop_all(&mut self, now: f64) -> SoundStops {
        self.generation = self.generation.wrapping_add(1);
        self.pending.clear();
        let audio = self.audio.as_ref().and_then(Weak::upgrade);
        let mut stops = SoundStops::default();
        for started in std::mem::take(&mut self.started) {
            stops.push(audio.as_ref(), started.sound, now);
        }
        stops
    }

    /// The start of one frame's cue work: what the step leaves unreached is cancelled, and the
    /// cues due - those of the points reached since the last frame, and the play cues of the
    /// points the lead reaches - are listed in the order of their points.
    pub(crate) fn begin(&mut self, points: &TimePoints, step: &CueStep, audio: Option<&Rc<dyn AudioProvider>>) -> CueFrame {
        let mut stops = SoundStops::default();
        let same_audio = match (&self.audio, audio) {
            (Some(old), Some(new)) => std::ptr::addr_eq(old.as_ptr(), Rc::as_ptr(new)),
            (None, None) => true,
            _ => false,
        };
        if !same_audio {
            // Sounds of another (or of no) provider: stop what was started ahead, forget the rest.
            stops.append(self.cancel(step.now));
            self.started.clear();
            self.audio = audio.map(Rc::downgrade);
        }
        if step.restart || self.reached.is_none() {
            stops.append(self.cancel(step.now));
            self.reached = Some((step.time, true));
            self.reaching = self.reaching.wrapping_add(1);
        }
        if step.still {
            return CueFrame { stops, due: Vec::new(), generation: self.generation, moving: false };
        }
        let (from, inclusive) = self.reached.unwrap_or((step.time, true));
        let ahead = match step.map {
            Some(map) if step.lead > 0.0 && step.lead.is_finite() && map.factor > 0.0 && map.factor.is_finite() => step.time + step.lead,
            _ => step.time,
        };
        let mut due: Vec<Due> = Vec::new();
        for (index, cue) in self.cues.iter().enumerate() {
            let Some(point) = points.time(&cue.point) else {
                continue;
            };
            let beyond = if inclusive { point >= from } else { point > from };
            let reached = point <= step.time;
            let within = reached || (cue.action == CueAction::Play && point <= ahead);
            if beyond && within && !self.pending.iter().any(|p| p.cue == index && p.point == point) {
                due.push(Due { point, index, cue: cue.clone() });
            }
        }
        due.sort_by(|a, b| a.point.total_cmp(&b.point).then(a.index.cmp(&b.index)));
        CueFrame { stops, due, generation: self.generation, moving: true }
    }

    /// The provider call for one due cue, or None when there is nothing to do: no sound
    /// provider, the cue or its point changed since the frame began, or (for a sound started
    /// ahead) what was started ahead was cancelled since. A stop cue's sounds are forgotten here,
    /// before the stop calls are made; it stops the sounds of its name the cues started EXCEPT
    /// the one a play cue of the same point started in this reaching of it (a stop and a play of
    /// one sound at one point restart it, with or without the lead).
    pub(crate) fn prepare(&mut self, points: &TimePoints, due: &Due, step: &CueStep, generation: u64, audio: Option<&Rc<dyn AudioProvider>>) -> Option<CueCall> {
        audio?;
        if self.cues.get(due.index) != Some(&due.cue) || points.time(&due.cue.point) != Some(due.point) {
            return None;
        }
        if due.point > step.time && generation != self.generation {
            return None;
        }
        let at = step.map.map_or(step.now, |map| map.timeline_at(due.point));
        match due.cue.action {
            CueAction::Play => Some(CueCall::Play { name: due.cue.sound.clone(), at }),
            CueAction::Stop => {
                let reaching = self.reaching;
                let mut stops = SoundStops::default();
                let mut kept = VecDeque::with_capacity(self.started.len());
                for started in std::mem::take(&mut self.started) {
                    let same_reaching = started.point == due.cue.point && started.at_point == due.point && started.reaching == reaching;
                    if started.name == due.cue.sound && !same_reaching {
                        stops.push(audio, started.sound, at);
                        self.pending.retain(|p| p.sound != started.sound);
                    } else {
                        kept.push_back(started);
                    }
                }
                self.started = kept;
                Some(CueCall::Stop(stops))
            }
        }
    }

    /// Records a sound a play cue started. A sound started ahead of a point after what was
    /// started ahead was cancelled (the clock changed while the provider played it) is stopped
    /// at once instead.
    pub(crate) fn record(&mut self, due: &Due, sound: SoundId, step: &CueStep, generation: u64, audio: &Rc<dyn AudioProvider>) -> SoundStops {
        let ahead = due.point > step.time;
        let mut stops = SoundStops::default();
        if ahead && generation != self.generation {
            stops.push(Some(audio), sound, step.now);
            return stops;
        }
        if self.started.len() == REMEMBERED_SOUNDS {
            self.started.pop_front();
        }
        self.started.push_back(Started { name: due.cue.sound.clone(), sound, point: due.cue.point.clone(), at_point: due.point, reaching: self.reaching });
        if ahead {
            self.pending.push(Pending { cue: due.index, point: due.point, sound });
        }
        stops
    }

    /// The end of one frame's cue work: the points up to the clock's time are reached; those
    /// started ahead stay pending until then.
    pub(crate) fn finish(&mut self, step: &CueStep) {
        self.pending.retain(|p| p.point > step.time);
        self.reached = Some((step.time, false));
    }
}
