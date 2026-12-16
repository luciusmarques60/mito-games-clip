"""Embedded yt-dlp adapter. No external processes, cookies or DRM bypass."""
from pathlib import Path
from urllib.parse import urlsplit


def options(url, directory, audio, height, callback):
    parsed = urlsplit(url)
    if parsed.scheme not in ("http", "https") or not parsed.hostname or parsed.username or parsed.password:
        raise ValueError("URL HTTP/HTTPS inválida")
    if height not in (0, 1080, 720, 480, 360):
        raise ValueError("Resolução inválida")
    # One downloadable stream; no merge or ffmpeg conversion on Android.
    if audio:
        selector = 'bestaudio[ext=m4a]/bestaudio[ext=mp3]/bestaudio[ext=webm]/bestaudio'
    else:
        limit = f'[height<={height}]' if height else ''
        selector = f'best[ext=mp4]{limit}/best{limit}'
    def hook(event):
        if callback.cancelled():
            raise RuntimeError("Download cancelado")
        total = event.get('total_bytes') or event.get('total_bytes_estimate') or 0
        fraction = min(1., max(0., event.get('downloaded_bytes', 0) / total)) if total else 0.
        callback.progress(float(fraction), str(event.get('status', 'downloading')))
    return dict(format=selector, noplaylist=True, ignoreconfig=True, quiet=True,
                no_warnings=False, outtmpl=str(Path(directory) / '%(title).100B [%(id)s].%(ext)s'),
                restrictfilenames=True, windowsfilenames=True, socket_timeout=20,
                retries=2, fragment_retries=2, concurrent_fragment_downloads=1,
                hls_prefer_native=True, progress_hooks=[hook], allow_unplayable_formats=False,
                postprocessors=[], fixup='never', nooverwrites=True)


def download(url, directory, audio, height, callback):
    import yt_dlp
    opts = options(url, directory, audio, height, callback)
    with yt_dlp.YoutubeDL(opts) as ydl:
        info = ydl.extract_info(url, download=True)
        if not info or info.get('_type') in ('playlist', 'multi_video'):
            raise RuntimeError('A fonte não forneceu uma mídia individual')
        path = Path(ydl.prepare_filename(info))
        if not path.is_file():
            raise RuntimeError('Arquivo final não encontrado')
        return str(path.resolve())
