use rdev::{listen, EventType, Key};
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink};
use std::fs::File;
use std::io::BufReader;
use std::sync::{Arc, Mutex};

struct Maestro {
    _stream: OutputStream,
    handle: OutputStreamHandle,
    // A list of active "voices" (sinks)
    voices: Mutex<Vec<Sink>>,
}

impl Maestro {
    fn new() -> Self {
        let (_stream, handle) = OutputStream::try_default().expect("Audio error");
        Self { 
            _stream, 
            handle, 
            voices: Mutex::new(Vec::new()) 
        }
    }

    fn play_note(&self, file_name: &str) {
        let path = format!("assets/piano/{}", file_name);
        if let Ok(file) = File::open(path) {
            let source = Decoder::new(BufReader::new(file)).unwrap();
            let sink = Sink::try_new(&self.handle).unwrap();
            
            // AI VOLUME LOGIC:
            // Set volume low enough so that 4-5 notes together don't clip
            sink.set_volume(0.35); 
            sink.append(source);

            let mut voices = self.voices.lock().unwrap();
            
            // VOICE STEALING: 
            // If more than 6 notes are playing, remove the oldest one
            // This prevents the "fuzz/static" from too many overlapping waves
            if voices.len() >= 6 {
                voices.remove(0); // The oldest sink is dropped/stopped
            }
            
            voices.push(sink);
            
            // Clean up finished sounds periodically
            voices.retain(|s| !s.empty());
        }
    }
}

fn main() {
    let engine = Arc::new(Maestro::new());
    println!("🎹 STABLE PIANO ENGINE STARTING...");
    println!("(Voice Limiting Active: Max 6 overlapping notes)");

    let e = engine.clone();
    if let Err(_) = listen(move |event| {
        if let EventType::KeyPress(k) = event.event_type {
            let note = match k {
                Key::KeyA | Key::KeyQ => "key01.mp3",
                Key::KeyS | Key::KeyW => "key03.mp3",
                Key::KeyD | Key::KeyE => "key05.mp3",
                Key::KeyF | Key::KeyR => "key06.mp3",
                Key::KeyG | Key::KeyT => "key08.mp3",
                Key::KeyH | Key::KeyY => "key10.mp3",
                Key::KeyJ | Key::KeyU => "key12.mp3",
                Key::KeyK | Key::KeyI => "key13.mp3",
                Key::Space => "key01.mp3",
                _ => "key13.mp3",
            };

            e.play_note(note);
        }
    }) {
        println!("Error: Listener failed.");
    }
}