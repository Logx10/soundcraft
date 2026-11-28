use craft_audio::AudioBuffer;
use serde_json::json;
use soundcraft_engine::{Engine, edit, io};
use soundcraft_model::{Clip, FileFormat};
use soundcraft_time::Range;

fn add_tone(engine: &mut Engine, name: &str, level: f32) {
    let session = engine.session_mut();
    let track = session.track_by_name(name).unwrap().id;
    let audio = AudioBuffer { sample_rate: session.sample_rate.hz(), channels: vec![vec![level; 128]] };
    let source = io::add_source(session, name, audio, None, FileFormat::Wav);
    let clip = Clip::audio(session.new_clip_id(), name, source, 0, 0, 128);
    edit::place_clip(session, track, clip);
}

fn mix(engine: &Engine) -> Vec<Vec<f32>> {
    soundcraft_mix::render_range(engine.session(), Range::new(0, 128), 128)
}

#[test]
fn guitar_template_keeps_di_silent_and_routes_amp_and_doubles_to_stereo() {
    let mut engine = Engine::default();
    engine.execute("session.new", &json!({"name": "Take", "template": "guitar"})).unwrap();
    let session = engine.session();
    assert_eq!(session.name, "Take");
    assert!(session.track_by_name("Guitar DI").unwrap().mixer.mute);
    assert!(session.track_by_name("Reference").unwrap().mixer.mute);
    assert!(session.bus_by_name("Guitars").is_some());

    add_tone(&mut engine, "Guitar DI", 0.5);
    assert!(mix(&engine).iter().flatten().all(|sample| sample.abs() < 1e-6));

    add_tone(&mut engine, "Guitar Amp", 0.25);
    let amp = mix(&engine);
    assert!(amp.iter().all(|channel| channel.iter().any(|sample| sample.abs() > 0.01)));

    add_tone(&mut engine, "Double L", 0.25);
    let left = mix(&engine);
    assert!(left[0][32] > amp[0][32]);
    assert!((left[1][32] - amp[1][32]).abs() < 1e-6);

    add_tone(&mut engine, "Double R", 0.25);
    let both = mix(&engine);
    assert!(both[1][32] > left[1][32]);
    assert!((both[0][32] - left[0][32]).abs() < 1e-6);

    engine.execute("mix.phase_invert", &json!({"track": "Double R", "value": true})).unwrap();
    let inverted = mix(&engine);
    assert!(inverted[1][32] < both[1][32]);
    assert!((inverted[0][32] - both[0][32]).abs() < 1e-6);
}

#[test]
fn invalid_template_does_not_replace_the_current_session() {
    let mut engine = Engine::default();
    engine.execute("session.new", &json!({"name": "Keep"})).unwrap();
    assert!(engine.execute("session.new", &json!({"template": "unknown"})).is_err());
    assert_eq!(engine.session().name, "Keep");
}
