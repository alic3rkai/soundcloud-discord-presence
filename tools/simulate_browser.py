"""Talks to the installed helper the way the browser extension does, to test it
without a browser. Shows a track on Discord for ~3 s, then pauses.

Run after installing (double-click the exe once):  python tools/simulate_browser.py
"""
import json
import os
import struct
import subprocess
import time

EXE = os.path.expandvars(r"%LOCALAPPDATA%\SoundCloudRPC\SoundCloudRPC.exe")
ORIGIN = "chrome-extension://jiedhbajhfcpfdmimbhibecchmnfbkif/"
TRACK = {
    "title": "Keiner so wie du",
    "artist": "molly, alone, EXODIA",
    "url": "https://soundcloud.com/molly_flac/keiner-so-wie-du",
    "artwork": "https://i1.sndcdn.com/artworks-TldDE3i9O99D0owk-3soaNQ-t500x500.jpg",
    "pos": 20,
    "dur": 137,
    "playing": True,
}

p = subprocess.Popen([EXE, ORIGIN], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)


def send(**changes):
    body = json.dumps({**TRACK, **changes}).encode()
    p.stdin.write(struct.pack("<I", len(body)) + body)
    p.stdin.flush()


send()
time.sleep(3)
send(playing=False)
time.sleep(1)
p.stdin.close()  # like closing the browser
p.wait(timeout=5)

out, replies = p.stdout.read(), []
while out:
    n = struct.unpack("<I", out[:4])[0]
    replies.append(json.loads(out[4 : 4 + n]))
    out = out[4 + n :]
print("exit code:", p.returncode)
print("replies to extension:", replies)
print("helper log:\n" + p.stderr.read().decode())
