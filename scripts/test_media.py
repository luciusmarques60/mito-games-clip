"""Smoke test of the exact FFmpeg/FFplay argument sets used by media.rs.
Requires Python 3 and FFmpeg (including FFplay). No network or copyrighted media.
"""
import os
import subprocess as sp
import tempfile
from pathlib import Path


def run(args, **kw):
    return sp.run(args, check=True, capture_output=True, timeout=30, **kw)


def main():
    with tempfile.TemporaryDirectory(prefix="clipforge-") as tmp:
        root = Path(tmp)
        video = root / "video vertical.mp4"
        audio = root / "audio.wav"
        run(["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-f", "lavfi", "-i", "testsrc=size=180x320:rate=10", "-t", "2", "-c:v", "mpeg4", str(video)])
        run(["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-f", "lavfi", "-i", "sine=frequency=440:duration=2", str(audio)])
        base = ["ffmpeg", "-hide_banner", "-loglevel", "error", "-nostdin", "-threads", "1", "-filter_threads", "1", "-protocol_whitelist", "file,pipe"]
        end = ["-frames:v", "1", "-an", "-sn", "-threads", "1", "-c:v", "rawvideo", "-pix_fmt", "rgba", "-f", "rawvideo", "pipe:1"]
        for path, pre, filters in [
            (video, [], ["-map", "0:v:0", "-vf", "scale=288:162:force_original_aspect_ratio=decrease,pad=288:162:(ow-iw)/2:(oh-ih)/2:color=0x141414,setsar=1"]),
            (audio, ["-t", "30"], ["-filter_complex_threads", "1", "-filter_complex", "[0:a:0]aformat=channel_layouts=mono,showwavespic=s=288x162:colors=0xff8c25,format=rgba[out]", "-map", "[out]"]),
        ]:
            out = run(base + pre + ["-i", str(path)] + filters + end).stdout
            assert len(out) == 288 * 162 * 4 and len(set(out)) > 1
            print(f"OK {path.name}: {len(out)} bytes RGBA")
        result = run(["ffplay", "-hide_banner", "-loglevel", "error", "-nodisp", "-autoexit", "-vn", "-protocol_whitelist", "file,pipe", "-t", "30", "-volume", "80", "-i", str(audio)], env={**os.environ, "SDL_AUDIODRIVER": "dummy"})
        assert not result.stderr, result.stderr
        print("OK FFplay (simulated audio device)")


if __name__ == "__main__":
    main()
