#![doc = include_str!("../README.md")]
//! Video PDQ fingerprints for decoded RGB frames.
#![forbid(unsafe_code)]

pub use perceptual_core::Rgb;

mod algorithm;

/// Hash one RGB8 frame per second, with each side between 1 and 512 pixels.
/// Each entry holds the original second as a string and the eight PDQ variants.
/// Low-quality frames leave gaps in the sequence. Pass an empty `thumbnails` slice.
///
/// Supply 1 to 16,384 frames. Invalid frame data or thumbnails return an error.
pub fn hash(
    frames: &[Rgb<'_>],
    thumbnails: &[u8],
) -> Result<Vec<(String, Vec<String>)>, &'static str> {
    if frames.is_empty() {
        return Err("expected at least one video frame");
    }
    if frames.len() > 16384 {
        return Err("too many video frames");
    }
    if !thumbnails.is_empty() {
        return Err("invalid keyframe thumbnails");
    }
    for frame in frames {
        if !(1..=512).contains(&frame.width)
            || !(1..=512).contains(&frame.height)
            || frame.pixels.len() != frame.width * frame.height * 3
        {
            return Err("invalid video frame");
        }
    }
    algorithm::hash(frames)
}

#[test]
fn rejects_empty_and_malformed_frames() {
    assert_eq!(hash(&[], &[]), Err("expected at least one video frame"));
    let bad = Rgb {
        width: usize::MAX,
        height: 1,
        pixels: &[],
    };
    assert_eq!(hash(&[bad], &[]), Err("invalid video frame"));
}

#[test]
fn low_quality_frames_are_valid() {
    let frame = Rgb {
        width: 1,
        height: 1,
        pixels: &[0; 3],
    };
    assert!(hash(&[frame], &[]).unwrap().is_empty());
    assert_eq!(
        hash(&[frame], &[0; 1024]),
        Err("invalid keyframe thumbnails")
    );
}
