#!/usr/bin/env python3
"""Rewrite @@HOMEBREW_PREFIX@@ placeholders in Mach-O load commands to a real
prefix — pure-python equivalent of brew's bottle-pour relocation step.

scripts/fetch_homebrew_bottles.py downloads relocatable Homebrew bottles whose
LC_LOAD_DYLIB / LC_ID_DYLIB / LC_RPATH strings contain the literal placeholder
@@HOMEBREW_PREFIX@@. install_name_tool could rewrite them on macOS, but a
byte-level rewrite is simpler and testable anywhere: the placeholder is LONGER
than any real prefix we use, and the name string is the last field of its load
command, so we can shrink it in place and null-pad — cmdsize and all offsets
stay valid.

Usage:
    sudo python3 scripts/relocate_homebrew_prefix.py /usr/local
"""

import os
import struct
import sys

PLACEHOLDER = b"@@HOMEBREW_PREFIX@@"
LC_REQ_DYLD = 0x80000000
DYLIB_CMDS = {0xC, 0xD, 0x18, 0x1F, 0x21, 0x23, 0x24, 0x26, 0x27, 0x29, 0x2A, 0x2B, 0x2C, 0x2D, 0x2E, 0x2F, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3A, 0x3B, 0x3C, 0x3D, 0x3E, 0x3F, 0x40}
LC_RPATH = 0x8000001C


def slices(data):
    """Yield (offset, is64) for each Mach-O slice in a (possibly fat) file."""
    if len(data) < 8:
        return
    magic = struct.unpack_from("<I", data, 0)[0]
    if magic in (0xFEEDFACE, 0xFEEDFACF):
        yield 0, magic == 0xFEEDFACF
        return
    if magic in (0xCAFEBABE, 0xCAFEBABF):  # fat, big-endian header
        fat64 = magic == 0xCAFEBABF
        nfat = struct.unpack_from(">I", data, 4)[0]
        for i in range(nfat):
            base = 8 + i * (32 if fat64 else 20)
            offset = struct.unpack_from(">Q" if fat64 else ">I", data, base + 8)[0]
            m = struct.unpack_from("<I", data, offset)[0]
            if m in (0xFEEDFACE, 0xFEEDFACF):
                yield offset, m == 0xFEEDFACF


def relocate_file(path, prefix_bytes):
    with open(path, "rb") as fh:
        data = bytearray(fh.read())
    changed = 0
    for base, is64 in slices(bytes(data)):
        ncmds = struct.unpack_from("<I", data, base + 16)[0]
        off = base + (32 if is64 else 28)
        for _ in range(ncmds):
            if off + 8 > len(data):
                break
            cmd, cmdsize = struct.unpack_from("<II", data, off)
            if cmdsize < 8 or off + cmdsize > len(data):
                break
            if cmd in DYLIB_CMDS or cmd == LC_RPATH:
                name_off = struct.unpack_from("<I", data, off + 8)[0]
                if 0 < name_off < cmdsize:
                    str_start = off + name_off
                    str_end = data.index(b"\0", str_start) if b"\0" in data[str_start:off + cmdsize] else off + cmdsize
                    s = bytes(data[str_start:str_end])
                    if PLACEHOLDER in s:
                        new = s.replace(PLACEHOLDER, prefix_bytes)
                        if len(new) >= len(s):
                            raise SystemExit(f"{path}: prefix too long for in-place rewrite")
                        data[str_start:str_start + len(new)] = new
                        data[str_start + len(new):str_end + 1] = b"\0" * (str_end + 1 - str_start - len(new))
                        changed += 1
            off += cmdsize
    if changed:
        os.chmod(path, 0o644)  # brew kegs are read-only
        with open(path, "wb") as fh:
            fh.write(data)
    return changed


def scan_file(path):
    """Count load-command strings still containing the placeholder."""
    with open(path, "rb") as fh:
        data = fh.read()
    n = 0
    for base, is64 in slices(data):
        ncmds = struct.unpack_from("<I", data, base + 16)[0]
        off = base + (32 if is64 else 28)
        for _ in range(ncmds):
            if off + 8 > len(data):
                break
            cmd, cmdsize = struct.unpack_from("<II", data, off)
            if cmdsize < 8 or off + cmdsize > len(data):
                break
            if cmd in DYLIB_CMDS or cmd == LC_RPATH:
                name_off = struct.unpack_from("<I", data, off + 8)[0]
                if 0 < name_off < cmdsize:
                    str_start = off + name_off
                    str_end = data.index(b"\0", str_start) if b"\0" in data[str_start:off + cmdsize] else off + cmdsize
                    if PLACEHOLDER in data[str_start:str_end]:
                        n += 1
            off += cmdsize
    return n


def main():
    prefix = sys.argv[1].rstrip("/")
    cellar = os.path.join(prefix, "Cellar")
    if not os.path.isdir(cellar):
        raise SystemExit(f"{cellar} not found — run fetch_homebrew_bottles.py first")
    prefix_bytes = prefix.encode()
    total = 0
    for root, _dirs, files in os.walk(cellar):
        for name in files:
            # every file — relocate_file() no-ops on non-Mach-O (archives, scripts);
            # kegs also contain dangling absolute symlinks (e.g. into /etc) — skip those
            try:
                total += relocate_file(os.path.join(root, name), prefix_bytes)
            except OSError:
                continue
    print(f"relocated {total} load-command strings under {prefix}")
    leftover = 0
    for root, _dirs, files in os.walk(cellar):
        for name in files:
            try:
                leftover += scan_file(os.path.join(root, name))
            except OSError:
                continue
    if leftover:
        raise SystemExit(f"error: {leftover} load-command strings still contain the placeholder")
    print("verified: no @@HOMEBREW_PREFIX@@ left in any load command")


if __name__ == "__main__":
    main()
