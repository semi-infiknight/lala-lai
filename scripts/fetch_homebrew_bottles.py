#!/usr/bin/env python3
"""Fetch Homebrew bottles (a formula plus its runtime-dependency closure) for
x86_64 macOS into /usr/local — WITHOUT the Homebrew CLI or Rosetta.

Why: release.yml needs the x86_64 half of a universal libmpv. Current Homebrew
ships no x86_64 macOS bottles at all (Intel dropped), the deprecated
macos-15-intel runner hangs, and x86_64 brew under Rosetta would build from
source for hours. Instead we pin a homebrew-core commit from when x86_64
bottles still existed, read each formula's `bottle do ... end` block at that
commit for the x86_64 blob sha256, and download the blobs straight from
ghcr.io (anonymous pull token). Blobs are retained, so the pin is stable.
The tree is laid out exactly like `brew install` (Cellar/<name>/<version> +
prefix symlinks), which is what scripts/bundle_macos_libs.sh then walks with
otool.

Usage (on an arm64 macOS runner; the layout must go to /usr/local because
Mach-O install names are baked in as /usr/local/... absolute paths):

    sudo python3 scripts/fetch_homebrew_bottles.py --prefix /usr/local --formula mpv

Options: --core-sha pins the homebrew-core commit (default below),
--cellar picks the x86_64 bottle (default: lowest macOS available).
"""

import argparse
import hashlib
import json
import os
import re
import sys
import tarfile
import urllib.request

# homebrew-core commit from 2025-05-22: last era with x86_64 macOS bottles
# (mpv 0.40.x, x86_64 ventura+sonoma bottles confirmed present in ghcr.io).
DEFAULT_CORE_SHA = "8d3857b6e64d493a42b98a7de5035b4ad1146cac"
GHCR_TOKEN = "https://ghcr.io/token?scope=repository:{}:pull"

# Lower macOS = wider support. Bare names in the bottle block are x86_64.
MACOS_ORDER = ["monterey", "ventura", "sonoma", "sequoia", "tahoe", "golden_gate"]


def http_get(url, token=None, accept=None, method="GET", timeout=120):
    req = urllib.request.Request(url, method=method)
    if token:
        req.add_header("Authorization", "Bearer " + token)
    if accept:
        req.add_header("Accept", accept)
    with urllib.request.urlopen(req, timeout=timeout) as r:
        return r.read()


def macos_rank(name):
    name = name.replace("x86_64_", "").replace("arm64_", "")
    return MACOS_ORDER.index(name) if name in MACOS_ORDER else 99


def pick_x86_64_bottle(bottle_block):
    """From a `bottle do ... end` block, return the sha256 of the lowest
    x86_64 macOS bottle. Entries look like:
        sha256 ventura: "<hex>"            (bare name = x86_64)
        sha256 x86_64_sonoma: "<hex>"      (older format)
        sha256 cellar: :sonoma, arm64: ... (mixed; we only want the bare/x86_64 one)
    """
    # Each `sha256 ...` line may carry several key: "hex" pairs, e.g.
    #   sha256 cellar: :any, sonoma: "<hex>", arm64_sonoma: "<hex>"
    # A bare macOS name (sonoma) means x86_64; arm64_* / *_linux / any / cellar
    # are not x86_64 macOS bottles.
    best = None
    fallback = None  # `all:` noarch bottle works for x86_64 macOS too
    for key, digest in re.findall(r'([A-Za-z0-9_]+)\s*:\s*"([0-9a-f]{64})"', bottle_block):
        if key == "all":
            fallback = digest
            continue
        if key.startswith("arm64") or key.endswith("_linux") or key in ("any", "cellar", "any_skip_relocation"):
            continue
        name = key.removeprefix("x86_64_")
        if name not in MACOS_ORDER:
            continue
        rank = macos_rank(name)
        if best is None or rank < best[0]:
            best = (rank, name, digest)
    if best is None:
        if fallback:
            return "all", fallback
        raise SystemExit(f"no x86_64 macOS bottle in block:\n{bottle_block}")
    return best[1], best[2]


_rb_cache = {}
RAW = "https://raw.githubusercontent.com/Homebrew/homebrew-core/{sha}/{path}"


def formula_rb(core_sha, name):
    """Fetch a formula's .rb at the pinned commit. homebrew-core shards by the
    first letter (Formula/m/mpv.rb) but some groups sit deeper (libpng lives
    at Formula/lib/libpng.rb), so try progressively longer shards."""
    if name not in _rb_cache:
        shards = []
        for n in (1, 2, 3):
            shard = name[:n].lower()
            if shard not in shards:
                shards.append(shard)
        last_err = None
        for shard in shards:
            url = RAW.format(sha=core_sha, path=f"Formula/{shard}/{name}.rb")
            try:
                _rb_cache[name] = http_get(url).decode()
                return _rb_cache[name]
            except urllib.error.HTTPError as e:
                last_err = e
        raise SystemExit(f"cannot fetch formula {name!r} @ {core_sha[:8]}: HTTP {last_err.code}")
    return _rb_cache[name]


def runtime_deps(core_sha, formula):
    """Runtime dependency names from the formula's `depends_on` lines at the
    pinned commit. Skips :build/:test/:linux-only deps (the bottles we fetch
    are macOS, so OS.linux deps never apply)."""
    rb = formula_rb(core_sha, formula)
    deps = []
    linux_depth = 0  # inside an `on_linux do ... end` block: skip everything
    for raw_line in rb.splitlines():
        line = raw_line.strip()
        if re.search(r"\bon_linux\s+do\b", line):
            linux_depth += 1
            continue
        if linux_depth and line == "end":
            linux_depth -= 1
            continue
        if linux_depth or not line.startswith("depends_on"):
            continue
        if "OS.linux" in line or ":linux" in line:
            continue
        m = re.match(r'depends_on\s+"([^"]+)"(?:\s*=>\s*(\[[^\]]*\]|:[a-z_]+))?', line)
        if not m:
            continue
        opts = m.group(2) or ""
        if ":build" in opts or ":test" in opts:
            continue
        deps.append(m.group(1))
    return deps


def bottle_digest(core_sha, formula):
    rb = formula_rb(core_sha, formula)
    m = re.search(r"\n  bottle do(.*?)\n  end", rb, re.S)
    if not m:
        raise SystemExit(f"no bottle block in {formula}.rb @ {core_sha[:8]}")
    return pick_x86_64_bottle(m.group(1))


def download_bottle(formula, digest, tmp_path):
    # ghcr paths turn "openssl@3" into "openssl/3" (@ is not legal in a repo name)
    repo = f"homebrew/core/{formula.replace('@', '/')}"
    token = json.loads(http_get(GHCR_TOKEN.format(repo)))["token"]
    url = f"https://ghcr.io/v2/{repo}/blobs/sha256:{digest}"
    req = urllib.request.Request(
        url,
        headers={
            "Authorization": "Bearer " + token,
            "Accept": "application/vnd.oci.image.layer.v1.tar+gzip",
        },
    )
    h = hashlib.sha256()
    with urllib.request.urlopen(req, timeout=900) as r, open(tmp_path, "wb") as f:
        while True:
            chunk = r.read(1 << 20)
            if not chunk:
                break
            h.update(chunk)
            f.write(chunk)
    if h.hexdigest() != digest:
        raise SystemExit(f"sha256 mismatch for {formula}: got {h.hexdigest()}, want {digest}")


def mirror_keg_into_prefix(keg, prefix):
    """Recreate brew's prefix layout: real directories, file-level symlinks
    into Cellar (absolute targets, so symlinked parents can't break them).
    Directories are never symlinked — os.walk already recurses into them."""
    for root, _dirs, files in os.walk(keg):
        rel = os.path.relpath(root, keg)
        target = prefix if rel == "." else os.path.join(prefix, rel)
        try:
            os.makedirs(target, exist_ok=True)
        except FileExistsError:
            if not os.path.isdir(target):
                continue
        for name in files:
            dst = os.path.join(target, name)
            if os.path.lexists(dst):
                continue
            os.symlink(os.path.join(root, name), dst)


# Toolchains that can appear as untagged `depends_on` in some formulae but are
# never linked into a library's dylib closure (otool in bundle_macos_libs.sh
# only collects what libmpv actually references) — skipping them saves ~2.5 GB
# of pointless bottle downloads.
SKIP_PREFIXES = ("llvm", "gcc", "rust", "cargo", "go", "cmake", "ninja",
                 "meson", "autoconf", "automake", "libtool", "pkg-config", "pkgconf")


def install_formula(formula, core_sha, prefix, seen, depth=0):
    if formula in seen:
        return
    if any(formula == t or formula.startswith(t) for t in SKIP_PREFIXES):
        print(f"{'  ' * depth}~ {formula} (toolchain, skipped)")
        seen.add(formula)
        return
    seen.add(formula)
    cellar_name, digest = bottle_digest(core_sha, formula)
    print(f"{'  ' * depth}+ {formula} (x86_64_{cellar_name}, sha256:{digest[:12]}...)")
    tmp = f"/tmp/{formula}.bottle.tar.gz"
    download_bottle(formula, digest, tmp)

    cellar = os.path.join(prefix, "Cellar")
    os.makedirs(cellar, exist_ok=True)
    with tarfile.open(tmp, "r:gz") as tf:
        try:
            # fully_trusted: homebrew kegs contain absolute symlinks (e.g. into
            # /etc) which the "data" filter would refuse
            tf.extractall(cellar, filter="fully_trusted")
        except TypeError:  # python < 3.12 has no filter=
            tf.extractall(cellar)
    os.unlink(tmp)

    keg_dir = os.path.join(cellar, formula)
    version = sorted(os.listdir(keg_dir))[-1]
    keg = os.path.join(keg_dir, version)

    opt = os.path.join(prefix, "opt", formula)
    os.makedirs(os.path.dirname(opt), exist_ok=True)
    if not os.path.lexists(opt):
        os.symlink(os.path.join("..", "Cellar", formula, version), opt)
    mirror_keg_into_prefix(keg, prefix)

    for dep in runtime_deps(core_sha, formula):
        install_formula(dep, core_sha, prefix, seen, depth + 1)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--prefix", default="/usr/local", help="install prefix (must match the bottles' baked-in prefix: /usr/local for x86_64)")
    ap.add_argument("--formula", default="mpv")
    ap.add_argument("--core-sha", default=DEFAULT_CORE_SHA, help="pinned homebrew-core commit with x86_64 macOS bottles")
    args = ap.parse_args()

    if not os.path.isdir(args.prefix):
        raise SystemExit(f"prefix {args.prefix} does not exist — run with sudo on the runner")
    if os.path.exists(os.path.join(args.prefix, "Cellar", args.formula)):
        print(f"{args.formula} already present under {args.prefix} — nothing to do")
        return
    seen = set()
    install_formula(args.formula, args.core_sha, args.prefix, seen)
    print(f"done: {len(seen)} formulae installed under {args.prefix} (x86_64, core@{args.core_sha[:8]})")


if __name__ == "__main__":
    main()
