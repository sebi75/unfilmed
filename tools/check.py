#!/usr/bin/env python3
# /// script
# requires-python = ">=3.10"
# dependencies = ["numpy>=1.26"]
# ///
"""Look for faults in a finished film: check.py MOVIE [--frames N]

Reads the encoded file and lists sudden jumps, frozen frames, long black, flashing and loudness.
A jump can be a cut and a freeze can be a pause. This tells you where to look, not whether it is good.
Exits 1 if the file is broken, has the wrong length, or flashes too much.
"""
import argparse, json, re, subprocess, sys
import numpy as np

W, H = 64, 36


def ff(*args):
    return subprocess.run(args, capture_output=True, check=True)


def spans(mask, fps, least):
    """Runs of True lasting at least `least` seconds, as (start, end) seconds."""
    edges = np.flatnonzero(np.diff(np.r_[0, mask.astype(int), 0]))
    return [(a / fps, b / fps) for a, b in zip(edges[::2], edges[1::2]) if (b - a) / fps >= least]


def jumps(f):
    """Frames that change far more than their neighbours do."""
    d = np.abs(np.diff(f.astype(float), axis=0)).mean(axis=(1, 2))
    usual = np.array([np.median(d[max(0, i - 6):i + 7]) for i in range(len(d))])
    return [int(i) + 1 for i in np.flatnonzero(d > usual * 2.6 + 1.2)], d


def flashing(f, fps):
    """Largest share of the picture that flashes more than three times within one second.

    After ITU-R BT.1702: a flash is a pair of opposing changes of 20 cd/m2 or more, on a 200 cd/m2
    display, with the darker side below 160. Not a certified photosensitivity test.
    """
    light = (f.reshape(len(f), -1) / 255.0) ** 2.2 * 200
    hits = np.zeros(light.shape, bool)
    ref, way = light[0].copy(), np.zeros(light.shape[1], int)
    for i, v in enumerate(light[1:], 1):
        down = (way >= 0) & (v <= ref - 20) & (v < 160)
        up = (way <= 0) & (v >= ref + 20) & (ref < 160)
        hits[i] = down | up
        follow = np.where(way > 0, np.maximum(ref, v), np.where(way < 0, np.minimum(ref, v), ref))
        ref = np.where(down | up, v, follow)
        way = np.where(down, -1, np.where(up, 1, way))
    total = np.vstack([np.zeros(light.shape[1], int), np.cumsum(hits, axis=0)])
    n = min(round(fps), len(f))
    share = ((total[n:] - total[:-n]) > 6).mean(axis=1)
    return float(share.max()), int(share.argmax()) / fps


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("movie")
    p.add_argument("--frames", type=int, help="fail unless the film has exactly this many")
    a = p.parse_args()
    streams = json.loads(ff("ffprobe", "-v", "error", "-show_streams", "-of", "json", a.movie).stdout)["streams"]
    video = next(s for s in streams if s["codec_type"] == "video")
    top, bottom = map(int, video["avg_frame_rate"].split("/"))
    fps = top / bottom
    raw = ff("ffmpeg", "-v", "error", "-xerror", "-i", a.movie, "-an", "-vf", f"scale={W}:{H}:flags=area,format=gray",
             "-f", "rawvideo", "-").stdout
    f = np.frombuffer(raw, np.uint8).reshape(-1, H, W)
    print(f"{video['width']}x{video['height']}, {len(f)} frames, {len(f) / fps:.2f} s at {fps:g} fps")
    bad = []
    if a.frames and a.frames != len(f):
        bad.append(f"expected {a.frames} frames")
    if len(f) > 1:
        cuts, d = jumps(f)
        print("jumps into frame:", " ".join(f"{i} ({i / fps:.2f}s)" for i in cuts) or "none")
        for name, mask in (("frozen", d < 0.02), ("near black", f.reshape(len(f), -1).max(axis=1) < 24)):
            print(f"{name}:", " ".join(f"{s:.2f}-{e:.2f}s" for s, e in spans(mask, fps, 0.5)) or "none")
        share, when = flashing(f, fps)
        print(f"flashing: at most {share:.0%} of the picture, near {when:.1f}s (limit 25%)")
        if share > 0.25:
            bad.append("too much flashing")
    if any(s["codec_type"] == "audio" for s in streams):
        log = ff("ffmpeg", "-hide_banner", "-nostats", "-i", a.movie, "-vn", "-af", "ebur128=peak=true", "-f", "null", "-").stderr.decode()
        tail = log[log.rindex("Summary"):]
        loud, peak = (re.search(k + r":\s+(-?[\d.]+|-inf)", tail) for k in ("I", "Peak"))
        print(f"sound: {loud[1]} LUFS, true peak {peak[1]} dBTP (aim near -14 to -16, peak below -1)")
    else:
        print("sound: none")
    print("FAIL: " + ", ".join(bad) if bad else "OK. Now watch it.")
    return bool(bad)


def self_test():
    still = np.full((48, H, W), 90, np.uint8)
    cut = still.copy(); cut[24:] = 200
    assert jumps(cut)[0] == [24] and jumps(still)[0] == []
    strobe = still.copy(); strobe[::4] = 0; strobe[1::4] = 0
    assert flashing(strobe, 24)[0] == 1 and flashing(cut, 24)[0] == 0
    assert spans(np.array([0, 1, 1, 1, 0], bool), 2, 1) == [(0.5, 2.0)]
    print("self-test ok")


if __name__ == "__main__":
    sys.exit(self_test() if sys.argv[1:] == ["--self-test"] else main())
