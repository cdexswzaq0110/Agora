"""Speech to text for one audio file, on this computer (faster-whisper).

    python -I transcribe.py <audio> <out.txt>

Run by 稍後看 for videos without subtitles. Uses a model that is already downloaded and never
fetches one: the largest is 3 GB, which is the user's decision. Prints "<language> <model> <device>".
"""
import sys

from faster_whisper import WhisperModel

MODELS = ("large-v3-turbo", "large-v3", "medium", "small", "base")


def attempts():
    """GPU first, then CPU; a GPU that only fails once it starts working also ends up on the CPU."""
    for device, compute in (("cuda", "float16"), ("cpu", "int8")):
        for name in MODELS:
            yield name, device, compute


def main():
    audio, out = sys.argv[1], sys.argv[2]
    errors = []
    for name, device, compute in attempts():
        try:
            model = WhisperModel(name, device=device, compute_type=compute, local_files_only=True)
            segments, info = model.transcribe(audio, vad_filter=True, condition_on_previous_text=False)
            text = "\n".join(s.text.strip() for s in segments)
        except Exception as e:
            errors.append(f"{name}/{device}: {type(e).__name__}: {str(e)[:160]}")
            continue
        with open(out, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print(info.language, name, device)
        return
    sys.exit("NO_MODEL " + " | ".join(errors))


main()
