//! The canvas clock with the platform's shared timeline: following a stand-in clock provider,
//! controlling it, registration changes while the clock runs, seeks and jumps of the timeline,
//! sounds started at named points through a stand-in sound provider, and the analysis passed
//! through - and, with nothing registered, exactly the clock on frame time.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use codebrix_webplatform_types::timeline::{self, AnalysisRequest, AudioAnalysis, AudioProvider, ClockProvider, SoundId, TimelineState};

use super::{CanvasClock, ClockState, Tick};
use crate::sound_cues::REMEMBERED_SOUNDS;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

/// A timeline a test moves by hand: `time` is what the next frame reads; every call is recorded.
/// It reports its moves as the trait asks (the count starts at 1 and every seek adds one), so a
/// test that moves it by setting `time` moves it as time going by; a jump is made with `seek`.
/// `not_reporting` makes one that does not report them (the count is 0: the size fallback).
struct HandTimeline {
    time: Cell<f64>,
    rate: Cell<f64>,
    state: Cell<TimelineState>,
    calls: RefCell<Vec<String>>,
    moves: Cell<u64>,
}

impl HandTimeline {
    fn at(time: f64) -> Rc<HandTimeline> {
        Rc::new(HandTimeline { time: Cell::new(time), rate: Cell::new(1.0), state: Cell::new(TimelineState::Running), calls: RefCell::new(Vec::new()), moves: Cell::new(1) })
    }

    fn not_reporting(time: f64) -> Rc<HandTimeline> {
        let provider = HandTimeline::at(time);
        provider.moves.set(0);
        provider
    }

    fn calls(&self) -> Vec<String> {
        self.calls.borrow().clone()
    }
}

impl ClockProvider for HandTimeline {
    fn now(&self) -> f64 {
        self.time.get()
    }

    fn time_at_frame(&self, _timestamp_ms: f64) -> f64 {
        self.time.get()
    }

    fn state(&self) -> TimelineState {
        self.state.get()
    }

    fn rate(&self) -> f64 {
        self.rate.get()
    }

    fn pause(&self) {
        self.calls.borrow_mut().push("pause".to_string());
        self.state.set(TimelineState::Stopped);
    }

    fn resume(&self) {
        self.calls.borrow_mut().push("resume".to_string());
        self.state.set(TimelineState::Running);
    }

    fn seek(&self, seconds: f64) {
        self.calls.borrow_mut().push(format!("seek {seconds}"));
        self.time.set(seconds);
        if self.moves.get() != 0 {
            self.moves.set(self.moves.get() + 1);
        }
    }

    fn set_rate(&self, rate: f64) {
        self.calls.borrow_mut().push(format!("rate {rate}"));
        self.rate.set(rate);
    }

    fn seek_count(&self) -> u64 {
        self.moves.get()
    }
}

/// Sound that knows every name but "nothing", records what it is asked, and analyses every time
/// as a level equal to the time.
#[derive(Default)]
struct RecordingSound {
    next: Cell<u64>,
    played: RefCell<Vec<(String, f64, SoundId)>>,
    stopped: RefCell<Vec<(SoundId, f64)>>,
}

impl RecordingSound {
    fn played(&self) -> Vec<(String, f64)> {
        self.played.borrow().iter().map(|(name, at, _)| (name.clone(), *at)).collect()
    }

    fn stopped(&self) -> Vec<SoundId> {
        self.stopped.borrow().iter().map(|(sound, _)| *sound).collect()
    }
}

impl AudioProvider for RecordingSound {
    fn play(&self, name: &str, at: f64) -> Option<SoundId> {
        if name == "nothing" {
            return None;
        }
        self.next.set(self.next.get() + 1);
        let sound = SoundId(self.next.get());
        self.played.borrow_mut().push((name.to_string(), at, sound));
        Some(sound)
    }

    fn stop(&self, sound: SoundId, at: f64) {
        self.stopped.borrow_mut().push((sound, at));
    }

    fn analysis(&self, at: f64, request: &AnalysisRequest) -> Option<AudioAnalysis> {
        Some(AudioAnalysis { time: at, loudness: at as f32, spectrum: vec![0.5; request.spectrum_bands], ..Default::default() })
    }
}

/// Unregisters both providers when dropped.
struct Unregister;

impl Drop for Unregister {
    fn drop(&mut self) {
        timeline::unregister_clock_provider();
        timeline::unregister_audio_provider();
    }
}

fn as_clock(provider: &Rc<HandTimeline>) -> Rc<dyn ClockProvider> {
    provider.clone()
}

fn as_audio(provider: &Rc<RecordingSound>) -> Rc<dyn AudioProvider> {
    provider.clone()
}

/// The clock's arithmetic as it was before the shared timeline: the reference for "nothing
/// registered".
#[derive(Default)]
struct FrameTimeReference {
    last_timestamp: Option<f64>,
    last_tick: Option<Tick>,
    elapsed: f64,
    frames: u64,
    paused: bool,
    skip_next: bool,
    speed: Option<f64>,
}

impl FrameTimeReference {
    fn speed(&self) -> f64 {
        self.speed.unwrap_or(1.0)
    }

    fn tick(&mut self, timestamp_ms: f64) -> Tick {
        if let (Some(last), Some(tick)) = (self.last_timestamp, self.last_tick) {
            if last == timestamp_ms {
                return tick;
            }
        }
        let real = match self.last_timestamp {
            Some(last) => ((timestamp_ms - last) / 1000.0).max(0.0),
            None => 0.0,
        };
        self.last_timestamp = Some(timestamp_ms);
        let delta = if self.paused || self.skip_next { 0.0 } else { real * self.speed() };
        if !self.paused {
            self.skip_next = false;
        }
        let previous = self.last_tick.map(|t| t.time);
        self.elapsed += delta;
        self.frames += 1;
        let tick = Tick { number: self.frames, time: self.elapsed, delta, previous };
        self.last_tick = Some(tick);
        tick
    }
}

#[test]
fn with_nothing_registered_the_clock_is_the_frame_time_clock_bit_for_bit() {
    //Arrange: a scripted run with every kind of change, odd timestamps and speeds, and cues and points defined
    let _unregister = Unregister;
    let clock = CanvasClock::new();
    clock.define_point("title in", 0.7);
    clock.play_sound_at_point("title in", "whoosh");
    let mut reference = FrameTimeReference::default();
    let mut timestamp = 1234.567;
    //Act + Assert
    for frame in 0..400u32 {
        timestamp += 16.0 + f64::from(frame % 7) * 0.37;
        if frame % 13 == 0 {
            timestamp = (timestamp - 3.0).max(0.0);
        }
        match frame {
            50 => {
                clock.pause();
                reference.paused = true;
            }
            80 => {
                clock.resume();
                reference.paused = false;
                reference.skip_next = true;
            }
            120 => {
                clock.set_speed(0.3 + 0.1 * 0.2);
                reference.speed = Some(0.3 + 0.1 * 0.2);
            }
            200 => {
                clock.seek(1.0 / 3.0);
                reference.elapsed = 1.0 / 3.0;
                reference.skip_next = true;
            }
            300 => {
                clock.set_speed(f64::NAN);
                reference.speed = Some(0.0);
            }
            310 => {
                clock.set_speed(1.7);
                reference.speed = Some(1.7);
            }
            _ => {}
        }
        let got = clock.tick(timestamp);
        let expected = reference.tick(timestamp);
        assert_eq!(got, expected, "frame {frame}");
        assert_eq!(got.time.to_bits(), expected.time.to_bits(), "frame {frame}: the same bits");
        assert_eq!(got.delta.to_bits(), expected.delta.to_bits(), "frame {frame}: the same bits");
    }
    assert_eq!(clock.timeline(), None, "no timeline, so no frame timeline");
    assert!(clock.follows_timeline() && !clock.controls_timeline());
}

#[test]
fn a_following_clock_advances_by_the_timelines_change_not_by_the_frame_time() {
    //Arrange: a timeline at half speed against the frame time
    let provider = HandTimeline::at(10.0);
    let clock = as_clock(&provider);
    let mut state = ClockState::default();
    //Act
    let first = state.tick_with(1000.0, Some(&clock), None);
    provider.time.set(10.25);
    let second = state.tick_with(1500.0, Some(&clock), None);
    provider.time.set(10.75);
    let third = state.tick_with(2000.0, Some(&clock), None);
    //Assert
    assert_eq!(first, Tick { number: 1, time: 0.0, delta: 0.0, previous: None }, "the clock keeps its own time (0) on its first frame");
    assert!(close(second.time, 0.25) && close(second.delta, 0.25), "{second:?}");
    assert!(close(third.time, 0.75) && close(third.delta, 0.5), "{third:?}");
    let frame = state.frame_timeline.expect("a frame timeline");
    assert_eq!((frame.time, frame.state, frame.following, frame.controlling), (10.75, TimelineState::Running, true, false));
}

#[test]
fn a_following_clock_applies_its_own_speed_on_the_timelines_change() {
    //Arrange
    let provider = HandTimeline::at(0.0);
    let clock = as_clock(&provider);
    let mut state = ClockState::default();
    state.tick_with(0.0, Some(&clock), None);
    //Act
    state.set_speed(2.0);
    provider.time.set(0.5);
    let doubled = state.tick_with(500.0, Some(&clock), None);
    state.set_speed(0.5);
    provider.time.set(1.0);
    let halved = state.tick_with(1000.0, Some(&clock), None);
    //Assert
    assert!(close(doubled.time, 1.0) && close(doubled.delta, 1.0), "{doubled:?}");
    assert!(close(halved.time, 1.25) && close(halved.delta, 0.25), "the new speed counts from the last frame: {halved:?}");
}

#[test]
fn a_paused_follower_stands_still_and_goes_on_by_the_timelines_change_after_it_resumes() {
    //Arrange
    let provider = HandTimeline::at(0.0);
    let clock = as_clock(&provider);
    let mut state = ClockState::default();
    state.tick_with(0.0, Some(&clock), None);
    provider.time.set(0.5);
    state.tick_with(500.0, Some(&clock), None);
    //Act: the timeline runs on while the clock is paused
    state.pause();
    provider.time.set(1.0);
    let paused = state.tick_with(1000.0, Some(&clock), None);
    provider.time.set(5.0);
    state.tick_with(5000.0, Some(&clock), None);
    state.resume();
    provider.time.set(5.5);
    let resumed = state.tick_with(5500.0, Some(&clock), None);
    provider.time.set(6.0);
    let after = state.tick_with(6000.0, Some(&clock), None);
    //Assert
    assert!(close(paused.time, 0.5) && paused.delta == 0.0);
    assert!(close(resumed.time, 0.5) && resumed.delta == 0.0, "the frame after a resume has delta 0: {resumed:?}");
    assert!(close(after.time, 1.0) && close(after.delta, 0.5), "{after:?}");
}

#[test]
fn a_follower_of_a_timeline_that_stands_still_stands_still_without_being_paused() {
    //Arrange: before the sound has started, or interrupted - the provider decides
    let provider = HandTimeline::at(3.0);
    provider.state.set(TimelineState::Stopped);
    let clock = as_clock(&provider);
    let mut state = ClockState::default();
    state.tick_with(0.0, Some(&clock), None);
    //Act
    let held = state.tick_with(2000.0, Some(&clock), None);
    provider.state.set(TimelineState::NotStarted);
    provider.time.set(3.016);
    let moving = state.tick_with(2016.0, Some(&clock), None);
    //Assert
    assert_eq!((held.time, held.delta), (0.0, 0.0));
    assert!(!state.paused);
    assert!(close(moving.time, 0.016), "a timeline that is not started yet may still advance: {moving:?}");
    assert_eq!(state.frame_timeline.map(|f| f.state), Some(TimelineState::NotStarted));
}

#[test]
fn a_timeline_registered_while_the_clock_runs_takes_over_without_a_jump() {
    //Arrange: a clock on frame time, then a timeline far away at 100 s
    let _unregister = Unregister;
    let clock = CanvasClock::new();
    clock.tick(0.0);
    clock.tick(1000.0);
    let provider = HandTimeline::at(100.0);
    timeline::register_clock_provider(as_clock(&provider));
    //Act
    let switched = clock.tick(1500.0);
    provider.time.set(100.25);
    let following = clock.tick(2000.0);
    //Assert
    assert!(close(switched.time, 1.5) && close(switched.delta, 0.5), "the frame of the change advances on frame time: {switched:?}");
    assert!(close(following.time, 1.75) && close(following.delta, 0.25), "then by the timeline's change: {following:?}");
    assert!(clock.timeline().is_some_and(|f| f.following));
}

#[test]
fn a_timeline_unregistered_or_replaced_while_the_clock_runs_leaves_no_jump() {
    //Arrange
    let _unregister = Unregister;
    let clock = CanvasClock::new();
    let first = HandTimeline::at(50.0);
    timeline::register_clock_provider(as_clock(&first));
    clock.tick(0.0);
    first.time.set(50.5);
    clock.tick(500.0);
    //Act: another timeline at another time, then none
    let second = HandTimeline::at(7.0);
    timeline::register_clock_provider(as_clock(&second));
    let replaced = clock.tick(1000.0);
    second.time.set(7.25);
    let following = clock.tick(1500.0);
    timeline::unregister_clock_provider();
    let unregistered = clock.tick(2000.0);
    let frame_time = clock.tick(2500.0);
    //Assert
    assert!(close(replaced.time, 1.0), "the frame of the change advances on frame time: {replaced:?}");
    assert!(close(following.time, 1.25), "{following:?}");
    assert!(close(unregistered.time, 1.75) && close(frame_time.time, 2.25), "{unregistered:?} {frame_time:?}");
    assert_eq!(clock.timeline(), None);
}

#[test]
fn a_seek_of_the_timeline_moves_a_follower_by_the_jump_as_a_seek() {
    //Arrange: a follower at speed 2, with points it will jump over
    let provider = HandTimeline::at(10.0);
    let clock = as_clock(&provider);
    let mut state = ClockState::default();
    state.points.define("early", 5.0);
    state.points.define("late", 50.0);
    state.set_speed(2.0);
    state.tick_with(0.0, Some(&clock), None);
    //Act: forward 30 s in one frame, then back 35 s
    provider.seek(40.0);
    let forward = state.tick_with(16.0, Some(&clock), None);
    provider.seek(5.0);
    let back = state.tick_with(32.0, Some(&clock), None);
    provider.time.set(5.016);
    let on = state.tick_with(48.0, Some(&clock), None);
    //Assert
    assert!(close(forward.time, 60.0) && forward.delta == 0.0, "the jump times the clock's speed, delta 0: {forward:?}");
    assert!(state.points.crossed("early", forward.previous, forward.time) && state.points.crossed("late", forward.previous, forward.time), "a seek forward crosses the points");
    assert!(close(back.time, -10.0) && back.delta == 0.0, "{back:?}");
    assert!(!state.points.crossed("early", back.previous, back.time), "a seek back crosses nothing");
    assert!(close(on.time, -9.968) && close(on.delta, 0.032), "{on:?}");
}

#[test]
fn a_timeline_that_goes_back_a_little_holds_the_follower_and_nothing_adds_up() {
    //Arrange
    let provider = HandTimeline::at(1.0);
    let clock = as_clock(&provider);
    let mut state = ClockState::default();
    state.tick_with(0.0, Some(&clock), None);
    //Act: the timeline trembles back and forth by a few milliseconds
    let mut times = Vec::new();
    for (frame, wobble) in [0.004, -0.003, 0.005, -0.004, 0.003].iter().enumerate() {
        let frame = frame as f64 + 1.0;
        provider.time.set(1.0 + frame * 0.016 + wobble);
        times.push(state.tick_with(frame * 16.0, Some(&clock), None));
    }
    provider.time.set(1.0 + 6.0 * 0.016);
    let last = state.tick_with(96.0, Some(&clock), None);
    //Assert
    assert!(times.iter().all(|t| t.delta >= 0.0), "never backward: {times:?}");
    assert!(close(last.time, 0.096), "it stays on the timeline: {last:?}");
}

#[test]
fn a_clock_with_following_turned_off_runs_on_frame_time_beside_the_timeline() {
    //Arrange
    let _unregister = Unregister;
    let provider = HandTimeline::at(20.0);
    timeline::register_clock_provider(as_clock(&provider));
    let clock = CanvasClock::new();
    clock.set_follows_timeline(false);
    //Act
    clock.tick(0.0);
    provider.time.set(20.1);
    let tick = clock.tick(1000.0);
    //Assert
    assert!(close(tick.time, 1.0));
    let frame = clock.timeline().expect("the timeline's time is still known");
    assert_eq!((frame.time, frame.following, frame.controlling), (20.1, false, false));
    assert!(!clock.follows_timeline());
}

#[test]
fn several_canvases_in_one_animation_frame_get_one_tick_of_a_following_clock() {
    //Arrange
    let provider = HandTimeline::at(0.0);
    let clock = as_clock(&provider);
    let mut state = ClockState::default();
    state.tick_with(0.0, Some(&clock), None);
    provider.time.set(0.016);
    let first = state.tick_with(16.0, Some(&clock), None);
    //Act: the second canvas, after the timeline moved on a little
    provider.time.set(0.02);
    let second = state.tick_with(16.0, Some(&clock), None);
    //Assert
    assert_eq!(first, second);
    assert_eq!(state.frames, 2);
}

#[test]
fn the_controller_hands_its_state_to_the_timeline_and_then_its_time_is_the_timelines() {
    //Arrange: a clock already at 3 s and paused-free at speed 1.5, a timeline at 40 s
    let _unregister = Unregister;
    let provider = HandTimeline::at(40.0);
    let clock = CanvasClock::new();
    clock.seek(3.0);
    clock.set_speed(1.5);
    clock.set_controls_timeline(true);
    timeline::register_clock_provider(as_clock(&provider));
    //Act
    let first = clock.tick(1000.0);
    provider.time.set(3.5);
    let second = clock.tick(1333.0);
    //Assert
    assert_eq!(provider.calls(), vec!["seek 3", "rate 1.5"], "only what differs: the timeline already runs");
    assert_eq!((first.time, first.delta), (3.0, 0.0));
    assert!(close(second.time, 3.5) && close(second.delta, 0.5), "the timeline's time, not 1.5 times its change: {second:?}");
    let frame = clock.timeline().expect("a frame timeline");
    assert!(frame.following && frame.controlling && frame.time == 3.5);
}

#[test]
fn the_controller_forwards_pause_resume_toggle_seek_and_speed_and_does_not_apply_its_speed_twice() {
    //Arrange
    let _unregister = Unregister;
    let provider = HandTimeline::at(0.0);
    timeline::register_clock_provider(as_clock(&provider));
    let clock = CanvasClock::new();
    clock.set_controls_timeline(true);
    clock.tick(0.0);
    provider.calls.borrow_mut().clear();
    //Act
    clock.set_speed(2.0);
    provider.time.set(1.0);
    let doubled = clock.tick(500.0);
    clock.pause();
    let paused = clock.tick(1000.0);
    clock.resume();
    assert!(clock.toggle());
    assert!(!clock.toggle());
    clock.seek(30.0);
    let sought = clock.tick(1016.0);
    //Assert
    assert_eq!(provider.calls(), vec!["rate 2", "pause", "resume", "pause", "resume", "seek 30"]);
    assert!(close(doubled.time, 1.0), "the timeline ran at rate 2; the clock does not double it again: {doubled:?}");
    assert_eq!(clock.speed(), 2.0);
    assert!(close(paused.time, 1.0) && paused.delta == 0.0);
    assert_eq!((sought.time, sought.delta), (30.0, 0.0));
    assert_eq!(clock.elapsed(), 30.0);
}

#[test]
fn a_second_controller_wins_and_the_first_follows_on_without_a_jump() {
    //Arrange
    let _unregister = Unregister;
    let provider = HandTimeline::at(0.0);
    timeline::register_clock_provider(as_clock(&provider));
    let first = CanvasClock::new();
    first.set_controls_timeline(true);
    first.tick(0.0);
    provider.time.set(1.0);
    first.tick(1000.0);
    //Act
    let second = CanvasClock::new();
    second.set_controls_timeline(true);
    provider.time.set(1.5);
    let demoted = first.tick(1500.0);
    provider.time.set(1.75);
    let following = first.tick(1750.0);
    provider.calls.borrow_mut().clear();
    first.pause();
    //Assert
    assert!(second.controls_timeline() && !first.controls_timeline());
    assert!(close(demoted.time, 1.5), "the frame of the change advances on frame time: {demoted:?}");
    assert!(close(following.time, 1.75) && close(following.delta, 0.25), "then it follows: {following:?}");
    assert!(first.timeline().is_some_and(|f| f.following && !f.controlling));
    assert!(provider.calls().is_empty(), "a clock that no longer controls pauses only itself");
}

#[test]
fn a_controller_that_stops_controlling_or_is_dropped_leaves_the_timeline_as_it_stands() {
    //Arrange
    let _unregister = Unregister;
    let provider = HandTimeline::at(0.0);
    timeline::register_clock_provider(as_clock(&provider));
    let controller = CanvasClock::new();
    controller.set_controls_timeline(true);
    controller.tick(0.0);
    controller.set_speed(0.5);
    provider.calls.borrow_mut().clear();
    //Act
    drop(controller);
    let next = CanvasClock::new();
    let other = CanvasClock::new();
    other.set_controls_timeline(true);
    other.set_controls_timeline(false);
    next.set_controls_timeline(true);
    //Assert
    assert!(provider.calls().is_empty(), "dropping the controller calls nothing");
    assert_eq!(provider.rate.get(), 0.5, "the timeline keeps the rate it was given");
    assert!(next.controls_timeline() && !other.controls_timeline());
}

#[test]
fn a_controller_with_no_timeline_registered_is_an_ordinary_clock_and_hands_over_when_one_is() {
    //Arrange
    let _unregister = Unregister;
    let clock = CanvasClock::new();
    clock.set_controls_timeline(true);
    clock.tick(0.0);
    clock.set_speed(2.0);
    let ordinary = clock.tick(1000.0);
    let provider = HandTimeline::at(0.0);
    timeline::register_clock_provider(as_clock(&provider));
    //Act
    let handed = clock.tick(1500.0);
    provider.time.set(3.25);
    let controlled = clock.tick(1750.0);
    //Assert
    assert!(close(ordinary.time, 2.0));
    assert!(close(handed.time, 3.0), "{handed:?}");
    assert_eq!(provider.calls(), vec!["seek 3", "rate 2"], "only what differs: the timeline already runs");
    assert!(close(controlled.time, 3.25), "{controlled:?}");
}

#[test]
fn a_jump_of_the_controlled_timeline_is_a_frame_with_delta_zero() {
    //Arrange
    let _unregister = Unregister;
    let provider = HandTimeline::at(0.0);
    timeline::register_clock_provider(as_clock(&provider));
    let clock = CanvasClock::new();
    clock.set_controls_timeline(true);
    clock.tick(0.0);
    //Act: the application seeks the timeline itself
    provider.seek(90.0);
    let jumped = clock.tick(16.0);
    //Assert
    assert_eq!((jumped.time, jumped.delta, jumped.previous), (90.0, 0.0, Some(0.0)));
}

#[test]
fn a_sound_at_a_point_starts_once_at_the_points_timeline_time_however_many_canvases_share_the_clock() {
    //Arrange: a follower with the lead turned off, a timeline offset by 100 s
    let _unregister = Unregister;
    let provider = HandTimeline::at(100.0);
    let sound = Rc::new(RecordingSound::default());
    timeline::register_clock_provider(as_clock(&provider));
    timeline::register_audio_provider(as_audio(&sound));
    let clock = CanvasClock::new();
    clock.set_sound_lead(0.0);
    clock.define_point("title in", 0.5);
    clock.play_sound_at_point("title in", "whoosh");
    clock.play_sound_at_point("title in", "whoosh");
    clock.tick(0.0);
    //Act: the step that reaches it, drawn by three canvases, then more frames
    provider.time.set(100.6);
    clock.tick(600.0);
    clock.tick(600.0);
    clock.tick(600.0);
    provider.time.set(101.0);
    clock.tick(1000.0);
    //Assert
    let played = sound.played();
    assert_eq!(played.len(), 1, "{played:?}");
    assert_eq!(played[0].0, "whoosh");
    assert!(close(played[0].1, 100.5), "the point's exact time on the timeline: {played:?}");
}

#[test]
fn a_sound_is_started_ahead_by_the_lead_at_its_future_time_and_not_again_when_reached() {
    //Arrange: a follower at speed 2 (one timeline second is two clock seconds)
    let _unregister = Unregister;
    let provider = HandTimeline::at(10.0);
    let sound = Rc::new(RecordingSound::default());
    timeline::register_clock_provider(as_clock(&provider));
    timeline::register_audio_provider(as_audio(&sound));
    let clock = CanvasClock::new();
    clock.set_speed(2.0);
    clock.define_point("beat", 1.3);
    clock.play_sound_at_point("beat", "drum");
    clock.tick(0.0);
    provider.time.set(10.5);
    clock.tick(500.0);
    //Act: at clock time 1.0 the point is 0.15 timeline seconds ahead, beyond the lead of 0.1; at 1.1 it is within it
    let before = sound.played();
    provider.time.set(10.55);
    clock.tick(550.0);
    let ahead = sound.played();
    provider.time.set(10.7);
    let reached = clock.tick(700.0);
    //Assert
    assert!(before.is_empty(), "{before:?}");
    assert_eq!(ahead.len(), 1);
    assert!(close(ahead[0].1, 10.65), "the point's future timeline time: {ahead:?}");
    assert!(close(reached.time, 1.4), "{reached:?}");
    assert_eq!(sound.played().len(), 1, "not again when the clock reaches it");
    assert!(sound.stopped().is_empty());
}

#[test]
fn a_pause_stops_a_sound_started_ahead_and_it_starts_again_when_the_point_is_reached() {
    //Arrange
    let _unregister = Unregister;
    let provider = HandTimeline::at(0.0);
    let sound = Rc::new(RecordingSound::default());
    timeline::register_clock_provider(as_clock(&provider));
    timeline::register_audio_provider(as_audio(&sound));
    let clock = CanvasClock::new();
    clock.define_point("hit", 1.05);
    clock.play_sound_at_point("hit", "bang");
    clock.tick(0.0);
    provider.time.set(1.0);
    clock.tick(1000.0);
    let ahead = sound.played.borrow()[0].2;
    //Act
    clock.pause();
    provider.time.set(3.0);
    clock.tick(3000.0);
    clock.resume();
    clock.tick(3016.0);
    provider.time.set(3.1);
    clock.tick(3100.0);
    //Assert
    assert_eq!(sound.stopped(), vec![ahead], "the sound started ahead is stopped by the pause");
    let played = sound.played();
    assert_eq!(played.len(), 2, "{played:?}");
    assert!(close(played[1].1, 3.05), "again, at the point's time on the timeline after the pause: {played:?}");
}

#[test]
fn seeks_start_only_the_sounds_of_a_point_exactly_at_the_new_time_and_a_seek_back_rearms_the_points() {
    //Arrange: a clock on frame time with a sound provider (no timeline: the sounds start now)
    let _unregister = Unregister;
    let sound = Rc::new(RecordingSound::default());
    timeline::register_audio_provider(as_audio(&sound));
    let clock = CanvasClock::new();
    clock.define_point("start", 0.0);
    clock.define_point("middle", 5.0);
    clock.define_point("end", 9.0);
    clock.play_sound_at_point("start", "music");
    clock.play_sound_at_point("middle", "bell");
    clock.play_sound_at_point("end", "gong");
    //Act
    clock.tick(0.0);
    let first = sound.played();
    clock.seek(7.0);
    clock.tick(16.0);
    let forward = sound.played();
    clock.tick(2016.0);
    let reached = sound.played();
    clock.seek(4.0);
    clock.tick(2032.0);
    clock.tick(3032.0);
    let back = sound.played();
    clock.seek(0.0);
    clock.tick(3048.0);
    //Assert
    assert_eq!(first, vec![("music".to_string(), f64::NEG_INFINITY)], "the first frame starts the point at its time; with no timeline, at a time already past (now)");
    assert_eq!(forward.len(), 1, "a seek forward starts none of the points it jumps over: {forward:?}");
    assert_eq!(reached.last().map(|p| p.0.as_str()), Some("gong"));
    assert_eq!(back.last().map(|p| p.0.as_str()), Some("bell"), "a seek back re-arms the points after the new time: {back:?}");
    assert_eq!(back.len(), 3);
    assert_eq!(sound.played().last().map(|p| p.0.as_str()), Some("music"), "seek(0) starts the sounds at 0");
    assert_eq!(sound.played().len(), 4);
    assert!(sound.stopped().is_empty(), "sounds already playing are never stopped by a seek");
}

#[test]
fn a_seek_while_paused_starts_the_point_at_the_new_time_when_the_clock_resumes() {
    //Arrange
    let _unregister = Unregister;
    let sound = Rc::new(RecordingSound::default());
    timeline::register_audio_provider(as_audio(&sound));
    let clock = CanvasClock::new();
    clock.define_point("verse", 2.0);
    clock.play_sound_at_point("verse", "voice");
    clock.tick(0.0);
    clock.pause();
    //Act
    clock.seek(2.0);
    clock.tick(16.0);
    clock.tick(32.0);
    let paused = sound.played();
    clock.resume();
    clock.tick(48.0);
    //Assert
    assert!(paused.is_empty(), "a paused clock starts nothing");
    assert_eq!(sound.played().len(), 1);
}

#[test]
fn a_stop_cue_stops_the_sounds_of_that_name_the_clock_started_at_the_points_time() {
    //Arrange
    let _unregister = Unregister;
    let provider = HandTimeline::at(0.0);
    let sound = Rc::new(RecordingSound::default());
    timeline::register_clock_provider(as_clock(&provider));
    timeline::register_audio_provider(as_audio(&sound));
    let clock = CanvasClock::new();
    clock.set_controls_timeline(true);
    clock.define_point("in", 0.0);
    clock.define_point("out", 0.5);
    clock.play_sound_at_point("in", "rain");
    clock.play_sound_at_point("in", "wind");
    clock.stop_sound_at_point("out", "rain");
    clock.tick(0.0);
    //Act: the step from 0.45 to 0.52 reaches "out" (never ahead of time)
    provider.time.set(0.45);
    clock.tick(450.0);
    let before = sound.stopped();
    provider.time.set(0.52);
    clock.tick(520.0);
    //Assert
    assert!(before.is_empty());
    let rain = sound.played.borrow()[0].2;
    assert_eq!(*sound.stopped.borrow(), vec![(rain, 0.5)], "at the point's time on the timeline");
}

#[test]
fn stop_cued_sounds_stops_what_the_cues_started_and_the_memory_is_bounded() {
    //Arrange: more started sounds than the clock remembers
    let _unregister = Unregister;
    let sound = Rc::new(RecordingSound::default());
    timeline::register_audio_provider(as_audio(&sound));
    let clock = CanvasClock::new();
    let count = REMEMBERED_SOUNDS + 6;
    for index in 0..count {
        let name = format!("p{index}");
        clock.define_point(&name, index as f64 * 0.1 + 0.1);
        clock.play_sound_at_point(&name, "tick");
    }
    clock.play_sound_at_point("p0", "nothing");
    clock.tick(0.0);
    clock.tick(100_000.0);
    //Act
    clock.stop_cued_sounds();
    clock.stop_cued_sounds();
    //Assert
    assert_eq!(sound.played().len(), count, "a name the provider does not know starts nothing");
    assert_eq!(sound.stopped().len(), REMEMBERED_SOUNDS, "the oldest are forgotten");
    assert_eq!(sound.stopped().first(), Some(&SoundId(7)));
}

#[test]
fn with_no_sound_provider_the_cues_do_nothing_and_one_registered_later_does_not_replay_past_points() {
    //Arrange
    let _unregister = Unregister;
    let clock = CanvasClock::new();
    clock.define_point("a", 0.5);
    clock.define_point("b", 1.5);
    clock.play_sound_at_point("a", "one");
    clock.play_sound_at_point("b", "two");
    clock.tick(0.0);
    clock.tick(1000.0);
    //Act
    let sound = Rc::new(RecordingSound::default());
    timeline::register_audio_provider(as_audio(&sound));
    clock.tick(1500.0);
    //Assert
    assert_eq!(sound.played(), vec![("two".to_string(), f64::NEG_INFINITY)]);
}

#[test]
fn removing_the_cues_of_a_point_stops_its_sounds_started_ahead_and_starts_them_no_more() {
    //Arrange
    let _unregister = Unregister;
    let provider = HandTimeline::at(0.0);
    let sound = Rc::new(RecordingSound::default());
    timeline::register_clock_provider(as_clock(&provider));
    timeline::register_audio_provider(as_audio(&sound));
    let clock = CanvasClock::new();
    clock.define_point("x", 0.55);
    clock.play_sound_at_point("x", "zap");
    clock.tick(0.0);
    provider.time.set(0.5);
    clock.tick(500.0);
    //Act
    assert!(clock.remove_sound_cues("x"));
    assert!(!clock.remove_sound_cues("x"));
    provider.time.set(0.6);
    clock.tick(600.0);
    //Assert
    assert_eq!(sound.played().len(), 1);
    assert_eq!(sound.stopped(), vec![SoundId(1)]);
}

#[test]
fn the_analysis_is_the_sound_providers_at_the_frames_timeline_time_and_none_without_a_timeline() {
    //Arrange
    let _unregister = Unregister;
    let clock = CanvasClock::new();
    let request = AnalysisRequest { spectrum_bands: 3, ..Default::default() };
    clock.tick(0.0);
    let nothing = clock.audio_analysis(&request);
    let sound = Rc::new(RecordingSound::default());
    timeline::register_audio_provider(as_audio(&sound));
    clock.tick(16.0);
    let no_timeline = clock.audio_analysis(&request);
    let provider = HandTimeline::at(12.5);
    timeline::register_clock_provider(as_clock(&provider));
    //Act
    clock.tick(32.0);
    let analysis = clock.audio_analysis(&request).expect("an analysis");
    //Assert
    assert_eq!(nothing, None);
    assert_eq!(no_timeline, None);
    assert_eq!(analysis.time, 12.5);
    assert_eq!(analysis.spectrum, vec![0.5; 3]);
}

#[test]
fn the_sound_lead_is_never_negative() {
    let clock = CanvasClock::new();
    assert_eq!(clock.sound_lead(), super::DEFAULT_SOUND_LEAD);
    clock.set_sound_lead(-1.0);
    assert_eq!(clock.sound_lead(), 0.0);
    clock.set_sound_lead(f64::INFINITY);
    assert_eq!(clock.sound_lead(), 0.0);
    clock.set_sound_lead(0.25);
    assert_eq!(clock.sound_lead(), 0.25);
}

/// A timeline that runs on from the moment of each call, as a real one does: while it runs its
/// time is `base + (perf - base_perf) / 1000 x rate`, where `perf` is the performance time the
/// test sets before each call (code inside a frame - a layer, a timer, an event - runs later than
/// the frame's timestamp). It reports its moves (`seek_count` from 1, one more per seek) unless
/// made with `not_reporting`, records its calls, and runs `hook` (with the call's name) from
/// every call, for the tests of providers that call back into a clock.
struct RealTimeline {
    perf: Cell<f64>,
    base: Cell<f64>,
    base_perf: Cell<f64>,
    rate: Cell<f64>,
    paused: Cell<bool>,
    moves: Cell<u64>,
    calls: RefCell<Vec<String>>,
    hook: RefCell<Option<Box<dyn Fn(&str)>>>,
}

impl RealTimeline {
    /// A running timeline at `time` at the performance time `perf`.
    fn at(time: f64, perf: f64) -> Rc<RealTimeline> {
        Rc::new(RealTimeline {
            perf: Cell::new(perf),
            base: Cell::new(time),
            base_perf: Cell::new(perf),
            rate: Cell::new(1.0),
            paused: Cell::new(false),
            moves: Cell::new(1),
            calls: RefCell::new(Vec::new()),
            hook: RefCell::new(None),
        })
    }

    fn not_reporting(time: f64, perf: f64) -> Rc<RealTimeline> {
        let provider = RealTimeline::at(time, perf);
        provider.moves.set(0);
        provider
    }

    fn time_at(&self, perf: f64) -> f64 {
        if self.paused.get() {
            self.base.get()
        } else {
            self.base.get() + (perf - self.base_perf.get()) / 1000.0 * self.rate.get()
        }
    }

    /// Takes a new base at the current performance time.
    fn reanchor(&self) {
        self.base.set(self.time_at(self.perf.get()));
        self.base_perf.set(self.perf.get());
    }

    fn call(&self, name: String) {
        self.calls.borrow_mut().push(name.clone());
        if let Some(hook) = self.hook.borrow().as_ref() {
            hook(&name);
        }
    }

    fn calls(&self) -> Vec<String> {
        self.calls.borrow().clone()
    }
}

impl ClockProvider for RealTimeline {
    fn now(&self) -> f64 {
        self.time_at(self.perf.get())
    }

    fn time_at_frame(&self, timestamp_ms: f64) -> f64 {
        if let Some(hook) = self.hook.borrow().as_ref() {
            hook("time_at_frame");
        }
        self.time_at(timestamp_ms)
    }

    fn state(&self) -> TimelineState {
        if self.paused.get() {
            TimelineState::Stopped
        } else {
            TimelineState::Running
        }
    }

    fn rate(&self) -> f64 {
        self.rate.get()
    }

    fn pause(&self) {
        self.reanchor();
        self.paused.set(true);
        self.call("pause".to_string());
    }

    fn resume(&self) {
        self.base_perf.set(self.perf.get());
        self.paused.set(false);
        self.call("resume".to_string());
    }

    fn seek(&self, seconds: f64) {
        self.base.set(seconds);
        self.base_perf.set(self.perf.get());
        if self.moves.get() != 0 {
            self.moves.set(self.moves.get() + 1);
        }
        self.call(format!("seek {seconds}"));
    }

    fn set_rate(&self, rate: f64) {
        self.reanchor();
        self.rate.set(rate);
        self.call(format!("rate {rate}"));
    }

    fn seek_count(&self) -> u64 {
        self.moves.get()
    }
}

fn real_clock(provider: &Rc<RealTimeline>) -> Rc<dyn ClockProvider> {
    provider.clone()
}

/// Draws one frame at `timestamp` (the performance time is the frame's timestamp).
fn frame(clock: &CanvasClock, provider: &RealTimeline, timestamp: f64) -> Tick {
    provider.perf.set(timestamp);
    clock.tick(timestamp)
}

#[test]
fn a_controller_that_has_not_run_yet_adopts_the_timelines_time_and_calls_nothing() {
    //Arrange: the application started an intro on the timeline in its setup; it has played 5.3 s
    let _unregister = Unregister;
    let provider = RealTimeline::at(0.0, 0.0);
    timeline::register_clock_provider(real_clock(&provider));
    let clock = CanvasClock::new();
    clock.set_controls_timeline(true);
    //Act
    let first = frame(&clock, &provider, 5300.0);
    let second = frame(&clock, &provider, 5316.0);
    //Assert
    assert!(provider.calls().is_empty(), "no seek, no rate, no resume: {:?}", provider.calls());
    assert!(close(first.time, 5.3) && first.delta == 0.0, "the timeline's time, adopted: {first:?}");
    assert!(close(second.time, 5.316) && close(second.delta, 0.016), "{second:?}");
    assert!(clock.timeline().is_some_and(|f| f.controlling));
}

#[test]
fn a_provider_registered_again_at_the_time_the_controller_has_is_not_moved() {
    //Arrange: a controller that has run for a while
    let _unregister = Unregister;
    let first = RealTimeline::at(0.0, 0.0);
    timeline::register_clock_provider(real_clock(&first));
    let clock = CanvasClock::new();
    clock.set_controls_timeline(true);
    let mut timestamp = 0.0;
    for _ in 0..30 {
        frame(&clock, &first, timestamp);
        timestamp += 16.0;
    }
    //Act: the application registers a new provider standing where the old one does
    let again = RealTimeline::at(first.time_at(timestamp), timestamp);
    timeline::register_clock_provider(real_clock(&again));
    let switched = frame(&clock, &again, timestamp);
    //Assert
    assert!(again.calls().is_empty(), "a timeline that agrees is not disturbed: {:?}", again.calls());
    assert!(close(switched.time, 0.48), "{switched:?}");
}

#[test]
fn taking_control_hands_over_only_what_differs() {
    //Arrange: a clock that ran on frame time to 1 s (no provider yet), then a timeline at its time
    let _unregister = Unregister;
    let clock = CanvasClock::new();
    clock.tick(0.0);
    clock.tick(1000.0);
    let provider = RealTimeline::at(1.016, 1016.0);
    timeline::register_clock_provider(real_clock(&provider));
    clock.set_controls_timeline(true);
    //Act: the same time, rate and state: nothing; then a paused clock at double speed elsewhere
    frame(&clock, &provider, 1016.0);
    let agreeing = provider.calls();
    let other = CanvasClock::new();
    other.tick(0.0);
    other.tick(1000.0);
    other.set_speed(2.0);
    other.tick(2000.0);
    other.pause();
    other.set_controls_timeline(true);
    let elsewhere = frame(&other, &provider, 2016.0);
    //Assert
    assert!(agreeing.is_empty(), "{agreeing:?}");
    assert_eq!(provider.calls(), vec!["seek 3", "rate 2", "pause"]);
    assert_eq!((elsewhere.time, elsewhere.delta), (3.0, 0.0));
    assert!(!clock.controls_timeline() && other.controls_timeline());
}

#[test]
fn the_newest_controller_taking_over_from_another_does_not_move_a_timeline_that_agrees() {
    //Arrange: a controller and a follower started together (two canvases, two tabs of a page)
    let _unregister = Unregister;
    let provider = RealTimeline::at(0.0, 0.0);
    timeline::register_clock_provider(real_clock(&provider));
    let first = CanvasClock::new();
    first.set_controls_timeline(true);
    let second = CanvasClock::new();
    let mut timestamp = 0.0;
    for _ in 0..20 {
        frame(&first, &provider, timestamp);
        frame(&second, &provider, timestamp);
        timestamp += 16.0;
    }
    //Act: control moves to the follower, and back
    second.set_controls_timeline(true);
    frame(&first, &provider, timestamp);
    frame(&second, &provider, timestamp);
    timestamp += 16.0;
    first.set_controls_timeline(true);
    frame(&first, &provider, timestamp);
    frame(&second, &provider, timestamp);
    //Assert
    assert!(provider.calls().is_empty(), "{:?}", provider.calls());
    assert!(close(first.elapsed(), second.elapsed()) && close(first.elapsed(), 0.336));
}

#[test]
fn the_controllers_seek_before_its_first_frame_reaches_the_timeline_once() {
    //Arrange: a page opened at ?t=12, sought before the canvas draws
    let _unregister = Unregister;
    let provider = RealTimeline::at(0.0, 0.0);
    timeline::register_clock_provider(real_clock(&provider));
    let clock = CanvasClock::new();
    clock.set_controls_timeline(true);
    provider.perf.set(990.0);
    clock.seek(12.0);
    //Act
    let first = frame(&clock, &provider, 1000.0);
    let second = frame(&clock, &provider, 1016.0);
    //Assert
    assert_eq!(provider.calls(), vec!["seek 12"], "the hand-over does not seek again");
    assert_eq!((first.time, first.delta), (12.0, 0.0), "the first frame shows the sought time");
    assert!(close(second.time, 12.026), "then the timeline's: {second:?}");
}

#[test]
fn the_controllers_own_seek_made_after_the_frames_timestamp_starts_the_sounds_at_that_time() {
    //Arrange: a controller whose animation loops back to 0 from inside a frame (a layer's render)
    let _unregister = Unregister;
    let provider = RealTimeline::at(0.0, 0.0);
    let sound = Rc::new(RecordingSound::default());
    timeline::register_clock_provider(real_clock(&provider));
    timeline::register_audio_provider(as_audio(&sound));
    let clock = CanvasClock::new();
    clock.set_controls_timeline(true);
    clock.define_point("start", 0.0);
    clock.define_point("verse", 2.0);
    clock.play_sound_at_point("start", "music");
    clock.play_sound_at_point("verse", "voice");
    let mut timestamp = 0.0;
    for _ in 0..60 {
        frame(&clock, &provider, timestamp);
        timestamp += 16.0;
    }
    let before = sound.played();
    //Act: 3 ms after the last frame's timestamp, seek(0); later, in the same way, seek(2)
    provider.perf.set(timestamp - 16.0 + 3.0);
    clock.seek(0.0);
    let restart = frame(&clock, &provider, timestamp);
    let on = frame(&clock, &provider, timestamp + 16.0);
    let timeline_on = provider.time_at(timestamp + 16.0);
    provider.perf.set(timestamp + 16.0 + 5.0);
    clock.seek(2.0);
    let verse = frame(&clock, &provider, timestamp + 32.0);
    //Assert
    assert_eq!(before, vec![("music".to_string(), 0.0)], "the first frame starts the point at its time");
    assert_eq!((restart.time, restart.delta), (0.0, 0.0), "the frame after the seek shows exactly 0");
    assert!(close(on.time, timeline_on) && close(timeline_on, 0.029), "then the timeline's time: {on:?}");
    assert_eq!(verse.time, 2.0);
    let played = sound.played();
    assert_eq!(played.len(), 3, "{played:?}");
    assert_eq!(played[1], ("music".to_string(), 0.0), "seek(0) starts the sounds at 0, at 0 on the timeline");
    assert_eq!(played[2], ("voice".to_string(), 2.0));
}

#[test]
fn a_reported_move_however_small_is_a_seek_and_a_sound_asked_for_ahead_is_asked_for_again() {
    //Arrange: a follower that asked for a sound ahead of its point
    let _unregister = Unregister;
    let provider = RealTimeline::at(0.0, 0.0);
    let sound = Rc::new(RecordingSound::default());
    timeline::register_clock_provider(real_clock(&provider));
    timeline::register_audio_provider(as_audio(&sound));
    let follower = CanvasClock::new();
    follower.define_point("p", 0.55);
    follower.play_sound_at_point("p", "x");
    let mut timestamp = 0.0;
    while follower.elapsed() < 0.45 {
        frame(&follower, &provider, timestamp);
        timestamp += 16.0;
    }
    let ahead = sound.played();
    //Act: someone nudges the timeline 30 ms on (a sound provider drops what was asked for ahead)
    provider.perf.set(timestamp - 10.0);
    provider.seek(provider.now() + 0.03);
    let nudged = frame(&follower, &provider, timestamp);
    for _ in 0..10 {
        timestamp += 16.0;
        frame(&follower, &provider, timestamp);
    }
    //Assert
    assert_eq!(ahead.len(), 1, "asked for ahead: {ahead:?}");
    assert_eq!(nudged.delta, 0.0, "a seek for the follower");
    assert!(follower.elapsed() > 0.6);
    let played = sound.played();
    assert_eq!(played.len(), 2, "asked for again after the move: {played:?}");
    assert!(close(played[1].1, 0.55), "the follower moved with the timeline, so the point's timeline time is the same: {played:?}");
    assert_eq!(sound.stopped(), vec![SoundId(1)], "the first request is stopped");
}

#[test]
fn a_timeline_change_without_a_reported_move_is_no_jump_however_large() {
    //Arrange: a controller at double speed; a point a little ahead; a follower beside it
    let _unregister = Unregister;
    let provider = RealTimeline::at(0.0, 0.0);
    let sound = Rc::new(RecordingSound::default());
    timeline::register_clock_provider(real_clock(&provider));
    timeline::register_audio_provider(as_audio(&sound));
    let clock = CanvasClock::new();
    clock.set_controls_timeline(true);
    clock.set_sound_lead(0.0);
    clock.set_speed(2.0);
    let follower = CanvasClock::new();
    let mut timestamp = 0.0;
    for _ in 0..10 {
        frame(&clock, &provider, timestamp);
        frame(&follower, &provider, timestamp);
        timestamp += 16.0;
    }
    let start = clock.elapsed();
    let follower_start = follower.elapsed();
    clock.define_point("hit", start + 0.3);
    clock.play_sound_at_point("hit", "bang");
    //Act: a 300 ms frame, with the speed back to 1 at 250 ms into it; then a 5 s hidden tab
    let last = timestamp - 16.0;
    provider.perf.set(last + 250.0);
    clock.set_speed(1.0);
    let slow = frame(&clock, &provider, last + 300.0);
    let followed = frame(&follower, &provider, last + 300.0);
    let hidden = frame(&follower, &provider, last + 5300.0);
    //Assert
    assert!(close(slow.delta, 0.55) && close(slow.time, start + 0.55), "time going by, not a seek: {slow:?}");
    assert_eq!(sound.played().len(), 1, "the point crossed in that frame starts its sound");
    assert!(close(followed.time, follower_start + 0.55) && followed.delta > 0.0, "{followed:?}");
    assert!(close(hidden.delta, 5.0), "a long frame is time going by: {hidden:?}");
}

#[test]
fn without_reported_moves_the_size_decides_with_the_larger_of_the_rates_before_and_after() {
    //Arrange: the same slow frame after a speed decrease, on a provider that reports no moves
    let _unregister = Unregister;
    let provider = RealTimeline::not_reporting(0.0, 0.0);
    timeline::register_clock_provider(real_clock(&provider));
    let clock = CanvasClock::new();
    clock.set_controls_timeline(true);
    clock.set_speed(2.0);
    let mut timestamp = 0.0;
    for _ in 0..10 {
        frame(&clock, &provider, timestamp);
        timestamp += 16.0;
    }
    let start = clock.elapsed();
    let last = timestamp - 16.0;
    provider.perf.set(last + 250.0);
    clock.set_speed(1.0);
    //Act
    let slow = frame(&clock, &provider, last + 300.0);
    provider.perf.set(last + 310.0);
    provider.seek(40.0);
    let jumped = frame(&clock, &provider, last + 316.0);
    //Assert
    assert!(close(slow.time, start + 0.55) && slow.delta > 0.0, "not a jump: {slow:?}");
    assert!(close(jumped.time, 40.006) && jumped.delta == 0.0, "a large change is still a jump: {jumped:?}");
    assert_eq!(provider.seek_count(), 0);
}

#[test]
fn a_follower_of_a_timeline_that_does_not_report_moves_still_takes_a_large_jump_as_a_seek() {
    //Arrange
    let provider = HandTimeline::not_reporting(10.0);
    let clock = as_clock(&provider);
    let mut state = ClockState::default();
    state.tick_with(0.0, Some(&clock), None);
    //Act: the timeline set 30 s on without a seek the clock could see counted
    provider.time.set(40.0);
    let forward = state.tick_with(16.0, Some(&clock), None);
    provider.time.set(40.016);
    let on = state.tick_with(32.0, Some(&clock), None);
    //Assert
    assert!(close(forward.time, 30.0) && forward.delta == 0.0, "{forward:?}");
    assert!(close(on.time, 30.016) && close(on.delta, 0.016), "{on:?}");
}

#[test]
fn at_a_low_frame_rate_a_sound_is_still_asked_for_before_its_time() {
    //Arrange: four frames a second, the default lead of a tenth of a second
    let _unregister = Unregister;
    let provider = RealTimeline::at(0.0, 0.0);
    let sound = Rc::new(RecordingSound::default());
    timeline::register_clock_provider(real_clock(&provider));
    timeline::register_audio_provider(as_audio(&sound));
    let clock = CanvasClock::new();
    clock.define_point("p", 1.4);
    clock.play_sound_at_point("p", "x");
    //Act
    let mut asked = None;
    for index in 0..10 {
        let timestamp = f64::from(index) * 250.0;
        frame(&clock, &provider, timestamp);
        if asked.is_none() && !sound.played().is_empty() {
            asked = Some(provider.time_at(timestamp));
        }
    }
    //Assert
    let played = sound.played();
    assert_eq!(played.len(), 1, "{played:?}");
    let asked = asked.expect("asked for");
    assert!(played[0].1 > asked, "asked for its time ({}) before it, at {asked}", played[0].1);
    assert!(close(played[0].1, 1.4));
    assert_eq!(clock.sound_lead(), super::DEFAULT_SOUND_LEAD, "the option is unchanged");
}

#[test]
fn one_long_frame_interval_does_not_stretch_the_lead() {
    //Arrange: frames every 16 ms, then a page hidden for 10 s
    let _unregister = Unregister;
    let provider = RealTimeline::at(0.0, 0.0);
    let sound = Rc::new(RecordingSound::default());
    timeline::register_clock_provider(real_clock(&provider));
    timeline::register_audio_provider(as_audio(&sound));
    let clock = CanvasClock::new();
    clock.define_point("later", 10.5);
    clock.play_sound_at_point("later", "x");
    frame(&clock, &provider, 0.0);
    frame(&clock, &provider, 16.0);
    frame(&clock, &provider, 32.0);
    //Act
    let after = frame(&clock, &provider, 10_032.0);
    //Assert
    assert!(close(after.time, 10.032));
    assert!(sound.played().is_empty(), "0.47 s ahead is beyond the lead: {:?}", sound.played());
}

#[test]
fn a_stop_and_a_play_of_one_sound_at_one_point_restart_it_with_or_without_the_lead() {
    for lead in [DEFAULT_LEAD_FOR_TESTS, 0.0] {
        for stop_first in [true, false] {
            //Arrange: a loop started at "a" and restarted at "b"
            let _unregister = Unregister;
            let provider = RealTimeline::at(0.0, 0.0);
            let sound = Rc::new(RecordingSound::default());
            timeline::register_clock_provider(real_clock(&provider));
            timeline::register_audio_provider(as_audio(&sound));
            let clock = CanvasClock::new();
            clock.set_sound_lead(lead);
            clock.define_point("a", 0.2);
            clock.define_point("b", 0.5);
            clock.play_sound_at_point("a", "loop");
            if stop_first {
                clock.stop_sound_at_point("b", "loop");
                clock.play_sound_at_point("b", "loop");
            } else {
                clock.play_sound_at_point("b", "loop");
                clock.stop_sound_at_point("b", "loop");
            }
            //Act
            let mut timestamp = 0.0;
            for _ in 0..60 {
                frame(&clock, &provider, timestamp);
                timestamp += 16.0;
            }
            //Assert
            let played: Vec<SoundId> = sound.played.borrow().iter().map(|(_, _, id)| *id).collect();
            assert_eq!(played.len(), 2, "lead {lead}, stop first {stop_first}: {played:?}");
            assert_eq!(sound.stopped(), vec![played[0]], "lead {lead}, stop first {stop_first}: only the loop of \"a\" is stopped");
        }
    }
}

const DEFAULT_LEAD_FOR_TESTS: f64 = super::DEFAULT_SOUND_LEAD;

#[test]
fn a_stop_cue_stops_the_sound_its_point_started_in_an_earlier_reaching() {
    //Arrange: at "b" the loop is stopped and started again; the clock passes "b" twice
    let _unregister = Unregister;
    let sound = Rc::new(RecordingSound::default());
    timeline::register_audio_provider(as_audio(&sound));
    let clock = CanvasClock::new();
    clock.define_point("b", 0.5);
    clock.stop_sound_at_point("b", "loop");
    clock.play_sound_at_point("b", "loop");
    clock.tick(0.0);
    clock.tick(600.0);
    //Act: back before "b", and over it again
    clock.seek(0.0);
    clock.tick(616.0);
    clock.tick(1216.0);
    //Assert
    let played: Vec<SoundId> = sound.played.borrow().iter().map(|(_, _, id)| *id).collect();
    assert_eq!(played.len(), 2);
    assert_eq!(sound.stopped(), vec![played[0]], "the second reaching stops the first one's loop");
}

#[test]
fn a_timeline_time_that_is_not_a_number_runs_that_frame_on_frame_time_and_freezes_nothing() {
    //Arrange: a timeline that gives NaN for one frame, and a speed change right after it
    struct Flaky {
        broken: Cell<bool>,
    }
    impl ClockProvider for Flaky {
        fn now(&self) -> f64 {
            0.0
        }
        fn time_at_frame(&self, timestamp_ms: f64) -> f64 {
            if self.broken.get() {
                f64::NAN
            } else {
                timestamp_ms / 1000.0
            }
        }
        fn state(&self) -> TimelineState {
            TimelineState::Running
        }
        fn rate(&self) -> f64 {
            1.0
        }
        fn pause(&self) {}
        fn resume(&self) {}
        fn seek(&self, _seconds: f64) {}
        fn set_rate(&self, _rate: f64) {}
    }
    let _unregister = Unregister;
    let provider = Rc::new(Flaky { broken: Cell::new(false) });
    timeline::register_clock_provider(provider.clone());
    let follower = CanvasClock::new();
    let controller = CanvasClock::new();
    controller.set_controls_timeline(true);
    for clock in [&follower, &controller] {
        clock.tick(0.0);
        clock.tick(16.0);
    }
    //Act
    provider.broken.set(true);
    let broken = (follower.tick(32.0), controller.tick(32.0));
    let broken_timeline = follower.timeline();
    provider.broken.set(false);
    follower.set_speed(1.0);
    let mut last = (broken.0, broken.1);
    for index in 3..10 {
        last = (follower.tick(f64::from(index) * 16.0), controller.tick(f64::from(index) * 16.0));
    }
    //Assert
    assert!(close(broken.0.time, 0.032) && close(broken.1.time, 0.032), "frame time for that frame: {broken:?}");
    assert_eq!(broken_timeline, None, "no timeline time for that frame");
    assert!(close(last.0.time, 0.144) && close(last.1.time, 0.144), "nothing frozen: {last:?}");
    assert!(follower.timeline().is_some_and(|f| f.following && f.time == 0.144));
}

#[test]
fn providers_may_call_back_into_the_clock_from_every_call() {
    //Arrange: a timeline and a sound provider that read and change the clock from inside their calls
    let _unregister = Unregister;
    let provider = RealTimeline::at(0.0, 0.0);
    let sound = Rc::new(CallingBackSound::default());
    timeline::register_clock_provider(real_clock(&provider));
    timeline::register_audio_provider(sound.clone());
    let clock = CanvasClock::new();
    let reader = clock.clone();
    *provider.hook.borrow_mut() = Some(Box::new(move |_call| {
        let _ = (reader.elapsed(), reader.is_paused(), reader.points(), reader.timeline(), reader.frames());
    }));
    *sound.clock.borrow_mut() = Some(clock.clone());
    clock.set_speed(2.0);
    clock.seek(3.0);
    clock.set_controls_timeline(true);
    clock.define_point("hit", 3.0);
    clock.define_point("later", 3.2);
    clock.play_sound_at_point("hit", "bang");
    clock.play_sound_at_point("later", "pause me");
    clock.stop_sound_at_point("later", "bang");
    //Act: the hand-over (seek, rate), the sounds (play, stop), and a pause from inside a play
    let mut timestamp = 0.0;
    for _ in 0..20 {
        frame(&clock, &provider, timestamp);
        timestamp += 16.0;
    }
    clock.toggle();
    clock.stop_cued_sounds();
    //Assert
    assert_eq!(provider.calls()[..2], ["seek 3".to_string(), "rate 2".to_string()]);
    assert!(sound.played.borrow().iter().any(|name| name == "pause me"));
    assert!(!clock.is_paused(), "paused from inside a play, resumed by the toggle");
    assert!(sound.calls_back.get() > 0);
    *provider.hook.borrow_mut() = None;
    *sound.clock.borrow_mut() = None;
}

/// Sound that reads the clock from every call, and pauses it from the play of "pause me".
#[derive(Default)]
struct CallingBackSound {
    next: Cell<u64>,
    played: RefCell<Vec<String>>,
    clock: RefCell<Option<CanvasClock>>,
    calls_back: Cell<u32>,
}

impl CallingBackSound {
    fn read_clock(&self) {
        if let Some(clock) = self.clock.borrow().as_ref() {
            let _ = (clock.elapsed(), clock.timeline(), clock.sound_lead());
            self.calls_back.set(self.calls_back.get() + 1);
        }
    }
}

impl AudioProvider for CallingBackSound {
    fn play(&self, name: &str, _at: f64) -> Option<SoundId> {
        self.read_clock();
        if name == "pause me" {
            let clock = self.clock.borrow().clone();
            if let Some(clock) = clock {
                clock.pause();
            }
        }
        self.played.borrow_mut().push(name.to_string());
        self.next.set(self.next.get() + 1);
        Some(SoundId(self.next.get()))
    }

    fn stop(&self, _sound: SoundId, _at: f64) {
        self.read_clock();
    }

    fn analysis(&self, _at: f64, _request: &AnalysisRequest) -> Option<AudioAnalysis> {
        self.read_clock();
        None
    }
}

#[test]
fn a_provider_may_register_providers_and_change_the_controller_from_inside_a_frame() {
    //Arrange: a timeline whose rate change (the hand-over) registers another timeline and makes
    //another clock the controller, and whose seek seeks the clock that called it
    let _unregister = Unregister;
    let provider = RealTimeline::at(0.0, 0.0);
    timeline::register_clock_provider(real_clock(&provider));
    let clock = CanvasClock::new();
    let other = CanvasClock::new();
    let replacement = RealTimeline::at(50.0, 0.0);
    let (caller, next, spare, sought) = (clock.clone(), other.clone(), replacement.clone(), Cell::new(false));
    *provider.hook.borrow_mut() = Some(Box::new(move |call| {
        if call.starts_with("rate") {
            timeline::register_clock_provider(spare.clone());
            next.set_controls_timeline(true);
        } else if call.starts_with("seek") && !sought.replace(true) {
            caller.seek(1.0);
        }
    }));
    clock.tick(0.0);
    clock.tick(1000.0);
    clock.set_speed(2.0);
    clock.set_controls_timeline(true);
    //Act
    provider.perf.set(1016.0);
    let handed = clock.tick(1016.0);
    replacement.perf.set(1032.0);
    let after = clock.tick(1032.0);
    //Assert
    let calls = provider.calls();
    assert_eq!(calls.len(), 3, "{calls:?}");
    assert!(calls[0].starts_with("seek 1.03") && calls[1] == "seek 1" && calls[2] == "rate 2", "the hand-over, and the seek made from inside it: {calls:?}");
    assert!(close(handed.time, 1.032), "{handed:?}");
    assert_eq!(after.time, 1.0, "the seek made from inside the provider: {after:?}");
    assert!(other.controls_timeline() && !clock.controls_timeline());
    assert!(clock.timeline().is_some_and(|f| f.following && !f.controlling && f.time == 50.0 + 1.032));
    *provider.hook.borrow_mut() = None;
}
