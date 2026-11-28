//! The canvas clock: ONE clock per canvas host (or shared by several canvases) that turns the
//! browser's animation-frame timestamps into the frame time every layer draws with - elapsed
//! time, the time since the previous frame, and the frame number - and that pauses, resumes and
//! runs faster or slower for every layer at once.
//!
//! THE SHARED TIMELINE (not in C#). When the application has registered a clock provider with the
//! platform's `timeline` module (a package that owns a clock - typically a sound library - does
//! that), a clock FOLLOWS that timeline by default: it advances by the timeline's change between
//! frames instead of by the frame timestamps, and still applies its own pause and speed. At most
//! ONE clock, chosen by the application, CONTROLS the timeline: its pause, resume, seek and speed
//! are forwarded to the provider, and its time is the timeline's. With nothing registered the
//! clock runs on the frame timestamps exactly as it always has. The clock also starts and stops
//! sounds at its named points through the registered sound provider (sound_cues.rs).
//!
//! RE-ENTRANCY: no provider method is ever called while the clock's own state is borrowed. Each
//! method (and each frame) works out what to call, releases the state, then calls the providers,
//! so a provider - or application code it runs - may call back into this clock or another one,
//! register or unregister providers, or change the controller.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use codebrix_webplatform_types::timeline::{self, AnalysisRequest, AudioAnalysis, AudioProvider, ClockProvider, TimelineState};

use crate::sound_cues::{CueCall, CueStep, SoundCues, SoundStops, TimelineMap};
use crate::time_points::TimePoints;

/// For a clock provider that does not report its moves (its `seek_count` is 0): how far, in
/// timeline seconds, the timeline's change in one frame may lie outside what its rate (the larger
/// of the rates before and after the frame) and the frame's real time allow before the clock takes
/// it as a SEEK of the timeline (a jump) rather than as time going by. A provider that reports its
/// moves is judged by its count alone.
pub(crate) const TIMELINE_JUMP_TOLERANCE: f64 = 0.1;

/// When a clock becomes the controller, a timeline whose time is within this many seconds of the
/// clock's is not moved (it already agrees).
pub(crate) const HAND_OVER_TOLERANCE: f64 = 0.001;

/// The default of [`CanvasClock::sound_lead`], in timeline seconds.
pub const DEFAULT_SOUND_LEAD: f64 = 0.1;

/// A lead that is not 0 reaches at least this many frame intervals ahead (the shorter of the last
/// two), so that at a low frame rate a sound is still asked for before its time.
pub(crate) const SOUND_LEAD_FRAMES: f64 = 1.5;

/// The longest frame interval, in seconds, that [`SOUND_LEAD_FRAMES`] counts (a page hidden for
/// a while gives one very long interval; it is no measure of the frame rate).
pub(crate) const SOUND_LEAD_INTERVAL_LIMIT: f64 = 1.0;

thread_local! {
    /// The one clock of the page (the thread) that controls the shared timeline, if any.
    static CONTROLLER: RefCell<Weak<RefCell<ClockState>>> = const { RefCell::new(Weak::new()) };
}

/// How a frame's clock stood to the platform's shared timeline (Not in C#): see
/// [`CanvasFrame::timeline`](crate::CanvasFrame::timeline) and [`CanvasClock::timeline`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameTimeline {
    /// The timeline's time at this frame, in seconds (the registered clock provider's time for
    /// the frame's animation-frame timestamp). Sound plays, and is analysed, on this time.
    pub time: f64,
    /// Where the timeline stood at this frame.
    pub state: TimelineState,
    /// True when the clock's time came from the timeline in this frame (it follows or controls
    /// it); false for a clock that runs on frame time beside it (following turned off).
    pub following: bool,
    /// True when this clock is the one that controls the timeline.
    pub controlling: bool,
}

/// The clock of a canvas. Every layer of the canvas gets its frame time from it
/// ([`FrameInfo`](crate::FrameInfo)), so pausing it or changing its speed keeps every layer in
/// step. Clone it to share it: the clones are the same clock.
///
/// Keep it in the page (`use_hook(CanvasClock::new)`) and hand it to
/// [`WebGpuCanvas`](crate::WebGpuCanvas) as `clock` to control it from the page (a pause key or
/// button); a canvas given none has a clock of its own. Several canvases may share one clock:
/// it advances once per animation frame, however many canvases draw in that frame.
///
/// THE SHARED TIMELINE (Not in C#). With a clock provider registered in the platform's `timeline`
/// module ([`crate::timeline`]), the clock FOLLOWS that timeline (unless
/// [`set_follows_timeline`](CanvasClock::set_follows_timeline) turned it off): each frame it
/// advances by the timeline's change since the previous frame, times its own speed, and not at
/// all while it is paused. The one clock made the CONTROLLER
/// ([`set_controls_timeline`](CanvasClock::set_controls_timeline)) forwards its pause, resume,
/// seek and speed to the timeline instead, and its time is the timeline's. With no provider
/// registered the clock runs on the frame timestamps, as without the timeline.
///
/// The clock never holds its own state while it calls a provider: a provider, or application
/// code it runs, may call any method of this clock or another one, register or unregister
/// providers, or change the controller, without a panic. Such a change takes effect at once; the
/// frame under way finishes with what it had worked out (a sound it had already decided to start
/// ahead of a point is then stopped again when the change cancelled what was started ahead).
#[derive(Clone, Default)]
pub struct CanvasClock {
    inner: Rc<RefCell<ClockState>>,
}

impl CanvasClock {
    /// A running clock at normal speed, at time 0.
    pub fn new() -> CanvasClock {
        CanvasClock::default()
    }

    /// Stops the clock: from the next frame on, the time stands still and the delta is 0 (the
    /// frames are still drawn and counted - unless the canvas idles while its clock is paused,
    /// `WebGpuCanvas`'s `idle_when_paused`). The controller pauses the shared timeline as well.
    /// Sounds started ahead of a point the clock has not reached are stopped (they start again
    /// when it reaches the point).
    pub fn pause(&self) {
        self.inner.borrow_mut().pause();
        self.cancel_sounds_ahead();
        if let Some(provider) = self.controlled_timeline() {
            provider.pause();
        }
    }

    /// Starts the clock again, from the time at which it was paused. The controller resumes the
    /// shared timeline as well.
    pub fn resume(&self) {
        self.inner.borrow_mut().resume();
        if let Some(provider) = self.controlled_timeline() {
            provider.resume();
        }
    }

    /// Pauses a running clock or resumes a paused one; true when it is now paused.
    pub fn toggle(&self) -> bool {
        if self.is_paused() {
            self.resume();
            false
        } else {
            self.pause();
            true
        }
    }

    /// True while the clock is paused.
    pub fn is_paused(&self) -> bool {
        self.inner.borrow().paused
    }

    /// Sets how fast the clock runs: 1 is real time, 0.5 half speed, 2 double. A negative or
    /// non-finite speed is taken as 0 (the time stands still, as when paused). The controller
    /// sets the shared timeline's rate to it instead of applying it itself (the timeline, and so
    /// the sound, then runs at that rate); a following clock applies it on top of the
    /// timeline's rate.
    pub fn set_speed(&self, speed: f64) {
        let speed = {
            let mut state = self.inner.borrow_mut();
            state.set_speed(speed);
            state.speed
        };
        self.cancel_sounds_ahead();
        if let Some(provider) = self.controlled_timeline() {
            provider.set_rate(speed);
        }
    }

    /// How fast the clock runs (1 is real time).
    pub fn speed(&self) -> f64 {
        self.inner.borrow().speed
    }

    /// The clock's time, in seconds, at the last frame.
    pub fn elapsed(&self) -> f64 {
        self.inner.borrow().elapsed
    }

    /// The number of the last frame (0 before the first).
    pub fn frames(&self) -> u64 {
        self.inner.borrow().frames
    }

    /// Moves the clock to `seconds` on its timeline (for example 0 to start again); the next
    /// frame shows that time. Points between the old and the new time count as crossed when the
    /// clock moves forward, not when it moves back. The controller moves the shared timeline to
    /// `seconds` as well (and its next frame still shows exactly `seconds`, wherever in the frame
    /// the seek was made; the timeline's time follows from the frame after). Of the sounds at
    /// points, only those of a point exactly at `seconds` start: a seek starts no sound of a
    /// point it jumps over (see [`play_sound_at_point`](CanvasClock::play_sound_at_point)).
    pub fn seek(&self, seconds: f64) {
        let seconds = {
            let mut state = self.inner.borrow_mut();
            state.seek(seconds);
            state.elapsed
        };
        self.cancel_sounds_ahead();
        if let Some(provider) = self.controlled_timeline() {
            self.inner.borrow_mut().seek_sent_to = Some(Rc::downgrade(&provider));
            provider.seek(seconds);
        }
    }

    /// Defines a named point in time on the clock's timeline, or moves an existing one: every
    /// layer then refers to it by name ([`CanvasFrame::points`](crate::CanvasFrame::points)).
    pub fn define_point(&self, name: &str, seconds: f64) {
        {
            let mut state = self.inner.borrow_mut();
            state.points.define(name, seconds);
            state.changed();
        }
        self.cancel_sounds_ahead();
    }

    /// Removes a named point; false when there was none of that name.
    pub fn remove_point(&self, name: &str) -> bool {
        let removed = {
            let mut state = self.inner.borrow_mut();
            let removed = state.points.remove(name);
            if removed {
                state.changed();
            }
            removed
        };
        if removed {
            self.cancel_sounds_ahead();
        }
        removed
    }

    /// The named points as they are now (each frame carries the same, as they were when it began).
    pub fn points(&self) -> TimePoints {
        self.inner.borrow().points.clone()
    }

    /// Turns following the shared timeline on (the default) or off (Not in C#). Off, the clock
    /// runs on the frame timestamps even when a clock provider is registered (a clock of its own
    /// beside the timeline). A change takes effect at the next frame, without a jump in the
    /// clock's time. The controller always follows the timeline it controls, whatever this says.
    pub fn set_follows_timeline(&self, follows: bool) {
        self.inner.borrow_mut().follow = follows;
    }

    /// True when the clock follows a registered timeline (the default; see
    /// [`set_follows_timeline`](CanvasClock::set_follows_timeline)).
    pub fn follows_timeline(&self) -> bool {
        self.inner.borrow().follow
    }

    /// Makes this clock the ONE clock that controls the shared timeline, or (false) stops it
    /// controlling (Not in C#). The newest wins: making a clock the controller makes the clock
    /// that controlled before an ordinary clock again (it follows the timeline from its next
    /// frame, without a jump, if following is on).
    ///
    /// TAKING CONTROL. At the clock's next frame with a clock provider registered - and again
    /// whenever another provider is registered later - the clock hands the timeline ONLY what
    /// differs from its own state, so a timeline that already agrees is not disturbed (no call
    /// at all):
    /// - its TIME: a clock that has NOT RUN YET (no frame drawn, never sought by the application)
    ///   adopts the timeline's time instead (its first frame shows the timeline's time, and the
    ///   timeline is left where it is). A clock that has run moves the timeline to its own time
    ///   (seek) only when the two differ by more than a millisecond, and not again after its own
    ///   seek was already forwarded to that provider;
    /// - its SPEED, as the timeline's rate, only when the rate differs;
    /// - PAUSED or running: a paused clock pauses a timeline that is not stopped; a running clock
    ///   resumes a stopped timeline (a timeline not started yet is left to start by itself).
    ///
    /// From then on the clock's pause, resume, toggle, seek and speed go to the timeline, and its
    /// time is the timeline's (its speed is not applied a second time). Dropping the controller
    /// (its last handle) leaves the timeline as it stands; no clock controls it until the
    /// application makes another one the controller. With no provider registered the controller
    /// is an ordinary clock.
    pub fn set_controls_timeline(&self, controls: bool) {
        let previous = CONTROLLER
            .try_with(|cell| {
                let current = cell.borrow().upgrade();
                let is_self = current.as_ref().is_some_and(|c| Rc::ptr_eq(c, &self.inner));
                if controls {
                    *cell.borrow_mut() = Rc::downgrade(&self.inner);
                    current.filter(|_| !is_self)
                } else {
                    if is_self {
                        *cell.borrow_mut() = Weak::new();
                    }
                    None
                }
            })
            .ok()
            .flatten();
        if let Some(previous) = previous {
            previous.borrow_mut().controller = false;
        }
        self.inner.borrow_mut().controller = controls;
    }

    /// True when this clock is the one that controls the shared timeline (see
    /// [`set_controls_timeline`](CanvasClock::set_controls_timeline)).
    pub fn controls_timeline(&self) -> bool {
        self.inner.borrow().controller
    }

    /// How the clock stood to the shared timeline at its last frame; None before the first frame,
    /// while no clock provider is registered, and for a frame in which the provider gave no
    /// usable time (not a finite number).
    pub fn timeline(&self) -> Option<FrameTimeline> {
        self.inner.borrow().frame_timeline
    }

    /// When the clock REACHES the named point `point` while it runs, start the sound the
    /// application registered with the sound provider under the name `sound` (Not in C#). The
    /// sound is played through the registered sound provider at the point's exact time on the
    /// shared timeline, so the provider can start it precisely: where the clock follows or
    /// controls the timeline, it is asked ahead of the point (see
    /// [`set_sound_lead`](CanvasClock::set_sound_lead)), with the point's future timeline time.
    /// Nothing happens while no sound provider is registered (or the provider knows no sound of
    /// that name). Defining the same cue again changes nothing; a point may have several cues.
    ///
    /// Once per reaching, in the frame whose step of the clock reaches it - the same frame in
    /// which [`point_crossed`](crate::CanvasFrame::point_crossed) is true, however many canvases
    /// share the clock. A pause reaches nothing. A SEEK (the clock's, or a jump of the timeline
    /// it follows) starts only the sounds of a point exactly at the new time (`seek(0.0)` starts
    /// the sounds at 0): a forward seek starts none of the points it jumps over (they would
    /// start late), and a backward seek starts nothing, but the points between the new time and
    /// the old are reached - and their sounds started - again when the clock runs over them
    /// again. The clock's first frame starts the sounds of a point exactly at its time. A sound
    /// started ahead of a point that a pause, a seek, a change of speed or of the points leaves
    /// unreached is stopped before it begins. Sounds already playing are never stopped by a
    /// seek: stop them with a stop cue or [`stop_cued_sounds`](CanvasClock::stop_cued_sounds).
    pub fn play_sound_at_point(&self, point: &str, sound: &str) {
        let now = timeline_now();
        let stops = self.inner.borrow_mut().cues.add(point, sound, true, now);
        stops.run();
    }

    /// When the clock reaches the named point `point`, stop the sounds named `sound` that its
    /// cues started (Not in C#), at the point's time on the shared timeline. Reached as
    /// [`play_sound_at_point`](CanvasClock::play_sound_at_point) says, but never ahead of time.
    /// A play cue of the same sound at the same point is not undone by it: that point's own
    /// start of the sound (in the same reaching) keeps playing, whether it was started ahead or
    /// not - a stop and a play at one point restart the sound.
    pub fn stop_sound_at_point(&self, point: &str, sound: &str) {
        let now = timeline_now();
        let stops = self.inner.borrow_mut().cues.add(point, sound, false, now);
        stops.run();
    }

    /// Removes every sound cue of the named point; false when it had none.
    pub fn remove_sound_cues(&self, point: &str) -> bool {
        let now = timeline_now();
        let (removed, stops) = self.inner.borrow_mut().cues.remove(point, now);
        stops.run();
        removed
    }

    /// Stops, now, every sound the clock's cues started (playing, or started ahead of a point),
    /// for example after a seek. A clock remembers the sounds it started up to a limit; when
    /// more are started, it forgets the oldest.
    pub fn stop_cued_sounds(&self) {
        let now = timeline_now();
        let stops = self.inner.borrow_mut().cues.stop_all(now);
        stops.run();
    }

    /// Sets how far ahead of a point, in timeline seconds, a following or controlling clock asks
    /// the sound provider to start the point's sounds (default [`DEFAULT_SOUND_LEAD`]), so that
    /// the provider schedules them exactly. Once the clock has drawn two frames, a lead that is
    /// not 0 reaches at least one and a half frame intervals ahead (the shorter of the last two,
    /// in timeline seconds; intervals over a second are counted as a second), so that at a low
    /// frame rate - or a high timeline rate - a sound is still asked for before its time. 0
    /// starts each sound in the frame that reaches its point (at the point's time, then already
    /// past). A negative or non-finite value is taken as 0.
    pub fn set_sound_lead(&self, seconds: f64) {
        {
            let mut state = self.inner.borrow_mut();
            state.sound_lead = if seconds.is_finite() && seconds > 0.0 { seconds } else { 0.0 };
        }
        self.cancel_sounds_ahead();
    }

    /// How far ahead a point's sounds are started, as set (see
    /// [`set_sound_lead`](CanvasClock::set_sound_lead) for the frame-interval minimum).
    pub fn sound_lead(&self) -> f64 {
        self.inner.borrow().sound_lead
    }

    /// The sound at the shared timeline's time of the clock's last frame, as the registered
    /// sound provider analyses it (Not in C#); None when no sound provider or no clock provider
    /// is registered (there is no timeline time to ask about), before the first frame, or when
    /// the provider has nothing for that time. A layer reads the same for its frame with
    /// [`CanvasFrame::audio_analysis`](crate::CanvasFrame::audio_analysis).
    pub fn audio_analysis(&self, request: &AnalysisRequest) -> Option<AudioAnalysis> {
        let time = self.timeline()?.time;
        timeline::audio_provider()?.analysis(time, request)
    }

    /// Advances the clock to the browser's frame timestamp (milliseconds), following or
    /// controlling the registered timeline and starting the sounds of the points reached.
    pub(crate) fn tick(&self, timestamp_ms: f64) -> Tick {
        let clock = timeline::clock_provider();
        let audio = timeline::audio_provider();
        drive_tick(&*self.inner, timestamp_ms, clock.as_ref(), audio.as_ref())
    }

    /// The count of the changes that alter what a paused clock's frame shows (a seek, a resume, a
    /// named point defined, moved or removed): a canvas that idles while its clock is paused draws
    /// again when it moves.
    pub(crate) fn changes(&self) -> u64 {
        self.inner.borrow().changes
    }

    /// The registered timeline, when this clock controls it.
    fn controlled_timeline(&self) -> Option<Rc<dyn ClockProvider>> {
        if self.inner.borrow().controller {
            timeline::clock_provider()
        } else {
            None
        }
    }

    /// Stops the sounds started ahead of points not yet reached.
    fn cancel_sounds_ahead(&self) {
        let now = timeline_now();
        let stops = self.inner.borrow_mut().cues.cancel(now);
        stops.run();
    }

    /// Two handles are equal when they are the same clock.
    fn same(&self, other: &CanvasClock) -> bool {
        Rc::ptr_eq(&self.inner, &other.inner)
    }
}

impl PartialEq for CanvasClock {
    fn eq(&self, other: &Self) -> bool {
        self.same(other)
    }
}

/// The registered timeline's time now; negative infinity (a time already past, which a sound
/// provider takes as now) when none is registered.
fn timeline_now() -> f64 {
    timeline::clock_provider().map_or(f64::NEG_INFINITY, |provider| provider.now())
}

/// One frame's time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Tick {
    /// The frame's number, from 1.
    pub(crate) number: u64,
    /// The clock's time in seconds.
    pub(crate) time: f64,
    /// Clock seconds since the previous frame.
    pub(crate) delta: f64,
    /// The clock's time at the previous frame (None for the first frame).
    pub(crate) previous: Option<f64>,
}

/// Where the clock's time came from at the last frame.
#[derive(Clone, Debug, Default)]
enum Link {
    /// No frame yet.
    #[default]
    NoFrame,
    /// The frame timestamps.
    FrameTime,
    /// The changes of this provider's timeline.
    Following(Weak<dyn ClockProvider>),
    /// This provider's timeline, which the clock controls.
    Controlling(Weak<dyn ClockProvider>),
}

impl Link {
    /// True when both are the same kind of link, to the same provider.
    fn same(&self, other: &Link) -> bool {
        match (self, other) {
            (Link::FrameTime, Link::FrameTime) => true,
            (Link::Following(a), Link::Following(b)) | (Link::Controlling(a), Link::Controlling(b)) => std::ptr::addr_eq(a.as_ptr(), b.as_ptr()),
            _ => false,
        }
    }
}

/// What a frame read from the clock provider, before the clock worked anything out.
#[derive(Clone, Copy, Debug)]
struct Reading {
    /// The timeline's time at the frame's timestamp; None when it was not a finite number.
    time: Option<f64>,
    rate: f64,
    seek_count: u64,
    state: TimelineState,
}

impl Reading {
    fn of(provider: &dyn ClockProvider, timestamp_ms: f64) -> Reading {
        let time = provider.time_at_frame(timestamp_ms);
        Reading { time: time.is_finite().then_some(time), rate: provider.rate(), seek_count: provider.seek_count(), state: provider.state() }
    }
}

/// A call the controller makes on the timeline it controls, once its state is released.
#[derive(Clone, Copy, Debug, PartialEq)]
enum TimelineCall {
    Seek(f64),
    SetRate(f64),
    Pause,
    Resume,
}

impl TimelineCall {
    fn apply(self, provider: &dyn ClockProvider) {
        match self {
            TimelineCall::Seek(seconds) => provider.seek(seconds),
            TimelineCall::SetRate(rate) => provider.set_rate(rate),
            TimelineCall::Pause => provider.pause(),
            TimelineCall::Resume => provider.resume(),
        }
    }
}

/// What one frame worked out with the clock's state borrowed, to be carried out after.
struct FramePlan {
    tick: Tick,
    /// The controller's hand-over calls.
    calls: Vec<TimelineCall>,
    /// The sounds started ahead that a change of link leaves unreached.
    stops: SoundStops,
    /// The frame's step for the sound cues.
    step: CueStep,
}

/// Access to a clock's state for the length of one closure: the frame is driven in short
/// accesses with provider calls between them, never inside one.
trait StateAccess {
    fn with<R>(&self, work: impl FnOnce(&mut ClockState) -> R) -> R;
}

impl StateAccess for RefCell<ClockState> {
    fn with<R>(&self, work: impl FnOnce(&mut ClockState) -> R) -> R {
        work(&mut self.borrow_mut())
    }
}

/// A state the caller holds exclusively ([`ClockState::tick_with`] in the tests).
#[cfg(test)]
struct Exclusive<'a>(RefCell<&'a mut ClockState>);

#[cfg(test)]
impl StateAccess for Exclusive<'_> {
    fn with<R>(&self, work: impl FnOnce(&mut ClockState) -> R) -> R {
        work(&mut self.0.borrow_mut())
    }
}

/// One frame of a clock: read the timeline, work out the frame's time (and the controller's
/// hand-over), make the hand-over calls, then start and stop the sounds of the points reached -
/// each provider call made with the clock's state released.
fn drive_tick(state: &impl StateAccess, timestamp_ms: f64, clock: Option<&Rc<dyn ClockProvider>>, audio: Option<&Rc<dyn AudioProvider>>) -> Tick {
    let real = match state.with(|s| s.frame_begin(timestamp_ms)) {
        Ok(real) => real,
        Err(same) => return same,
    };
    let linked = clock.map(|provider| (provider, Reading::of(provider.as_ref(), timestamp_ms)));
    let plan = state.with(|s| s.frame_advance(real, linked));
    if let (Some(provider), false) = (clock, plan.calls.is_empty()) {
        for call in &plan.calls {
            call.apply(provider.as_ref());
        }
        let (now_state, seek_count, rate) = (provider.state(), provider.seek_count(), provider.rate());
        state.with(|s| s.frame_settle(now_state, seek_count, rate));
    }
    plan.stops.run();
    let step = plan.step;
    let frame = state.with(|s| s.cues.begin(&s.points, &step, audio));
    frame.stops.run();
    if frame.moving {
        for due in &frame.due {
            match state.with(|s| s.cues.prepare(&s.points, due, &step, frame.generation, audio)) {
                Some(CueCall::Play { name, at }) => {
                    if let Some(audio) = audio {
                        if let Some(sound) = audio.play(&name, at) {
                            state.with(|s| s.cues.record(due, sound, &step, frame.generation, audio)).run();
                        }
                    }
                }
                Some(CueCall::Stop(stops)) => stops.run(),
                None => {}
            }
        }
        state.with(|s| s.cues.finish(&step));
    }
    plan.tick
}

/// The clock's arithmetic (no browser needed).
#[derive(Clone, Debug)]
pub(crate) struct ClockState {
    last_timestamp: Option<f64>,
    last_tick: Option<Tick>,
    elapsed: f64,
    frames: u64,
    paused: bool,
    /// The next frame after a resume adds no time (the pause is not counted).
    skip_next: bool,
    speed: f64,
    pub(crate) points: TimePoints,
    /// See [`CanvasClock::changes`].
    changes: u64,
    /// A seek since the last frame (the next frame is a restart for the sound cues).
    sought: bool,
    /// The application has sought the clock at least once (a controller that has neither drawn a
    /// frame nor been sought adopts the timeline's time when it takes control).
    app_sought: bool,
    /// The provider the controller's own seek since the last frame was forwarded to.
    seek_sent_to: Option<Weak<dyn ClockProvider>>,
    /// The speed changed since the last frame (a following clock takes a new anchor).
    speed_changed: bool,
    /// Follow a registered timeline (the option; see [`CanvasClock::set_follows_timeline`]).
    pub(crate) follow: bool,
    /// This clock controls the registered timeline.
    pub(crate) controller: bool,
    /// See [`CanvasClock::sound_lead`].
    pub(crate) sound_lead: f64,
    /// Where the last frame's time came from.
    link: Link,
    /// The timeline's time at the last frame (when it gave one).
    last_timeline: Option<f64>,
    /// The timeline's seek count at the last frame (when a provider was linked).
    last_seek_count: Option<u64>,
    /// The timeline's rate at the last frame (when a provider was linked).
    last_rate: Option<f64>,
    /// The real seconds of the last two frame intervals, the newer first.
    intervals: [Option<f64>; 2],
    /// A following clock's time is `anchor.0 + (timeline - anchor.1) x speed` since the anchor.
    anchor: Option<(f64, f64)>,
    /// How the last frame stood to the timeline.
    pub(crate) frame_timeline: Option<FrameTimeline>,
    /// The sound cues, and the sounds they started.
    pub(crate) cues: SoundCues,
}

impl Default for ClockState {
    fn default() -> Self {
        ClockState {
            last_timestamp: None,
            last_tick: None,
            elapsed: 0.0,
            frames: 0,
            paused: false,
            skip_next: false,
            speed: 1.0,
            points: TimePoints::default(),
            changes: 0,
            sought: false,
            app_sought: false,
            seek_sent_to: None,
            speed_changed: false,
            follow: true,
            controller: false,
            sound_lead: DEFAULT_SOUND_LEAD,
            link: Link::NoFrame,
            last_timeline: None,
            last_seek_count: None,
            last_rate: None,
            intervals: [None, None],
            anchor: None,
            frame_timeline: None,
            cues: SoundCues::default(),
        }
    }
}

impl ClockState {
    pub(crate) fn pause(&mut self) {
        self.paused = true;
    }

    pub(crate) fn resume(&mut self) {
        if self.paused {
            self.paused = false;
            self.skip_next = true;
            self.changed();
        }
    }

    pub(crate) fn seek(&mut self, seconds: f64) {
        self.elapsed = if seconds.is_finite() { seconds } else { 0.0 };
        self.skip_next = true;
        self.sought = true;
        self.app_sought = true;
        self.changed();
    }

    fn changed(&mut self) {
        self.changes = self.changes.wrapping_add(1);
    }

    pub(crate) fn set_speed(&mut self, speed: f64) {
        self.speed = if speed.is_finite() && speed > 0.0 { speed } else { 0.0 };
        self.speed_changed = true;
    }

    /// The frame time at the browser's timestamp, with no timeline and no sound provider: the
    /// clock on frame time alone (the canvas host ticks through [`CanvasClock::tick`]).
    #[cfg(test)]
    pub(crate) fn tick(&mut self, timestamp_ms: f64) -> Tick {
        self.tick_with(timestamp_ms, None, None)
    }

    /// The frame time at the browser's timestamp. The same timestamp again (another canvas in
    /// the same animation frame) gives the same tick; a timestamp that goes back adds no time.
    /// With `clock` the clock follows (or, as the controller, controls) that timeline; with
    /// `audio` the sound cues of the points reached are played through it. The same steps as
    /// [`CanvasClock::tick`] (the canvas host's).
    #[cfg(test)]
    pub(crate) fn tick_with(&mut self, timestamp_ms: f64, clock: Option<&Rc<dyn ClockProvider>>, audio: Option<&Rc<dyn AudioProvider>>) -> Tick {
        drive_tick(&Exclusive(RefCell::new(self)), timestamp_ms, clock, audio)
    }

    /// The start of a frame: the real seconds since the previous frame, or the previous tick
    /// again for the same timestamp (another canvas in the same animation frame).
    fn frame_begin(&mut self, timestamp_ms: f64) -> Result<f64, Tick> {
        if let (Some(last), Some(tick)) = (self.last_timestamp, self.last_tick) {
            if last == timestamp_ms {
                return Err(tick);
            }
        }
        let real = match self.last_timestamp {
            Some(last) => ((timestamp_ms - last) / 1000.0).max(0.0),
            None => 0.0,
        };
        self.last_timestamp = Some(timestamp_ms);
        if real > 0.0 {
            self.intervals = [Some(real), self.intervals[0]];
        }
        Ok(real)
    }

    /// The frame's time, from the frame time or from the timeline the clock follows or controls,
    /// and what the frame has to call afterwards. Calls no provider.
    fn frame_advance(&mut self, real: f64, linked: Option<(&Rc<dyn ClockProvider>, Reading)>) -> FramePlan {
        let first = self.last_tick.is_none();
        let reading = linked.map(|(_, reading)| reading);
        let sample = reading.and_then(|reading| reading.time);
        let link = match linked {
            Some((provider, _)) if self.controller => Link::Controlling(Rc::downgrade(provider)),
            Some((provider, _)) if self.follow => Link::Following(Rc::downgrade(provider)),
            _ => Link::FrameTime,
        };
        // A frame with no usable timeline time (not a finite number) runs on frame time and does
        // not count as linked: a link that begins with it begins at the next frame that has one.
        let usable = sample.is_some() || matches!(link, Link::FrameTime);
        let changed_link = !self.link.same(&link);
        let continuing = !changed_link && usable && self.last_timeline.is_some();
        let seek_sent_to = self.seek_sent_to.take();
        let mut jumped = false;
        let mut calls = Vec::new();
        let mut timeline_time = sample;
        let delta = match (&link, reading, sample, self.last_timeline) {
            (Link::Following(_), Some(reading), Some(now), Some(before)) if continuing => {
                let delta = self.follow_step(real, reading, now, before, &mut jumped);
                if !self.paused {
                    self.skip_next = false;
                }
                delta
            }
            (Link::Controlling(_), Some(reading), Some(now), Some(before)) if continuing => {
                let delta = self.control_step(real, reading, now, before, &mut jumped);
                if !self.paused {
                    self.skip_next = false;
                }
                delta
            }
            _ => {
                // The clock on frame time - also the one frame in which it starts or stops
                // following or controlling a timeline, so that its time does not jump.
                let delta = if self.paused || self.skip_next { 0.0 } else { real * self.speed };
                if !self.paused {
                    self.skip_next = false;
                }
                self.elapsed += delta;
                if let (Link::Controlling(provider), Some(reading), Some(now), true) = (&link, reading, sample, changed_link && usable) {
                    let already_sought = self.sought && seek_sent_to.as_ref().is_some_and(|sent| std::ptr::addr_eq(sent.as_ptr(), provider.as_ptr()));
                    calls = self.hand_over(reading, now, first, already_sought);
                    if calls.iter().any(|call| matches!(call, TimelineCall::Seek(_))) {
                        timeline_time = Some(self.elapsed);
                    }
                }
                if let (Link::Following(_), Some(now)) = (&link, sample) {
                    self.anchor = Some((self.elapsed, now));
                }
                delta
            }
        };
        let sought = std::mem::take(&mut self.sought);
        self.speed_changed = false;
        if usable {
            self.link = link.clone();
        }
        self.last_timeline = timeline_time;
        self.last_seek_count = reading.filter(|_| usable).map(|reading| reading.seek_count);
        self.last_rate = reading.filter(|_| usable).map(|reading| reading.rate);
        let previous = self.last_tick.map(|t| t.time);
        self.frames += 1;
        let tick = Tick { number: self.frames, time: self.elapsed, delta, previous };
        self.last_tick = Some(tick);
        let (following, controlling) = match &link {
            Link::Following(_) => (true, false),
            Link::Controlling(_) => (true, true),
            _ => (false, false),
        };
        self.frame_timeline = match (reading, timeline_time) {
            (Some(reading), Some(time)) => Some(FrameTimeline { time, state: reading.state, following, controlling }),
            _ => None,
        };
        let map = match (&self.frame_timeline, following, controlling) {
            // The controller's time IS the timeline's: a point's timeline time is its clock time.
            (Some(_), true, true) => Some(TimelineMap { clock: self.elapsed, timeline: self.elapsed, factor: 1.0 }),
            (Some(frame), true, false) => Some(TimelineMap { clock: self.elapsed, timeline: frame.time, factor: self.speed }),
            _ => None,
        };
        let now = self.frame_timeline.map_or(f64::NEG_INFINITY, |frame| frame.time);
        let lead = match map {
            Some(map) => {
                let rate = if controlling { self.speed } else { positive(reading.map_or(0.0, |reading| reading.rate)) };
                self.lead_ahead(rate) * map.factor
            }
            None => 0.0,
        };
        let stops = if changed_link && usable && !first { self.cues.cancel(now) } else { SoundStops::default() };
        let step = CueStep { time: self.elapsed, restart: first || sought || jumped, still: self.paused, map, now, lead };
        FramePlan { tick, calls, stops, step }
    }

    /// After the controller's hand-over calls: the timeline as they left it.
    fn frame_settle(&mut self, state: TimelineState, seek_count: u64, rate: f64) {
        if let Some(frame) = self.frame_timeline.as_mut() {
            frame.state = state;
        }
        if self.last_seek_count.is_some() {
            self.last_seek_count = Some(seek_count);
            self.last_rate = Some(rate);
        }
    }

    /// What the controller hands the timeline when it takes control: only what differs (see
    /// [`CanvasClock::set_controls_timeline`]). A clock that has not run yet adopts the timeline's
    /// time (`now`) instead of moving it.
    fn hand_over(&mut self, reading: Reading, now: f64, first: bool, already_sought: bool) -> Vec<TimelineCall> {
        let mut calls = Vec::new();
        let has_run = !first || self.app_sought;
        if !has_run {
            self.elapsed = now;
        } else if !already_sought && (now - self.elapsed).abs() > HAND_OVER_TOLERANCE {
            calls.push(TimelineCall::Seek(self.elapsed));
        }
        if !(reading.rate.is_finite() && (reading.rate - self.speed).abs() <= f64::EPSILON * self.speed.max(1.0)) {
            calls.push(TimelineCall::SetRate(self.speed));
        }
        match (self.paused, reading.state) {
            (true, TimelineState::Running | TimelineState::NotStarted) => calls.push(TimelineCall::Pause),
            (false, TimelineState::Stopped) => calls.push(TimelineCall::Resume),
            _ => {}
        }
        calls
    }

    /// How far ahead, in timeline seconds, sounds are asked for: the lead option, and at least
    /// [`SOUND_LEAD_FRAMES`] of the shorter of the last two frame intervals at the timeline's
    /// `rate` (0 when the option is 0).
    fn lead_ahead(&self, rate: f64) -> f64 {
        if self.sound_lead <= 0.0 {
            return 0.0;
        }
        match self.intervals {
            [Some(newer), Some(older)] => self.sound_lead.max(SOUND_LEAD_FRAMES * newer.min(older).min(SOUND_LEAD_INTERVAL_LIMIT) * rate),
            _ => self.sound_lead,
        }
    }

    /// One frame of a FOLLOWING clock: the timeline's change since the last frame (`before` to
    /// `now`), times the clock's speed; nothing while paused; a jump of the timeline is taken as
    /// a seek (the clock moves by the jump times its speed, with a delta of 0).
    fn follow_step(&mut self, real: f64, reading: Reading, now: f64, before: f64, jumped: &mut bool) -> f64 {
        if self.paused || self.skip_next {
            // Paused: the time stands still. Resumed or sought: this frame shows the clock's own
            // time, and it follows the timeline's change from here.
            self.anchor = Some((self.elapsed, now));
            return 0.0;
        }
        let step = now - before;
        if self.is_jump(real, reading, step) {
            *jumped = true;
            self.elapsed += step * self.speed;
            self.anchor = Some((self.elapsed, now));
            return 0.0;
        }
        if self.speed_changed || self.anchor.is_none() {
            // The new speed counts from the last frame, as on frame time.
            self.anchor = Some((self.elapsed, before));
        }
        let (clock_at, timeline_at) = self.anchor.unwrap_or((self.elapsed, before));
        // A timeline that goes back a little (a corrected output delay) adds no time: the clock
        // holds until the timeline is past it again, so nothing adds up over many frames.
        let time = (clock_at + (now - timeline_at) * self.speed).max(self.elapsed);
        let delta = time - self.elapsed;
        self.elapsed = time;
        delta
    }

    /// One frame of the CONTROLLER: the clock's time is the timeline's (its speed is the
    /// timeline's rate, so it is not applied again); nothing while paused; a jump of the
    /// timeline (or the clock's own resume) is a frame with a delta of 0. After the clock's own
    /// seek the frame shows exactly the sought time (the seek may have been made after the
    /// frame's timestamp, from a layer or a timer, while the timeline ran on), and the timeline's
    /// time takes over from the next frame.
    fn control_step(&mut self, real: f64, reading: Reading, now: f64, before: f64, jumped: &mut bool) -> f64 {
        if self.paused {
            return 0.0;
        }
        if self.skip_next {
            if !self.sought {
                self.elapsed = now;
            }
            return 0.0;
        }
        if self.is_jump(real, reading, now - before) {
            *jumped = true;
            self.elapsed = now;
            return 0.0;
        }
        let time = now.max(self.elapsed);
        let delta = time - self.elapsed;
        self.elapsed = time;
        delta
    }

    /// True when the timeline jumped since the last frame. A provider that reports its moves
    /// (its seek count is not 0) jumped exactly when the count changed, however small or large
    /// the timeline's change. One that does not is judged by the change of `step` seconds over
    /// `real` seconds of frame time: a jump goes back, or forward by more than the larger of the
    /// rates before and after the frame allows, each beyond [`TIMELINE_JUMP_TOLERANCE`].
    fn is_jump(&self, real: f64, reading: Reading, step: f64) -> bool {
        match self.last_seek_count {
            Some(last) if last != 0 && reading.seek_count != 0 => reading.seek_count != last,
            _ => {
                let rate = positive(reading.rate).max(positive(self.last_rate.unwrap_or(0.0)));
                step < -TIMELINE_JUMP_TOLERANCE || step > real * rate + TIMELINE_JUMP_TOLERANCE
            }
        }
    }
}

/// A rate as a positive finite number, or 0.
fn positive(rate: f64) -> f64 {
    if rate.is_finite() && rate > 0.0 {
        rate
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::{CanvasClock, ClockState, Tick};

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn the_first_frame_is_number_one_at_time_zero() {
        let mut clock = ClockState::default();
        assert_eq!(clock.tick(1234.5), Tick { number: 1, time: 0.0, delta: 0.0, previous: None });
    }

    #[test]
    fn later_frames_count_seconds_from_the_first() {
        let mut clock = ClockState::default();
        clock.tick(1000.0);
        let second = clock.tick(1016.0);
        assert_eq!(second.number, 2);
        assert!(close(second.time, 0.016) && close(second.delta, 0.016));
        let third = clock.tick(1500.0);
        assert!(close(third.time, 0.5) && close(third.delta, 0.484));
    }

    #[test]
    fn a_paused_clock_stands_still_and_still_counts_frames() {
        let mut clock = ClockState::default();
        clock.tick(0.0);
        clock.tick(1000.0);
        clock.pause();
        let paused = clock.tick(2000.0);
        let later = clock.tick(5000.0);
        assert!(close(paused.time, 1.0) && close(later.time, 1.0));
        assert_eq!(later.delta, 0.0);
        assert_eq!(later.number, 4);
    }

    #[test]
    fn a_resumed_clock_continues_from_the_paused_time() {
        let mut clock = ClockState::default();
        clock.tick(0.0);
        clock.tick(1000.0);
        clock.pause();
        clock.tick(2000.0);
        clock.resume();
        let first = clock.tick(60000.0);
        let next = clock.tick(60500.0);
        assert!(close(first.time, 1.0), "the pause is not counted");
        assert_eq!(first.delta, 0.0);
        assert!(close(next.time, 1.5) && close(next.delta, 0.5));
    }

    #[test]
    fn the_speed_scales_the_time() {
        let mut clock = ClockState::default();
        clock.tick(0.0);
        clock.set_speed(2.0);
        assert!(close(clock.tick(1000.0).time, 2.0));
        clock.set_speed(0.25);
        let tick = clock.tick(2000.0);
        assert!(close(tick.time, 2.25) && close(tick.delta, 0.25));
    }

    #[test]
    fn a_negative_or_nonsense_speed_stands_still() {
        let mut clock = ClockState::default();
        clock.tick(0.0);
        clock.set_speed(-1.0);
        assert_eq!(clock.tick(1000.0).time, 0.0);
        clock.set_speed(f64::NAN);
        assert_eq!(clock.tick(2000.0).time, 0.0);
    }

    #[test]
    fn the_same_timestamp_gives_the_same_tick() {
        let mut clock = ClockState::default();
        clock.tick(0.0);
        let first = clock.tick(500.0);
        assert_eq!(clock.tick(500.0), first, "a second canvas in the same animation frame");
        assert_eq!(clock.tick(1000.0).number, 3);
    }

    #[test]
    fn a_timestamp_that_goes_back_adds_no_time() {
        let mut clock = ClockState::default();
        clock.tick(1000.0);
        assert_eq!(clock.tick(990.0).delta, 0.0);
    }

    #[test]
    fn a_seek_sets_the_time_and_the_next_frame_shows_it() {
        let mut clock = ClockState::default();
        clock.tick(0.0);
        clock.tick(3000.0);
        clock.seek(0.0);
        let after = clock.tick(3016.0);
        assert_eq!((after.time, after.delta, after.previous), (0.0, 0.0, Some(3.0)));
        assert!(close(clock.tick(3516.0).time, 0.5));
    }

    #[test]
    fn a_seek_before_the_first_frame_is_the_first_frames_time_while_running() {
        //Arrange: a page that seeks its running clock (a `?t=12` address) before the canvas draws
        let clock = CanvasClock::new();
        clock.seek(12.0);
        //Act
        let first = clock.tick(5000.0);
        let second = clock.tick(5016.0);
        let third = clock.tick(5516.0);
        //Assert: the first frame shows 12 s with delta 0, and the clock runs on from there
        assert_eq!(first, Tick { number: 1, time: 12.0, delta: 0.0, previous: None });
        assert!(close(second.time, 12.016) && close(second.delta, 0.016), "{second:?}");
        assert_eq!(second.previous, Some(12.0));
        assert!(close(third.time, 12.516), "{third:?}");
        assert!(!clock.is_paused());
    }

    #[test]
    fn a_seek_before_the_first_frame_of_a_paused_clock_holds_that_time() {
        //Arrange
        let clock = CanvasClock::new();
        clock.seek(12.0);
        clock.pause();
        //Act
        let first = clock.tick(5000.0);
        let later = clock.tick(6000.0);
        //Assert
        assert_eq!((first.time, later.time, later.delta), (12.0, 12.0, 0.0));
    }

    #[test]
    fn each_tick_knows_the_previous_frames_time() {
        let mut clock = ClockState::default();
        clock.tick(0.0);
        clock.tick(1000.0);
        clock.pause();
        let paused = clock.tick(2000.0);
        assert_eq!(paused.previous, Some(1.0));
        assert_eq!(paused.time, 1.0);
    }

    #[test]
    fn the_points_are_defined_on_the_clock() {
        let clock = CanvasClock::new();
        clock.define_point("title in", 4.0);
        let copy = clock.points();
        clock.define_point("title in", 5.0);
        assert_eq!(copy.time("title in"), Some(4.0));
        assert_eq!(clock.points().time("title in"), Some(5.0));
        assert!(clock.remove_point("title in"));
    }

    #[test]
    fn what_a_paused_frame_shows_is_counted_as_a_change() {
        //Arrange
        let clock = CanvasClock::new();
        let start = clock.changes();
        //Act + Assert: each of these changes what the next frame shows
        clock.seek(3.0);
        let after_seek = clock.changes();
        clock.define_point("title in", 4.0);
        let after_define = clock.changes();
        clock.pause();
        clock.set_speed(2.0);
        assert_eq!(clock.changes(), after_define, "a pause and a speed change show the same frame");
        clock.resume();
        let after_resume = clock.changes();
        assert!(clock.remove_point("title in"));
        let after_remove = clock.changes();
        assert!(!clock.remove_point("title in"));
        clock.tick(1000.0);
        assert!(start < after_seek && after_seek < after_define && after_define < after_resume && after_resume < after_remove);
        assert_eq!(clock.changes(), after_remove, "nothing was removed, and a frame is no change");
    }

    #[test]
    fn the_handle_pauses_and_resumes_for_all_its_clones() {
        let clock = CanvasClock::new();
        let clone = clock.clone();
        assert!(clock.toggle());
        assert!(clone.is_paused());
        assert!(!clone.toggle());
        assert!(!clock.is_paused());
        assert!(clock == clone && clock != CanvasClock::new());
        clock.set_speed(3.0);
        assert_eq!(clone.speed(), 3.0);
    }
}

#[cfg(test)]
mod timeline_tests;
