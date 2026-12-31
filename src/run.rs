//! The command every film shares: which frames, how large, and where they go.
use crate::{FPS, NOTICES, Result, Scene, lens, mesh::Mesh, render::Renderer};
use std::{future::Future, io::{self, BufWriter, Write}, ops::Range, path::PathBuf, process::{Child, Command, Stdio},
    sync::Arc, task::{Context, Poll, Wake, Waker}, time::Instant};

const HELP: &str = "\
  --out FILE         .mp4 encodes with FFmpeg. .png or .jpg makes a still, or one sheet of all the frames.
                     Without it, raw RGBA8 goes to stdout.
  --width N          default 1280, height follows at 2:1
  --height N         set it for another shape, such as 1080 x 1920
  --samples N        renders averaged into each frame, default 8. 1-4 to look, 16-48 to finish.
  --start F          first frame, default 0
  --frames N         how many, default to the end
  --select 0,48,96   only these frames
  --audio FILE       sound for the whole film. It is trimmed to match --start.
  --licenses         third-party notices
Frames count from the start of the film, at 24 per second.";

pub struct Options { pub width: u32, pub height: u32, pub samples: u32, pub frames: Vec<u32> }

/// Something that can draw frames. [`film`] supplies one for scenes; bring your own to [`run`].
pub trait Draw { fn draw(&mut self, frame: u32, out: &mut dyn Write) -> Result<()>; }

struct Job { options: Options, out: Option<PathBuf>, audio: Option<PathBuf> }

fn parse(name: &str, total: u32, extra: &str, args: impl Iterator<Item = String>) -> Result<Option<Job>> {
    let (mut width, mut height, mut samples, mut start) = (1280u32, None, 8u32, 0u32);
    let (mut count, mut select, mut out, mut audio) = (None, None, None, None);
    let mut args = args;
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--help" | "-h" => { eprintln!("{name}: {total} frames, {:.1} seconds\n{extra}\n{HELP}", total as f32 / FPS as f32); return Ok(None); }
            "--licenses" => { eprintln!("{NOTICES}"); return Ok(None); }
            _ => {}
        }
        let value = args.next().ok_or_else(|| format!("{flag} needs a value; see --help"))?;
        match flag.as_str() {
            "--width" => width = value.parse()?,
            "--height" => height = Some(value.parse()?),
            "--samples" => samples = value.parse()?,
            "--start" => start = value.parse()?,
            "--frames" => count = Some(value.parse::<u32>()?),
            "--select" => select = Some(value.split(',').map(|s| s.trim().parse()).collect::<std::result::Result<Vec<u32>, _>>()?),
            "--out" => out = Some(PathBuf::from(value)),
            "--audio" => audio = Some(PathBuf::from(value)),
            _ => return Err(format!("unknown option {flag}; see --help").into()),
        }
    }
    let height = height.unwrap_or(width / 2);
    if width == 0 || height == 0 || !width.is_multiple_of(2) || !height.is_multiple_of(2) || width.max(height) > 16384 { return Err("width and height must be even, up to 16384".into()); }
    if !(1..=256).contains(&samples) { return Err("--samples must be 1 to 256".into()); }
    if audio.is_some() && select.is_some() { return Err("--audio needs consecutive frames, not --select".into()); }
    let frames: Vec<u32> = select.unwrap_or_else(|| (start..count.map_or(total, |c| start.saturating_add(c)).min(total)).collect());
    if frames.is_empty() || frames.iter().any(|&f| f >= total) { return Err(format!("frames must lie in 0..{total}").into()); }
    Ok(Some(Job { options: Options { width, height, samples, frames }, out, audio }))
}

/// FFmpeg reading our frames on stdin.
fn encoder(job: &Job, path: &PathBuf) -> Result<Child> {
    let o = &job.options;
    if let Some(dir) = path.parent() { std::fs::create_dir_all(dir)?; }
    let mut c = Command::new("ffmpeg");
    c.args(["-v", "error", "-y", "-f", "rawvideo", "-pixel_format", "rgba", "-video_size", &format!("{}x{}", o.width, o.height),
        "-framerate", &FPS.to_string(), "-i", "pipe:0"]);
    match path.extension().and_then(|e| e.to_str()) {
        Some("png" | "jpg") => {
            let n = o.frames.len() as f32;
            let across = n.sqrt().ceil();
            c.args(["-vf", &format!("tile={across}x{}:padding=4", (n / across).ceil()), "-frames:v", "1", "-update", "1", "-q:v", "2"]);
        }
        Some("mp4") => {
            if let Some(audio) = &job.audio {
                c.args(["-ss", &(o.frames[0] as f64 / FPS as f64).to_string()]).arg("-i").arg(audio)
                    .args(["-map", "0:v", "-map", "1:a", "-c:a", "aac", "-b:a", "320k", "-t", &(o.frames.len() as f64 / FPS as f64).to_string()]);
            }
            let color = "colorprim=bt709:transfer=bt709:colormatrix=bt709";
            c.args(["-vf", "scale=in_range=full:out_range=limited:out_color_matrix=bt709,format=yuv420p,setsar=1", "-c:v", "libx264",
                "-crf", "14", "-color_range", "tv", "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709",
                "-x264-params", color, "-movflags", "+faststart"]);
        }
        _ => return Err("--out must end in .mp4, .png or .jpg".into()),
    }
    c.arg(path).stdin(Stdio::piped()).spawn().map_err(|e| format!("could not start ffmpeg ({e}). Install it, or drop --out for raw frames.").into())
}

/// Run a film that draws its own frames. `open` gets the frame that is needed and returns
/// a drawer with the range of frames it covers.
pub fn run(name: &str, total: u32, extra: &str, mut open: impl FnMut(&Options, u32) -> Result<(Range<u32>, Box<dyn Draw>)>) {
    let mut go = || -> Result<()> {
        let Some(job) = parse(name, total, extra, std::env::args().skip(1))? else { return Ok(()) };
        let mut child = job.out.as_ref().map(|path| encoder(&job, path)).transpose()?;
        let sink: Box<dyn Write> = match &mut child {
            Some(c) => Box::new(c.stdin.take().unwrap()),
            None => Box::new(io::stdout().lock()),
        };
        let mut out = BufWriter::with_capacity(1 << 20, sink);
        let mut current: Option<(Range<u32>, Box<dyn Draw>)> = None;
        let (clock, n) = (Instant::now(), job.options.frames.len());
        for (i, &frame) in job.options.frames.iter().enumerate() {
            if !current.as_ref().is_some_and(|c| c.0.contains(&frame)) {
                drop(current.take()); // Free the last scene's memory first.
                current = Some(open(&job.options, frame)?);
            }
            current.as_mut().unwrap().1.draw(frame, &mut out)?;
            if (i + 1).is_multiple_of(24) || i + 1 == n {
                let s = clock.elapsed().as_secs_f64();
                eprintln!("frame {frame} | {}/{n} | {s:.1} s | {:.0} ms each", i + 1, s * 1000. / (i + 1) as f64);
            }
        }
        out.flush()?;
        drop(out);
        if let Some(mut c) = child {
            if !c.wait()?.success() { return Err("ffmpeg failed; its message is above".into()); }
            eprintln!("wrote {}", job.out.unwrap().display());
        }
        Ok(())
    };
    if let Err(error) = go() {
        eprintln!("{name}: {error}");
        std::process::exit(1);
    }
}

struct Reel { scene: &'static dyn Scene, first: u32, renderer: Renderer, jitters: Vec<glam::Vec2>, dynamic: Mesh }
impl Draw for Reel {
    fn draw(&mut self, frame: u32, out: &mut dyn Write) -> Result<()> {
        self.renderer.render(self.scene, frame - self.first, &self.jitters, &mut self.dynamic, out)
    }
}

/// Run a film made of scenes, played in order.
pub fn film(name: &str, scenes: &[(&str, &'static dyn Scene)]) {
    let mut starts = vec![0];
    for (_, s) in scenes { starts.push(starts.last().unwrap() + s.frames()); }
    let list: String = scenes.iter().zip(&starts).map(|((n, s), f)| format!("  {n:12} frames {f}..{}\n", f + s.frames())).collect();
    run(name, *starts.last().unwrap(), &list, |options, frame| {
        let i = starts.partition_point(|&f| f <= frame) - 1;
        let scene = scenes[i].1;
        eprintln!("scene {}", scenes[i].0);
        let renderer = block_on(Renderer::new(scene, options, frame - starts[i]))?;
        Ok((starts[i]..starts[i + 1], Box::new(Reel { scene, first: starts[i], renderer, jitters: lens::jitters(options.samples), dynamic: Mesh::default() })))
    });
}

/// wgpu's native futures need no async runtime.
pub fn block_on<F: Future>(future: F) -> F::Output {
    struct Unpark(std::thread::Thread);
    impl Wake for Unpark { fn wake(self: Arc<Self>) { self.0.unpark(); } }
    let waker = Waker::from(Arc::new(Unpark(std::thread::current())));
    let mut context = Context::from_waker(&waker);
    let mut future = std::pin::pin!(future);
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(value) => return value,
            Poll::Pending => std::thread::park(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn args(s: &str) -> Result<Option<Job>> { parse("t", 100, "", s.split_whitespace().map(String::from)) }

    #[test]
    fn frame_ranges() {
        assert_eq!(args("").unwrap().unwrap().options.frames.len(), 100);
        assert_eq!(args("--start 90").unwrap().unwrap().options.frames, (90..100).collect::<Vec<_>>());
        assert_eq!(args("--start 90 --frames 50").unwrap().unwrap().options.frames.len(), 10);
        assert_eq!(args("--select 5,2").unwrap().unwrap().options.frames, [5, 2]);
        for bad in ["--select 100", "--start 100", "--samples 0", "--width 7", "--nope 1", "--width", "--select 1 --audio a.wav"] {
            assert!(args(bad).is_err(), "{bad}");
        }
    }
}
