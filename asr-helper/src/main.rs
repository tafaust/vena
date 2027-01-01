use std::ffi::{CString, c_char, c_float, c_int, c_void};
use std::io::{self, Write};
use std::path::PathBuf;
use std::os::unix::ffi::OsStrExt;
use std::thread;
use std::time::{Duration, Instant};

unsafe extern "C" {
    fn vena_mic_open(out: *mut *mut c_void) -> c_int;
    fn vena_mic_read(mic: *mut c_void, dst: *mut c_float, cap: usize, n: *mut usize) -> c_int;
    fn vena_mic_close(mic: *mut c_void);
    fn vena_decode(file: *const c_char, out: *mut c_float, capacity: usize, written: *mut usize) -> c_int;
}

const HELP: &str = "vena-asr --model DIR [--language en] [--seconds 15] [--audio FILE]\n\
DIR contains uncompressed model.tzf and silero_vad.onnx. Default input: microphone.\n\
Microphone mode waits for speech, then stops when the phrase ends.\n\
--seconds is how long to wait for speech to start (1–15).\n\
Audio files: WAV, FLAC or MP3, maximum 15 seconds. Output: transcript only.\n\
No network access, no recording saved.";
const MAX_SECONDS: usize = 15;
const SAMPLE_RATE: usize = 16_000;
const VAD_ON: f32 = 0.5;
const VAD_OFF: f32 = 0.35;
const VAD_CHUNK: usize = 512;
const END_SILENCE: Duration = Duration::from_millis(700);
const MAX_UTTERANCE: Duration = Duration::from_secs(6);
const MAX_LISTEN: Duration = Duration::from_secs(60);

struct Options {
    model: PathBuf,
    language: String,
    seconds: usize,
    audio: Option<PathBuf>,
}

struct Mic(*mut c_void);

impl Mic {
    fn open() -> Result<Self, String> {
        let mut handle = std::ptr::null_mut();
        // SAFETY: vena_mic_open writes a live capture handle or leaves it null.
        let rc = unsafe { vena_mic_open(&mut handle) };
        if rc != 0 || handle.is_null() {
            return Err("microphone capture failed; check the default input and OS microphone permission".into());
        }
        Ok(Mic(handle))
    }

    fn read(&mut self, dst: &mut [f32]) -> Result<usize, String> {
        let mut n = 0usize;
        // SAFETY: handle stays open until Drop; dst is a valid writable buffer.
        let rc = unsafe { vena_mic_read(self.0, dst.as_mut_ptr(), dst.len(), &mut n) };
        if rc != 0 {
            return Err("microphone capture failed; check the default input and OS microphone permission".into());
        }
        Ok(n)
    }
}

impl Drop for Mic {
    fn drop(&mut self) {
        // SAFETY: handle was returned by vena_mic_open and is closed once.
        unsafe { vena_mic_close(self.0) }
    }
}

fn options() -> Result<Option<Options>, String> {
    let mut args = std::env::args_os().skip(1);
    let mut model = None;
    let mut language = "en".to_owned();
    let mut seconds = 15;
    let mut audio = None;
    while let Some(flag) = args.next() {
        if flag == "--help" || flag == "-h" {
            println!("{HELP}");
            return Ok(None);
        }
        let value = args.next().ok_or("missing argument value")?;
        match flag.to_str() {
            Some("--model") => model = Some(PathBuf::from(value)),
            Some("--language") => language = value.into_string().map_err(|_| "invalid language")?,
            Some("--seconds") => seconds = value.to_str().ok_or("invalid duration")?.parse().map_err(|_| "invalid duration")?,
            Some("--audio") => audio = Some(PathBuf::from(value)),
            _ => return Err("unknown argument".into()),
        }
    }
    if !(1..=MAX_SECONDS).contains(&seconds) {
        return Err("duration must be 1–15 seconds".into());
    }
    if language.is_empty() || language.len() > 24 || !language.bytes().all(|b| b.is_ascii_alphabetic() || b == b'-') {
        return Err("invalid language code".into());
    }
    Ok(Some(Options { model: model.ok_or("--model is required")?, language, seconds, audio }))
}

fn decode_file(path: &PathBuf) -> Result<Vec<f32>, String> {
    let md = std::fs::metadata(path).map_err(|_| "cannot read audio file")?;
    if !md.is_file() || md.len() > 64 * 1024 * 1024 {
        return Err("audio must be a regular file, at most 64 MiB".into());
    }
    let filename = CString::new(path.as_os_str().as_bytes()).map_err(|_| "invalid audio path")?;
    let capacity = MAX_SECONDS * SAMPLE_RATE;
    let mut data = vec![0.0f32; capacity];
    let mut written = 0usize;
    // SAFETY: NUL-terminated path, owned initialized float buffer and valid out pointer
    // live for the complete synchronous call.
    let result = unsafe { vena_decode(filename.as_ptr(), data.as_mut_ptr(), capacity, &mut written) };
    if result != 0 || written > capacity {
        return Err("cannot decode audio; use a WAV/FLAC/MP3 file between 0.5 and 15 seconds".into());
    }
    data.truncate(written);
    if data.iter().any(|x| !x.is_finite()) {
        return Err("non-finite audio sample".into());
    }
    Ok(data)
}

fn words_text(words: &[tinyasr::Word]) -> String {
    let mut out = String::new();
    for word in words {
        if !word.join && !out.is_empty() {
            out.push(' ');
        }
        out.push_str(&word.text);
    }
    out
}

fn sanitize_hearing(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

fn show_hearing(text: &str) {
    let cleaned = sanitize_hearing(text);
    let shown = if cleaned.is_empty() { "listening" } else { cleaned.as_str() };
    eprint!("\r\x1b[2K  hearing   {shown}");
    let _ = io::stderr().flush();
}

fn clear_hearing() {
    eprint!("\r\x1b[2K");
    let _ = io::stderr().flush();
}

fn take_commit(events: Vec<tinyasr::Event>, live: &mut String) -> Option<String> {
    let mut committed = None;
    for event in events {
        match event {
            tinyasr::Event::Partial { open, tail } => {
                let mut words = open;
                words.extend(tail);
                *live = words_text(&words);
                show_hearing(live);
            }
            tinyasr::Event::Commit(words) | tinyasr::Event::Replace(words) => {
                let text = words_text(&words);
                if !text.trim().is_empty() {
                    committed = Some(text);
                }
            }
            tinyasr::Event::Eou { .. } => {}
        }
    }
    committed
}

fn finish_transcript(session: &mut tinyasr::Session<'_>, live: &str) -> Result<String, String> {
    let mut shown = live.to_owned();
    let mut text = take_commit(session.finish(), &mut shown).unwrap_or(shown);
    clear_hearing();
    text = text.trim().to_owned();
    if text.is_empty() || text.chars().any(|c| c.is_control()) {
        return Err("no usable speech recognized".into());
    }
    if text.len() > 1024 {
        return Err("recognition output exceeded the command length limit".into());
    }
    Ok(text)
}

fn recognize_file(models: &tinyasr::Models, language: &str, samples: &[f32]) -> Result<String, String> {
    let mut recognition = tinyasr::Transcription::new(models, language, tinyasr::DEFAULT_BEAM)?;
    recognition.push(samples);
    recognition.finish();
    let mut transcript = String::new();
    for piece in recognition {
        for word in piece {
            if !word.join && !transcript.is_empty() {
                transcript.push(' ');
            }
            transcript.push_str(&word.text);
            if transcript.len() > 1024 {
                return Err("recognition output exceeded the command length limit".into());
            }
        }
    }
    let transcript = transcript.trim().to_owned();
    if transcript.is_empty() || transcript.chars().any(|c| c.is_control()) {
        return Err("no usable speech recognized".into());
    }
    Ok(transcript)
}

struct SpeechGate {
    vad: tinyasr::Vad,
    state: tinyasr::VadState,
    pending: Vec<f32>,
    speaking: bool,
}

impl SpeechGate {
    fn open(path: &PathBuf) -> Result<Self, String> {
        let bytes = std::fs::read(path).map_err(|_| "model file missing: install the local model first")?;
        Ok(Self {
            vad: tinyasr::Vad::from_onnx(&bytes).map_err(str::to_owned)?,
            state: tinyasr::VadState::new(),
            pending: Vec::new(),
            speaking: false,
        })
    }

    fn push(&mut self, samples: &[f32]) -> bool {
        self.pending.extend_from_slice(samples);
        let mut voiced = false;
        while self.pending.len() >= VAD_CHUNK {
            let chunk: Vec<f32> = self.pending.drain(..VAD_CHUNK).collect();
            let p = self.vad.chunk(&mut self.state, &chunk);
            if self.speaking {
                if p > VAD_OFF {
                    voiced = true;
                } else {
                    self.speaking = false;
                }
            } else if p > VAD_ON {
                self.speaking = true;
                voiced = true;
            }
        }
        voiced || self.speaking
    }
}

fn recognize_mic(models: &tinyasr::Models, vad_path: &PathBuf, language: &str, wait_secs: usize) -> Result<String, String> {
    let mut session = tinyasr::Session::new(models, language, tinyasr::Options::default())?;
    let mut gate = SpeechGate::open(vad_path)?;
    let mut mic = Mic::open()?;
    eprintln!("Listening. Speak a command.");
    show_hearing("");
    let started = Instant::now();
    let mut last_voice = Instant::now();
    let mut spoke_at: Option<Instant> = None;
    let mut heard_speech = false;
    let mut live = String::new();
    let mut chunk = vec![0.0f32; 640];
    loop {
        let n = mic.read(&mut chunk)?;
        if n == 0 {
            thread::sleep(Duration::from_millis(10));
        } else {
            if gate.push(&chunk[..n]) {
                heard_speech = true;
                last_voice = Instant::now();
                if spoke_at.is_none() {
                    spoke_at = Some(Instant::now());
                }
            }
            if let Some(done) = take_commit(session.push(&chunk[..n]), &mut live) {
                clear_hearing();
                let text = done.trim().to_owned();
                if text.is_empty() || text.chars().any(|c| c.is_control()) {
                    return Err("no usable speech recognized".into());
                }
                if text.len() > 1024 {
                    return Err("recognition output exceeded the command length limit".into());
                }
                return Ok(text);
            }
            if !live.is_empty() {
                heard_speech = true;
                if spoke_at.is_none() {
                    spoke_at = Some(Instant::now());
                }
            }
        }
        if !heard_speech && last_voice.elapsed() >= Duration::from_secs(wait_secs as u64) {
            clear_hearing();
            return Err("no speech heard".into());
        }
        if heard_speech && !live.is_empty() && last_voice.elapsed() >= END_SILENCE {
            return finish_transcript(&mut session, &live);
        }
        if spoke_at.is_some_and(|t| t.elapsed() >= MAX_UTTERANCE) {
            return finish_transcript(&mut session, &live);
        }
        if started.elapsed() >= MAX_LISTEN {
            clear_hearing();
            return Err("no speech heard".into());
        }
    }
}

fn run() -> Result<(), String> {
    let Some(o) = options()? else { return Ok(()) };
    let asr_path = o.model.join("model.tzf");
    let vad_path = o.model.join("silero_vad.onnx");
    for path in [&asr_path, &vad_path] {
        let md = std::fs::metadata(path).map_err(|_| "model file missing: install the local model first")?;
        if !md.is_file() || md.len() > 128 * 1024 * 1024 {
            return Err("model files must be regular files under 128 MiB each".into());
        }
    }
    eprintln!("Loading speech model.");
    let mut models = tinyasr::Models::load_file(&asr_path, &vad_path).map_err(str::to_owned)?;
    models.set_threads(std::thread::available_parallelism().map_or(1, |n| n.get()).min(4));
    let transcript = if let Some(path) = &o.audio {
        recognize_file(&models, &o.language, &decode_file(path)?)?
    } else {
        recognize_mic(&models, &vad_path, &o.language, o.seconds)?
    };
    println!("{transcript}");
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("vena-asr: {e}");
        std::process::exit(2);
    }
}
