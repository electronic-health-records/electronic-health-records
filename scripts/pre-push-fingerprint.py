#!/usr/bin/env python3
"""Print the pre-push cache key from the repository root, or fail without a key."""

import hashlib
import os
import stat
import sys


def file_digest(path):
    """Hash regular files in chunks and symlinks by their Git content."""
    mode = os.lstat(path).st_mode
    if stat.S_ISLNK(mode):
        return hashlib.sha256(b"link\0" + os.readlink(path)).digest()
    if not stat.S_ISREG(mode):
        raise OSError("unsupported untracked file type")
    digest = hashlib.sha256(b"executable\0" if mode & stat.S_IXUSR else b"file\0")
    with open(path, "rb") as source:
        for chunk in iter(lambda: source.read(128 * 1024), b""):
            digest.update(chunk)
    return digest.digest()


def git_inputs(source):
    """Stream the HEAD and patch from fingerprint_inputs, keeping only status in memory."""
    tracked = hashlib.sha256()
    for chunk in iter(lambda: source.read(128 * 1024), b""):
        patch, separator, remainder = chunk.partition(b"\0")
        tracked.update(patch)
        if separator:
            status = remainder + source.read()
            # Git terminates each record. The hook appends one extra NUL on success.
            if status == b"\0" or status.endswith(b"\0\0"):
                return tracked.digest(), status
            break
    raise OSError("incomplete Git output")


def fingerprint(mode, script_tests):
    # NUL separates settings. Each subsequent digest has a fixed width.
    key = hashlib.sha256()
    for value in (mode, script_tests, os.getenv("EHR_CI_ALLOW_SKIP", ""), os.getenv("EHR_CI_KEEP_CACHE", "")):
        key.update(os.fsencode(value) + b"\0")

    tracked, status = git_inputs(sys.stdin.buffer)
    key.update(tracked)
    key.update(hashlib.sha256(status).digest())

    # With rename detection off each record has exactly one path, even for names
    # containing newlines. Status includes untracked names but omits their bytes.
    for entry in status.split(b"\0"):
        if entry.startswith(b"?? "):
            key.update(file_digest(entry[3:]))

    # The identifier scanner also reads this ignored file, following any symlink.
    local = b".private-identifiers.local"
    if os.path.lexists(local):
        key.update(file_digest(os.path.realpath(local)))
    return key.hexdigest()


if __name__ == "__main__":
    try:
        print(fingerprint(*sys.argv[1:]))
    except OSError as error:
        sys.exit(f"pre-push: cannot fingerprint working tree: {error}")
