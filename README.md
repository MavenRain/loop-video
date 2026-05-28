# loop-video

Loop an MP4 end-to-end N times into a new file, in pure Rust (no ffmpeg).

`loop-video clip.mp4` reads `clip.mp4` and writes `clip.looped.mp4`, a new
file that plays the original twice back-to-back.  Pass `--times N` to repeat
it N times instead.  Concatenation happens at the container level via
[`mp4-merge`], so there is no re-encode:  the output is lossless and the
operation is fast.

## Install

```
cargo install --path .
```

## Usage

```
loop-video <INPUT> [--times N] [--output PATH] [--force]
```

| Argument | Default | Meaning |
| --- | --- | --- |
| `<INPUT>` | (required) | Path to the input `.mp4`. |
| `-t`, `--times N` | `2` | Number of times to play the clip back-to-back. |
| `-o`, `--output PATH` | `<stem>.looped.<ext>` | Where to write the result. |
| `-f`, `--force` | off | Overwrite the output if it already exists. |

### Examples

Play a clip twice (the default):

```
loop-video intro.mp4
# wrote intro.looped.mp4
```

Loop a clip four times into a named file:

```
loop-video loop.mp4 --times 4 --output long.mp4
```

## How it works

Looping a file N times is the same as concatenating the file with itself N
times.  Because every copy shares identical codec parameters, [`mp4-merge`]
merges the sample tables and media data without touching the encoded
frames.  The filesystem work is wrapped in a [`comp-cat-rs`] `Io` effect and
run exactly once, at the program boundary in `main`.

## Limitations

- The input must be an MP4; `mp4-merge` is container-specific.
- An existing output file is not overwritten unless you pass `--force`.

## License

Dual-licensed under either of [MIT](LICENSE-MIT) or
[Apache-2.0](LICENSE-APACHE) at your option.

[`mp4-merge`]: https://crates.io/crates/mp4-merge
[`comp-cat-rs`]: https://crates.io/crates/comp-cat-rs
