//! Cutting a stretch out of an audio file for a clip (SPEC.md §5), by
//! copying whole frames. Nothing is decoded or encoded again, so the clip
//! sounds exactly as the episode did. MP3 only; other formats give `None`
//! and the clip goes on playing from the episode.

/// One MP3 frame's header, read.
struct Frame {
    length: usize,
    seconds: f64,
}

fn frame(bytes: &[u8]) -> Option<Frame> {
    let [b0, b1, b2, ..] = *bytes else { return None };
    if b0 != 0xff || b1 & 0xe0 != 0xe0 {
        return None;
    }
    let version = (b1 >> 3) & 3; // 3: MPEG 1, 2: MPEG 2, 0: MPEG 2.5
    let layer = (b1 >> 1) & 3; // 1: layer III
    let rate = ((b2 >> 2) & 3) as usize;
    let bits = (b2 >> 4) as usize;
    if version == 1 || layer != 1 || rate == 3 || bits == 0 || bits == 15 {
        return None;
    }
    let one = version == 3;
    let kilobits = if one {
        [0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320][bits]
    } else {
        [0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160][bits]
    };
    let hertz = [44100, 48000, 32000][rate] / if one { 1 } else if version == 2 { 2 } else { 4 };
    let samples = if one { 1152 } else { 576 };
    let padding = ((b2 >> 1) & 1) as usize;
    let length = samples / 8 * kilobits * 1000 / hertz + padding;
    (length > 4).then_some(Frame { length, seconds: samples as f64 / hertz as f64 })
}

/// Where the audio starts: past any ID3 tag, at the first frame that is
/// followed by another, so that a stray pair of bytes is not mistaken.
fn first_frame(bytes: &[u8]) -> Option<usize> {
    let mut at = 0;
    if bytes.len() > 10 && &bytes[..3] == b"ID3" {
        let size = bytes[6..10].iter().fold(0usize, |n, b| (n << 7) | (*b & 0x7f) as usize);
        at = 10 + size + if bytes[5] & 0x10 != 0 { 10 } else { 0 };
    }
    while at + 4 <= bytes.len() {
        if let Some(f) = frame(&bytes[at..]) {
            let next = at + f.length;
            if next + 4 > bytes.len() || frame(&bytes[next..]).is_some() {
                return Some(at);
            }
        }
        at += 1;
    }
    None
}

/// The frames of an MP3 file that fall between two times, in seconds, as
/// a file of their own. `None` if this is not MP3 or nothing falls there.
pub fn mp3(bytes: &[u8], from: f64, to: f64) -> Option<Vec<u8>> {
    let mut at = first_frame(bytes)?;
    let mut time = 0.0;
    let mut out = Vec::new();
    let mut first = true;
    while at + 4 <= bytes.len() {
        let Some(f) = frame(&bytes[at..]) else {
            // Something between frames (a tag, padding): step over it.
            at += 1;
            continue;
        };
        let end = (at + f.length).min(bytes.len());
        // The first frame is often not sound but a note of the file's
        // length, which would be wrong for the clip.
        let index = first && bytes[at..end.min(at + 48)].windows(4).any(|w| w == b"Xing" || w == b"Info");
        first = false;
        if !index {
            if time >= to {
                break;
            }
            if time + f.seconds > from {
                out.extend_from_slice(&bytes[at..end]);
            }
            time += f.seconds;
        }
        at = end;
    }
    (!out.is_empty()).then_some(out)
}
