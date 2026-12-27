#!/usr/bin/env python3
"""The translation models of Firefox, for ymd-translate. Only needs Python.

  models.py lock              writes models.lock.json: which files, and the SHA-256 of each
  models.py get en-es fr-en   leaves those models in ./models, ready to use
  models.py pack              leaves a package per model in ./dist, and dist/models.json

`lock` is the only one that trusts what it downloads, so its result is reviewed and committed.
The other two refuse any file that isn't the one in models.lock.json.
"""

import concurrent.futures
import gzip
import hashlib
import io
import json
import pathlib
import shutil
import sys
import tarfile
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
LOCK = ROOT / "models.lock.json"
BUCKET = "https://storage.googleapis.com/moz-fx-translations-data--303e-prod-translations-data"
LANGUAGES = (
    "ar bg ca cs da de el es et fi fr he hi hr hu id it ja ko lt lv ms nl no pl pt ro ru sk sl "
    "sv th tr uk vi zh"
).split()
# How Mozilla calls a pair, where it is not as ymd does.
NAMES = {"hr-en": "hbs-en"}
# In order of preference. The one for phones is smaller, and worse.
STATUS = ["Release", "Release Desktop"]
FILES = {
    "model": "model.bin",
    "lexicalShortlist": "words.bin",
    "vocab": "source.spm",
    "srcVocab": "source.spm",
    "trgVocab": "target.spm",
}
NOTICE = """\
{pair}: translation model of Firefox, made by Mozilla.
https://github.com/mozilla/translations

It is under the Mozilla Public License 2.0: https://www.mozilla.org/MPL/2.0/
The files are the ones Mozilla publishes, uncompressed and under other names:

{files}
"""


def fetch(url):
    request = urllib.request.Request(url, headers={"User-Agent": "ymd-translate"})
    with urllib.request.urlopen(request, timeout=120) as answer:
        return answer.read()


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def every(function, items):
    with concurrent.futures.ThreadPoolExecutor(8) as pool:
        return list(pool.map(function, items))


def lock():
    models = json.loads(fetch(f"{BUCKET}/db/models.json"))["models"]

    def one(pair):
        released = [
            model
            for status in STATUS
            for model in models[NAMES.get(pair, pair)]
            if model["releaseStatus"] == status
        ]
        # Of two that are published, the bigger one translates better.
        best = max(released, key=lambda model: model["files"]["model"]["uncompressedSize"])
        files = {}
        for kind, file in sorted(best["files"].items()):
            packed = fetch(f"{BUCKET}/{file['path']}")
            data = gzip.decompress(packed)
            if file.get("uncompressedHash", sha256(data)) != sha256(data):
                sys.exit(f"{pair}: {kind} is not the file Mozilla lists")
            files[FILES[kind]] = {
                "url": f"{BUCKET}/{file['path']}",
                "sha256": sha256(data),
                "size": len(data),
            }
        print(pair, best["architecture"], file=sys.stderr)
        return pair, {"architecture": best["architecture"], "files": files}

    pairs = [pair for code in LANGUAGES for pair in (f"{code}-en", f"en-{code}")]
    LOCK.write_text(json.dumps(dict(sorted(every(one, pairs))), indent=2) + "\n", newline="\n")


def files_of(pair):
    """The files of a model, checked, by name."""
    files = json.loads(LOCK.read_text())[pair]["files"]
    out = {}
    for name, file in files.items():
        data = gzip.decompress(fetch(file["url"]))
        if sha256(data) != file["sha256"]:
            sys.exit(f"{pair}: {name} is not the file in models.lock.json")
        out[name] = data
    lines = "\n".join(f"  {name}  {file['url']}" for name, file in files.items())
    out["README.txt"] = NOTICE.format(pair=pair, files=lines).encode()
    return out


def get(pairs):
    def one(pair):
        folder = ROOT / "models" / pair
        shutil.rmtree(folder, ignore_errors=True)
        folder.mkdir(parents=True)
        for name, data in files_of(pair).items():
            (folder / name).write_bytes(data)

    every(one, pairs)


def pack():
    dist = ROOT / "dist"
    dist.mkdir(exist_ok=True)

    def one(pair):
        files = files_of(pair)
        tar = io.BytesIO()
        with tarfile.open(fileobj=tar, mode="w", format=tarfile.USTAR_FORMAT) as archive:
            for name, data in sorted(files.items()):
                info = tarfile.TarInfo(name)
                info.size = len(data)
                info.mode = 0o644
                archive.addfile(info, io.BytesIO(data))
        # Without a date. Even so, another version of Python can make another package of the same
        # files: the SHA-256 that count are those in the models.json of the release.
        packed = gzip.compress(tar.getvalue(), 9, mtime=0)
        name = f"{pair}.tar.gz"
        (dist / name).write_bytes(packed)
        unpacked = sum(len(data) for data in files.values())
        return pair, {"sha256": sha256(packed), "size": len(packed), "unpacked": unpacked}

    packages = dict(every(one, json.loads(LOCK.read_text())))
    (dist / "models.json").write_text(json.dumps(packages, indent=2) + "\n", newline="\n")


match sys.argv[1:]:
    case ["lock"]:
        lock()
    case ["get", *pairs] if pairs:
        get(pairs)
    case ["pack"]:
        pack()
    case _:
        sys.exit(__doc__)
