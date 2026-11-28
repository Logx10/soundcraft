//! A recording and reamp layout for electric guitar.
//!
//! The DI stays available for reamping, while the amp print and doubles feed
//! one stereo guitar bus. Reference audio reaches the main mix separately.

use soundcraft_model::{ChannelFormat, Route, Session, TrackKind};
use soundcraft_time::SampleRate;

pub fn guitar_session(name: &str, sample_rate: SampleRate) -> Session {
    let mut session = Session::new(name, sample_rate);
    let guitar_bus = session.add_bus("Guitars", ChannelFormat::Stereo);

    let di = session.add_track(TrackKind::Audio, ChannelFormat::Mono, Some("Guitar DI"));
    if let Some(track) = session.track_mut(di) {
        track.mixer.input = crate::no_input::first_input(ChannelFormat::Mono);
        track.mixer.mute = true;
        track.color = soundcraft_model::TRACK_COLORS[5];
    }

    let amp = session.add_track(TrackKind::Audio, ChannelFormat::Stereo, Some("Guitar Amp"));
    if let Some(track) = session.track_mut(amp) {
        track.mixer.output = Route::Bus(guitar_bus);
        track.color = soundcraft_model::TRACK_COLORS[3];
    }

    for (name, pan, color) in [("Double L", -1.0, 2), ("Double R", 1.0, 4)] {
        let id = session.add_track(TrackKind::Audio, ChannelFormat::Mono, Some(name));
        if let Some(track) = session.track_mut(id) {
            track.mixer.output = Route::Bus(guitar_bus);
            track.mixer.pan = vec![pan];
            track.color = soundcraft_model::TRACK_COLORS[color];
        }
    }

    let reference = session.add_track(TrackKind::Audio, ChannelFormat::Stereo, Some("Reference"));
    if let Some(track) = session.track_mut(reference) {
        track.mixer.mute = true;
        track.color = soundcraft_model::TRACK_COLORS[11];
    }

    let aux = session.add_track(TrackKind::Aux, ChannelFormat::Stereo, Some("Guitar Bus"));
    if let Some(track) = session.track_mut(aux) {
        track.mixer.input = Route::Bus(guitar_bus);
        track.color = soundcraft_model::TRACK_COLORS[3];
    }
    session.add_track(TrackKind::Master, ChannelFormat::Stereo, Some("Master"));
    session.edit.selected_tracks = vec![di];
    session
}
