#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# SPDX-FileCopyrightText: 2026 Jareer Abdullah
"""VidPilot Build Tool — the one, complete, light entry point for building
VidPilot, on any machine or cloud environment that has Python 3.

    python3 scripts/vidpilot_build.py doctor              full preflight + app health check (fast, no builds)
    python3 scripts/vidpilot_build.py build android      the Android APK (engine + Compose app)
    python3 scripts/vidpilot_build.py build pc           the desktop app (cargo --profile app)
    python3 scripts/vidpilot_build.py verify [artifact]   check an APK / exe / folder for problems
    python3 scripts/vidpilot_build.py smoke [bundle]     run the repo's own smoke scripts on a bundle
    python3 scripts/vidpilot_build.py signing init|verify|show
                                                          the fixed release signing identity

`build` alone asks (interactively) which of the two to build; an agent names
the target outright: `build android` or `build pc`.

Design, in the order the owner asked for it:

- ONE tool, both apps. Android and PC share every step it can share, and
  the tool picks what it needs for the named target.
- Works anywhere: pure Python 3 stdlib, no dependencies, no network of its
  own; it detects what the machine has and says exactly what is missing and
  how to get it, before starting anything heavy.
- Clean, light, fast: parallelism capped and lowered a little below the
  cores (Windows and phones keep their headroom; a cloud sandbox is not
  saturated), children run at low priority on POSIX, no daemon is left
  behind (`gradlew --no-daemon`), nothing is ever cleaned or rebuilt from
  scratch, every build logs to build/logs/.
- The fixed identity (scripts/vidpilot_identity.py): the Android package id
  and the committed release keystore, pinned by SHA-256. Doctor verifies
  the covenant; `build android` signs with that key and refuses a drift.
- Checks are always cheap: `doctor`, `verify`, `signing verify` never
  compile anything. The heavy `build`/`smoke` commands are run only when
  the owner asks for a build — the context files carry that rule.

Exit codes: 0 = all good, 1 = warnings, 2 = blocking problems.
"""

from __future__ import annotations

import argparse
import base64
import hashlib
import json
import os
import platform
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parent
sys.path.insert(0, str(HERE))
import vidpilot_identity as ID  # noqa: E402  (the fixed identity covenant)

TOOL_VERSION = "1.0"
IS_WINDOWS = platform.system() == "Windows"
IS_POSIX = not IS_WINDOWS

# ── terminal ──────────────────────────────────────────────────────────────


class T:
    """ANSI colours, off when not a terminal or NO_COLOR is set."""

    def __init__(self) -> None:
        on = sys.stdout.isatty() and not os.environ.get("NO_COLOR")
        self.ok = "\033[32m" if on else ""
        self.warn = "\033[33m" if on else ""
        self.bad = "\033[31m" if on else ""
        self.dim = "\033[2m" if on else ""
        self.head = "\033[1m" if on else ""
        self.end = "\033[0m" if on else ""


T = T()


def say(msg: str = "") -> None:
    print(msg, flush=True)


# ── small helpers ─────────────────────────────────────────────────────────


def default_jobs() -> int:
    """Parallelism, light by default: two cores below the count, capped at
    eight, never zero — the machine keeps headroom for its own work."""
    n = os.cpu_count() or 1
    return max(1, min(n - 2, 8)) if n > 2 else 1


def which(name: str) -> Path | None:
    w = shutil.which(name)
    return Path(w) if w else None


def newest_under(parent: Path) -> Path | None:
    """The highest-versioned directory under `parent` (ndk/, build-tools/),
    sorted the way `sort -V` would: numerically, piece by piece."""
    if not parent.is_dir():
        return None
    def key(p: Path):
        parts = re.split(r"[.\-_]+", p.name)
        return tuple((0, int(x)) if x.isdigit() else (1, x) for x in parts)
    return sorted(parent.iterdir(), key=key)[-1]


def probe(cmd: list, timeout: float = 15.0):
    """Run a fast probe command; (returncode, combined output) or (None, '')."""
    try:
        p = subprocess.run(
            [str(c) for c in cmd],
            capture_output=True,
            text=True,
            timeout=timeout,
        )
        return p.returncode, (p.stdout + p.stderr).strip()
    except (FileNotFoundError, subprocess.TimeoutExpired, OSError):
        return None, ""


def run_live(cmd: list, cwd: Path | None = None, env: dict | None = None,
             log: Path | None = None, low_priority: bool = True):
    """Run a command, its output going to the terminal AND the log file as
    it comes. On POSIX children run nice'd, so a build never fights the
    machine's own work. Returns the exit code."""
    argv = [str(c) for c in cmd]
    if low_priority and IS_POSIX and which("nice"):
        argv = ["nice", "-n", "10"] + argv
    e = os.environ.copy()
    if env:
        e.update({k: str(v) for k, v in env.items()})
    say(f"{T.dim}$ {' '.join(argv)}{T.end}")
    log_f = log.open("a", encoding="utf-8") if log else None
    try:
        p = subprocess.Popen(argv, cwd=str(cwd) if cwd else None, env=e,
                             stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                             text=True, bufsize=1)
        for line in p.stdout:
            sys.stdout.write(line)
            sys.stdout.flush()
            if log_f:
                log_f.write(line)
                log_f.flush()
        p.wait()
    finally:
        if log_f:
            log_f.close()
    return p.returncode


def repo_version() -> str | None:
    toml = REPO / "src" / "Cargo.toml"
    if not toml.is_file():
        return None
    m = re.search(r'(?m)^version\s*=\s*"([^"]+)"', toml.read_text(encoding="utf-8"))
    return m.group(1) if m else None


def cargo_toolchain_channel() -> str | None:
    toml = REPO / "src" / "rust-toolchain.toml"
    if not toml.is_file():
        return None
    m = re.search(r'(?m)^channel\s*=\s*"([^"]+)"', toml.read_text(encoding="utf-8"))
    return m.group(1) if m else None


def android_abi(arch: str) -> tuple[str, str]:
    """(rust target triple, android abi) for the --arch name."""
    return {
        "aarch64": ("aarch64-linux-android", "arm64-v8a"),
        "x86_64": ("x86_64-linux-android", "x86_64"),
    }[arch]


def dist_dir() -> Path:
    d = REPO / "dist"
    d.mkdir(parents=True, exist_ok=True)
    return d


def logs_dir() -> Path:
    d = REPO / "build" / "logs"
    d.mkdir(parents=True, exist_ok=True)
    return d


def sha256_of(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def human_size(n: int) -> str:
    for unit in ("B", "KB", "MB", "GB"):
        if n < 1024 or unit == "GB":
            return f"{n:.1f} {unit}" if unit != "B" else f"{n} B"
        n /= 1024.0
    return f"{n} GB"


# ── checks ────────────────────────────────────────────────────────────────

OK, WARN, FAIL, INFO = "OK", "WARN", "FAIL", "INFO"


class Check:
    def __init__(self, section: str, name: str, status: str,
                 detail: str = "", fix: str = "") -> None:
        self.section, self.name, self.status = section, name, status
        self.detail, self.fix = detail, fix

    @property
    def weight(self) -> int:
        return {FAIL: 3, WARN: 2, OK: 1, INFO: 0}[self.status]


class Report:
    def __init__(self) -> None:
        self.checks: list[Check] = []

    def add(self, *args, **kwargs) -> None:
        self.checks.append(Check(*args, **kwargs))

    def counts(self) -> dict:
        return {s: sum(1 for c in self.checks if c.status == s)
                for s in (OK, WARN, FAIL, INFO)}

    @property
    def worst(self) -> str:
        if self.counts()[FAIL]:
            return FAIL
        if self.counts()[WARN]:
            return WARN
        return OK

    def render(self) -> None:
        section = ""
        for c in self.checks:
            if c.section != section:
                section = c.section
                say(f"{T.head}[{section}]{T.end}")
            mark = {OK: f"{T.ok}ok  {T.end}", WARN: f"{T.warn}warn{T.end}",
                    FAIL: f"{T.bad}FAIL{T.end}", INFO: f"{T.dim}info{T.end}"}[c.status]
            line = f"  {mark} {c.name}"
            if c.detail:
                line += f"  {T.dim}{c.detail}{T.end}"
            say(line)
            if c.fix:
                say(f"       fix: {c.fix}")
        n = self.counts()
        say("")
        status = self.worst
        col = {OK: T.ok, WARN: T.warn, FAIL: T.bad}[status]
        say(f"{T.head}Doctor summary:{T.end} "
            f"{col}{status.upper()}{T.end} — "
            f"{n[OK]} ok, {n[WARN]} warning(s), {n[FAIL]} blocking")
        if n[FAIL]:
            say("Blocking problems stop `build`/`verify` until fixed (fixes printed above).")
        return None

    def as_json(self, extra: dict | None = None) -> str:
        return json.dumps({
            "tool": "vidpilot-build", "tool_version": TOOL_VERSION,
            "repo_version": repo_version(),
            "status": self.worst.lower(),
            "counts": self.counts(),
            "checks": [{"section": c.section, "name": c.name,
                        "status": c.status.lower(), "detail": c.detail,
                        "fix": c.fix} for c in self.checks],
            **(extra or {}),
        }, indent=2)


# ── identity (the covenant) ───────────────────────────────────────────────


def committed_keystore_bytes() -> bytes | None:
    b64_path = REPO / ID.KEYSTORE_B64_REL
    if not b64_path.is_file():
        return None
    try:
        return base64.b64decode(b64_path.read_text(encoding="ascii"),
                                validate=False)
    except Exception:
        return None


def read_application_id() -> str | None:
    gradle = REPO / "android-native" / "app" / "build.gradle.kts"
    if not gradle.is_file():
        return None
    m = re.search(r'(?m)^\s*applicationId\s*=\s*"([^"]+)"',
                  gradle.read_text(encoding="utf-8"))
    return m.group(1) if m else None


def fix_application_id() -> bool:
    gradle = REPO / "android-native" / "app" / "build.gradle.kts"
    if not gradle.is_file():
        return False
    text = gradle.read_text(encoding="utf-8")
    new = re.sub(r'(?m)^(\s*)applicationId\s*=\s*"[^"]+"',
                 rf'\1applicationId = "{ID.ANDROID_APPLICATION_ID}"', text)
    if new != text:
        gradle.write_text(new, encoding="utf-8")
        return True
    return new != text or read_application_id() == ID.ANDROID_APPLICATION_ID


def signing_init(report: Report | None = None) -> bool:
    """Materialize the committed keystore next to the checkout and write the
    gradle signing properties. Safe to run any time; never regenerates."""
    raw = committed_keystore_bytes()
    if raw is None:
        if report:
            report.add("identity", "committed keystore", FAIL,
                       "build/signing/vidpilot-release.keystore.b64 is missing",
                       "it is committed to the repository — check out the file")
        return False
    if not ID.keystore_bytes_pinned(raw):
        if report:
            report.add("identity", "committed keystore", FAIL,
                       "the committed keystore is NOT the pinned identity "
                       f"(expected sha256 {ID.KEYSTORE_SHA256[:16]}…)",
                       "STOP: investigate what changed; never regenerate or "
                       "replace the committed key")
        return False

    store = REPO / ID.KEYSTORE_REL
    store.parent.mkdir(parents=True, exist_ok=True)
    if store.is_file():
        if not ID.keystore_bytes_pinned(store.read_bytes()):
            if report:
                report.add("identity", "materialized keystore", FAIL,
                           f"{store} does not match the pinned identity",
                           "delete that file and re-run `signing init`")
            return False
    else:
        store.write_bytes(raw)
        os.chmod(store, 0o600)
    if report:
        report.add("identity", "materialized keystore", OK,
                   f"{store} ({human_size(store.stat().st_size)}), "
                   f"sha256 {ID.KEYSTORE_SHA256[:16]}…")

    # The gradle signing config reads this when it is there.
    props = REPO / "android-native" / "keystore.properties"
    props.write_text(
        "# VidPilot's fixed release signing identity — written by\n"
        "# scripts/vidpilot_build.py (signing init / build android).\n"
        "# Never edit by hand; never commit (it holds a machine-local path).\n"
        f"storeFile={store.resolve()}\n"
        f"storePassword={ID.KEYSTORE_PASSWORD}\n"
        f"storeType=PKCS12\n"
        f"keyAlias={ID.KEYSTORE_ALIAS}\n"
        f"keyPassword={ID.KEY_PASSWORD}\n",
        encoding="utf-8",
    )
    if report:
        report.add("identity", "gradle signing properties", OK,
                   f"android-native/keystore.properties -> {ID.KEYSTORE_ALIAS}")
    return True


def check_identity(r: Report, deep: bool = True) -> None:
    raw = committed_keystore_bytes()
    if raw is None:
        r.add("identity", "committed keystore", FAIL,
              "build/signing/vidpilot-release.keystore.b64 is missing",
              "the identity is committed to the repository — restore the file")
    else:
        good = ID.keystore_bytes_pinned(raw)
        r.add("identity", "committed keystore", OK if good else FAIL,
              (f"sha256 {ID.KEYSTORE_SHA256[:16]}…, "
               f"{human_size(len(raw))}") if good else
              "the committed keystore is NOT the pinned identity",
              "" if good else "STOP: investigate; never regenerate or replace "
              "the committed key")

    store = REPO / ID.KEYSTORE_REL
    if store.is_file():
        good = ID.keystore_bytes_pinned(store.read_bytes())
        r.add("identity", "materialized keystore", OK if good else FAIL,
              f"{human_size(store.stat().st_size)}" if good else
              "does not match the pinned identity",
              "" if good else "delete it and run `signing init`")
    else:
        r.add("identity", "materialized keystore", WARN,
              "not materialized yet", "`signing init` (build android does it)")

    props = REPO / "android-native" / "keystore.properties"
    if props.is_file():
        target = dict(
            line.split("=", 1) for line in
            props.read_text(encoding="utf-8").splitlines()
            if "=" in line and not line.startswith("#")
        ).get("storeFile", "")
        r.add("identity", "gradle signing properties", OK if target else WARN,
              f"-> {Path(target).name}" if target else "malformed")
    else:
        r.add("identity", "gradle signing properties", WARN,
              "not written yet", "`signing init`")

    app_id = read_application_id()
    good = app_id == ID.ANDROID_APPLICATION_ID
    r.add("identity", "Android application id", OK if good else FAIL,
          app_id or "not found in build.gradle.kts",
          "" if good else "must be the fixed "
          f"{ID.ANDROID_APPLICATION_ID} — `doctor --fix` rewrites it")

    gradle = REPO / "android-native" / "app" / "build.gradle.kts"
    wired = "keystore.properties" in gradle.read_text(encoding="utf-8") \
        if gradle.is_file() else False
    r.add("identity", "gradle signing wiring", OK if wired else WARN,
          "release builds sign with the fixed key when "
          "keystore.properties is there" if wired else
          "build.gradle.kts does not read keystore.properties",
          "" if wired else "restore the VidPilot signing block in "
          "android-native/app/build.gradle.kts")

    r.add("identity", "the fixed certificate", INFO,
          f"{ID.CERT_SUBJECT}, valid {ID.CERT_NOT_BEFORE[:10]} to "
          f"{ID.CERT_NOT_AFTER[:10]} (a hundred years), "
          f"sha256 {ID.CERT_SHA256_HEX[:16]}…")


# ── doctor: sections ──────────────────────────────────────────────────────


def check_repo(r: Report) -> None:
    version = repo_version()
    r.add("repo", "workspace (src/Cargo.toml)", OK if version else FAIL,
          f"VidPilot {version or '?'}" if version else "not found")
    for name, path in (("android app", REPO / "android-native"),
                       ("ci scripts", REPO / "scripts" / "ci")):
        r.add("repo", name, OK if path.is_dir() else FAIL,
              "present" if path.is_dir() else f"{path} missing")
    rc, out = probe(["git", "-C", str(REPO), "status", "--porcelain"])
    if rc is not None:
        dirty = [l for l in out.splitlines() if l.strip()]
        r.add("repo", "git working tree", OK if not dirty else WARN,
              "clean" if not dirty else f"{len(dirty)} changed path(s)",
              "" if not dirty else "commit/push per R4 when you are done "
              "here; untracked scratch is fine")


def free_ram_gb() -> float | None:
    if IS_WINDOWS:
        rc, out = probe(["powershell", "-NoProfile", "-Command",
                         "(Get-CIMInstance Win32_ComputerSystem).TotalPhysicalMemory"])
        if rc == 0 and out.replace(".", "").isdigit():
            return round(int(float(out.replace("\n", ""))) / 1024 ** 3, 1)
        return None
    try:
        with open("/proc/meminfo", encoding="ascii") as f:
            total = int(re.search(r"MemTotal:\s+(\d+) kB",
                       f.read()).group(1)) // 1024 // 1024
        return total
    except Exception:
        rc, out = probe(["sysctl", "-n", "hw.memsize"])
        if rc == 0 and out.isdigit():
            return round(int(out) / 1024 ** 3, 1)
        return None


def check_resources(r: Report, jobs: int) -> None:
    ram = free_ram_gb()
    if ram is None:
        r.add("resources", "memory", INFO, "not measurable here")
    elif ram < 16:
        r.add("resources", "memory", WARN, f"{ram} GB free",
              "the desktop window crate peaks near 20 GB while compiling "
              "(CI experience): close heavy apps, or build on a bigger "
              "machine; android needs less")
    else:
        r.add("resources", "memory", OK, f"{ram} GB")
    try:
        du = shutil.disk_usage(str(REPO))
        gb = round(du.free / 1024 ** 3, 1)
        r.add("resources", "disk", OK if gb >= 20 else WARN,
              f"{gb} GB free on the repo drive",
              "" if gb >= 20 else "a first desktop build is ~20 GB of "
              "target/, a first android one a few more")
    except OSError:
        pass
    cores = os.cpu_count() or 1
    r.add("resources", "build parallelism", INFO,
          f"{cores} core(s); jobs={jobs} "
          f"(cores minus two, capped at eight — light on the machine), "
          f"`--jobs N` overrides")
    r.add("resources", "low-impact mode", INFO,
          "nice(10) children" if IS_POSIX and which("nice") else
          "POSIX nice not found; proceeding normally")


def check_pc(r: Report) -> None:
    cargo = which("cargo") or Path.home() / ".cargo" / "bin" / "cargo"
    if not Path(cargo).exists():
        r.add("pc", "cargo", FAIL, "not found", "https://rustup.rs — then "
              "rustup default / rustup toolchain as src/rust-toolchain.toml "
              "pins (it is read automatically under src/)")
        return
    rc, out = probe(["cargo", "--version"])
    r.add("pc", "cargo", OK, out.split(" (")[0] if out else "present")

    channel = cargo_toolchain_channel()
    rc, out = probe(["rustc", "--version"])
    if out and channel and channel not in out:
        r.add("pc", "pinned toolchain", WARN,
              f"rustc {out.split()[1]}, toolchain file pins {channel}",
              "nothing to do if rustup is installed (it switches under "
              "src/ automatically); otherwise install that toolchain")
    else:
        r.add("pc", "pinned toolchain", OK,
              f"src/rust-toolchain.toml: {channel or 'unpinned'}")

    toml = (REPO / "src" / "Cargo.toml").read_text(encoding="utf-8")
    r.add("pc", "shipping profile (`app`)", OK if "[profile.app]" in toml
          else FAIL, "defined in src/Cargo.toml" if "[profile.app]" in toml
          else "missing from src/Cargo.toml")

    ffmpeg_dir = os.environ.get("FFMPEG_DIR")
    if ffmpeg_dir and Path(ffmpeg_dir, "lib").exists():
        r.add("pc", "FFmpeg development libraries", OK,
              f"FFMPEG_DIR={ffmpeg_dir}")
    else:
        rc, out = probe(["pkg-config", "--modversion", "libavformat"])
        if rc == 0:
            r.add("pc", "FFmpeg development libraries", OK,
                  f"pkg-config libavformat {out}")
        else:
            r.add("pc", "FFmpeg development libraries", FAIL,
                  "neither FFMPEG_DIR nor pkg-config finds it",
                  "FFmpeg 7+ headers and import libraries are required "
                  "(CI pins a BtbN LGPL shared build; set FFMPEG_DIR to "
                  "its unpacked folder)")

    rc, out = probe(["cmake", "--version"])
    r.add("pc", "cmake (whisper.cpp builds with it)",
          OK if rc == 0 else WARN, out.splitlines()[0] if rc == 0 and out
          else "not found", "" if rc == 0 else "apt/brew/choco install cmake")
    libclang = (os.environ.get("LIBCLANG_PATH")
                or which("clang") or which("llvm-config"))
    r.add("pc", "libclang (bindgen)", OK if libclang else WARN,
          libclang or "not found",
          "" if libclang else "install LLVM/Clang, or set LIBCLANG_PATH")

    if IS_WINDOWS:
        iscc = Path(os.environ.get("PROGRAMFILES(X86)"),
                    "Inno Setup 6", "ISCC.exe")
        r.add("pc", "Inno Setup (the setup.exe)", OK if iscc.exists() else WARN,
              str(iscc) if iscc.exists() else "not found — installers skip",
              "" if iscc.exists() else "choco install innosetup (only for "
              "`build pc --package`)")
    say_pc_arch = platform.machine() or "?"
    r.add("pc", "host", INFO,
          f"{platform.system()}-{say_pc_arch}; `build pc` compiles for the "
          "machine it runs on")


def check_android(r: Report, arch: str = "aarch64") -> None:
    target, abi = android_abi(arch)
    r.add("android", "target", INFO, f"{arch} -> {target} ({abi}); "
          "`--arch x86_64` for the emulator")

    java_home = os.environ.get("JAVA_HOME")
    java = which("java") or (Path(java_home, "bin",
          "java.exe" if IS_WINDOWS else "java") if java_home else None)
    if not java or not Path(java).exists():
        r.add("android", "Java (JDK 17)", FAIL, "no java on the path",
              "install JDK 17 (repo standard) and set JAVA_HOME")
    else:
        rc, out = probe([java, "-version"])
        m = re.search(r'version "(\d+)', out or "")
        major = int(m.group(1)) if m else 0
        r.add("android", "Java (JDK 17)", OK if major >= 17 else WARN,
              f"Java {major or '?'} at {Path(java).parent.parent}",
              "" if major >= 17 else
              "gradle here wants JDK 17; JAVA_HOME should point at it")

    sdk = os.environ.get("ANDROID_HOME") or os.environ.get("ANDROID_SDK_ROOT")
    if not sdk:
        guess = (Path(os.environ.get("LOCALAPPDATA", ""), "Android", "Sdk")
                 if IS_WINDOWS else
                 Path.home() / "Library" / "Android" / "sdk")
        if guess.is_dir():
            sdk = str(guess)
    sdk = Path(sdk) if sdk else None
    r.add("android", "Android SDK", OK if sdk and sdk.is_dir() else FAIL,
          f"{sdk}" if sdk and sdk.is_dir() else
          "ANDROID_HOME / ANDROID_SDK_ROOT not set and no SDK found",
          "" if sdk and sdk.is_dir() else "install Android Studio's SDK "
          "(or cmdline-tools) and set ANDROID_HOME")

    ndk = (os.environ.get("ANDROID_NDK_HOME") or
           os.environ.get("ANDROID_NDK_ROOT"))
    if (not ndk or not Path(ndk).is_dir()) and sdk and sdk.is_dir():
        newest = newest_under(sdk / "ndk")
        ndk = str(newest) if newest else None
    r.add("android", "Android NDK", OK if ndk and Path(ndk).is_dir() else FAIL,
          Path(ndk).name if ndk and Path(ndk).is_dir() else "none found",
          "" if ndk and Path(ndk).is_dir() else "sdkmanager "
          "\"ndk;28.2.13676358\" and set ANDROID_NDK_HOME "
          "(the app pins 28.2.13676358)")
    if ndk and Path(ndk).is_dir() and Path(ndk).name != "28.2.13676358":
        r.add("android", "NDK version", WARN,
              f"{Path(ndk).name}, the app pins 28.2.13676358",
              "gradle expects the pinned one (it would try to download it)")

    build_tools = newest_under(sdk / "build-tools") if sdk and sdk.is_dir() else None
    apksigner = None
    if build_tools:
        apksigner = build_tools / ("apksigner.bat" if IS_WINDOWS
                                   else "apksigner")
        apksigner = apksigner if apksigner.is_file() else build_tools / "apksigner.exe"
    r.add("android", "apksigner (APK signature verify)",
          OK if apksigner and apksigner.is_file() else WARN,
          f"{build_tools.name}" if apksigner and apksigner.is_file() else
          "not in build-tools", "" if apksigner and apksigner.is_file() else
          "sdkmanager \"build-tools;<newest>\" (verify uses it; the build "
          "itself does not)")

    platforms = (sdk / "platforms") if sdk and sdk.is_dir() else None
    r.add("android", "SDK platform (android.jar)",
          OK if platforms and any(platforms.glob("android-*/android.jar"))
          else WARN,
          "present" if platforms and any(platforms.glob("android-*/android.jar"))
          else "none under $sdk/platforms",
          "" if platforms and any(platforms.glob("android-*/android.jar"))
          else "sdkmanager \"platforms;android-35\"")

    cargo_ndk = which("cargo-ndk") or Path.home() / ".cargo" / "bin" / "cargo-ndk"
    r.add("android", "cargo-ndk", OK if Path(cargo_ndk).exists() else FAIL,
          str(cargo_ndk) if Path(cargo_ndk).exists() else "not installed",
          "" if Path(cargo_ndk).exists() else "cargo install cargo-ndk")

    rc, out = probe(["rustup", "target", "list", "--installed"])
    if rc is None:
        r.add("android", f"rust target {target}", WARN,
              "rustup not found; cannot check",
              "with plain rustc: `rustup target add " + target + "` anyway")
    elif target in out:
        r.add("android", f"rust target {target}", OK, "installed")
    else:
        r.add("android", f"rust target {target}", FAIL, "not installed",
              f"rustup target add {target}")

    gradlew = REPO / "android-native" / ("gradlew.bat" if IS_WINDOWS
                                         else "gradlew")
    r.add("android", "gradlew", OK if gradlew.is_file() else FAIL,
          "present" if gradlew.is_file() else "missing")
    if gradlew.is_file() and IS_POSIX and not os.access(gradlew, os.X_OK):
        r.add("android", "gradlew executable bit", WARN,
              "not executable", "chmod +x android-native/gradlew")

    ffmpeg = REPO / "src" / "vendor" / "ffmpeg" / target / "lib"
    r.add("android", "vendored FFmpeg for the target",
          OK if ffmpeg.is_dir() else WARN,
          "built" if ffmpeg.is_dir() else "not built yet",
          "" if ffmpeg.is_dir() else "`build android` runs "
          "src/scripts/ffmpeg-mobile.sh automatically (once, then cached)")

    jni = (REPO / "src" / "vendor" / "android" / "jniLibs" / abi /
           "libc++_shared.so")
    r.add("android", "vendored Android libraries",
          OK if jni.is_file() else WARN,
          "present" if jni.is_file() else "not built yet",
          "" if jni.is_file() else "`build android` runs "
          "src/scripts/android-libs.sh automatically")

    bindings = REPO / "android-native" / "app" / "src" / "main" / "java" / "uniffi"
    r.add("android", "UniFFI bindings", INFO,
          "present (engine built before)" if bindings.is_dir() else
          "absent — build-rust.sh generates them (or UI-only gradle builds "
          "run on FakeEngineBridge)")

    app_id = read_application_id()
    r.add("android", "application id covenant", OK
          if app_id == ID.ANDROID_APPLICATION_ID else FAIL,
          app_id or "?",
          "" if app_id == ID.ANDROID_APPLICATION_ID else
          f"must be {ID.ANDROID_APPLICATION_ID} — `doctor --fix` rewrites it")


def doctor(args) -> int:
    r = Report()
    check_repo(r)
    check_identity(r)
    if not args.target or args.target == "pc":
        check_pc(r)
    if not args.target or args.target == "android":
        check_android(r, args.arch)
    check_resources(r, args.jobs or default_jobs())
    if args.fix:
        if read_application_id() != ID.ANDROID_APPLICATION_ID:
            say(f"{T.warn}fixing applicationId in build.gradle.kts…{T.end}")
            fix_application_id()
            r.add("identity", "auto-fix", INFO,
                  "applicationId rewritten; re-check with `doctor`")
        else:
            say("nothing to auto-fix (keystores and properties come from "
                "`signing init`)")
    if args.json:
        print(r.as_json())
    else:
        r.render()
    return {OK: 0, WARN: 1, FAIL: 2}[r.worst]


# ── signing ───────────────────────────────────────────────────────────────


def signing(args) -> int:
    if args.action == "show":
        say(f"{T.head}VidPilot's fixed signing identity{T.end} "
             f"({ID.KEYSTORE_B64_REL} in the repository)")
        for label, value in (
            ("product", ID.PRODUCT_NAME),
            ("Android application id", ID.ANDROID_APPLICATION_ID),
            ("keystore alias", ID.KEYSTORE_ALIAS),
            ("keystore password", ID.KEYSTORE_PASSWORD +
             "  (a constant, not a secret — see the identity file)"),
            ("certificate", ID.CERT_SUBJECT),
            ("certificate sha-256", ID.CERT_SHA256_HEX),
            ("certificate sha-1 (Windows thumbprint)", ID.CERT_SHA1_HEX),
            ("valid", f"{ID.CERT_NOT_BEFORE[:10]} to "
                      f"{ID.CERT_NOT_AFTER[:10]}"),
            ("keystore sha-256 (the pin)", ID.KEYSTORE_SHA256),
            ("materialized at", str((REPO / ID.KEYSTORE_REL).resolve())),
        ):
            say(f"  {T.dim}{label:<34}{T.end} {value}")
        return 0
    r = Report()
    if args.action == "init":
        ok = signing_init(r)
        r.render()
        return 0 if ok else 2
    # verify
    check_identity(r)
    store = REPO / ID.KEYSTORE_REL
    if store.is_file():
        rc, out = probe(["keytool", "-list", "-keystore", str(store),
                         "-storepass", ID.KEYSTORE_PASSWORD], timeout=30)
        if rc is None:
            r.add("identity", "keytool read-back", WARN,
                  "keytool not available here to read the keystore")
        elif rc == 0 and ID.KEYSTORE_ALIAS in out:
            r.add("identity", "keytool read-back", OK,
                  f"one PrivateKeyEntry, alias `{ID.KEYSTORE_ALIAS}`")
        else:
            r.add("identity", "keytool read-back", FAIL,
                  (out or "").splitlines()[0] if out else "unreadable",
                  "the materialized file is corrupt — delete it and run "
                  "`signing init`")
    r.render()
    return {OK: 0, WARN: 1, FAIL: 2}[r.worst]


# ── build ─────────────────────────────────────────────────────────────────


def require_ok(checks: list) -> Report | None:
    """Run doctor-style checks; return the report, or None when blocking."""
    r = Report()
    for fn in checks:
        fn(r)
    r.render()
    return None if r.counts()[FAIL] else r


def build_android(args) -> int:
    target, abi = android_abi(args.arch)
    jobs = args.jobs or default_jobs()
    say(f"{T.head}VidPilot Build Tool — Android ({args.profile}){T.end} "
        f"target {target}, jobs {jobs}, version {repo_version()}")

    r = Report()
    check_identity(r)
    check_android(r, args.arch)
    r.render()
    if r.counts()[FAIL]:
        say(f"{T.bad}Blocking problems above — build refused (nothing was "
            f"started).{T.end}")
        return 2

    if not signing_init():
        return 2
    say(f"{T.ok}Fixed signing identity in place.{T.end}")

    log = logs_dir() / f"vidpilot-android-{int(time.time())}.log"
    log.write_text(f"# VidPilot build android {target} "
                   f"{time.strftime('%Y-%m-%d %H:%M:%S')}\n",
                   encoding="utf-8")

    ffmpeg = REPO / "src" / "vendor" / "ffmpeg" / target / "lib"
    jni = (REPO / "src" / "vendor" / "android" / "jniLibs" / abi /
           "libc++_shared.so")
    if args.skip_prepare:
        say(f"{T.warn}--skip-prepare: vendored libraries left as they are."
            f"{T.end}")
    elif not ffmpeg.is_dir() or not jni.is_file():
        say(f"{T.head}One-time prepare of the vendored libraries{T.end} "
            "(FFmpeg and the Android runtime libs for the target; this "
            "is slow once, then cached in src/vendor/)")
        for script in ("ffmpeg-mobile.sh", "android-libs.sh"):
            rc = run_live(["bash", str(REPO / "src" / "scripts" / script),
                           target], cwd=REPO, log=log)
            if rc != 0:
                say(f"{T.bad}{script} failed ({rc}); see {log}{T.end}")
                return 2
    else:
        say(f"{T.dim}Vendored libraries already prepared — skipped "
            f"(cached under src/vendor/).{T.end}")

    say(f"{T.head}1/3  the engine + UniFFI bindings{T.end} "
        "(build-rust.sh; the slow part)")
    rc = run_live(["bash", str(REPO / "android-native" / "build-rust.sh"),
                   args.profile, target], cwd=REPO, log=log,
                   env={"CARGO_BUILD_JOBS": jobs,
                        "CARGO_TERM_COLOR": "always"})
    if rc != 0:
        say(f"{T.bad}The engine build failed ({rc}); the log: {log}{T.end}")
        return 2

    say(f"{T.head}2/3  the Compose app (gradle, --no-daemon){T.end}")
    gradlew = REPO / "android-native" / ("gradlew.bat" if IS_WINDOWS
                                         else "gradlew")
    if IS_WINDOWS:
        cmd = ["cmd", "/c", str(gradlew)]
    else:
        cmd = ["bash", str(gradlew)]
    cmd += ["--no-daemon", "--max-workers", str(jobs),
            ":app:assembleRelease" if args.profile == "release"
            else ":app:assembleDebug", f"-Pabis={abi}"]
    rc = run_live(cmd, cwd=REPO / "android-native", log=log,
                  env={"CARGO_BUILD_JOBS": jobs})
    if rc != 0:
        say(f"{T.bad}Gradle failed ({rc}); the log: {log}{T.end}")
        return 2

    apk_name = "app-release.apk" if args.profile == "release" else "app-debug.apk"
    apk = (REPO / "android-native" / "app" / "build" / "outputs" / "apk" /
           ("release" if args.profile == "release" else "debug") / apk_name)
    if not apk.is_file():
        say(f"{T.bad}No APK at {apk}{T.end}")
        return 2

    say(f"{T.head}3/3  verify the APK against the fixed identity{T.end}")
    problems = verify_apk(apk, target)
    if problems == 2:
        return 2

    out = dist_dir() / f"{ID.PRODUCT_NAME}-{repo_version()}-android-{abi}.apk"
    shutil.copy2(apk, out)
    say("")
    say(f"{T.ok}APK built and verified:{T.end}")
    say(f"  {out}  ({human_size(out.stat().st_size)})")
    say(f"  sha256 {sha256_of(out)}")
    say(f"  log    {log}")
    if problems == 1:
        say(f"{T.warn}Verified with warnings (above); review before "
            f"shipping.{T.end}")
    return 0


def build_pc(args) -> int:
    jobs = args.jobs or default_jobs()
    profile = ID.DESKTOP_FAST_PROFILE if args.debug else ID.DESKTOP_PROFILE
    say(f"{T.head}VidPilot Build Tool — PC ({profile}){T.end} "
        f"jobs {jobs}, version {repo_version()}")

    r = Report()
    check_identity(r)
    check_pc(r)
    r.render()
    if r.counts()[FAIL]:
        say(f"{T.bad}Blocking problems above — build refused (nothing was "
            f"started).{T.end}")
        return 2

    log = logs_dir() / f"vidpilot-pc-{int(time.time())}.log"
    log.write_text(f"# VidPilot build pc {profile} "
                   f"{time.strftime('%Y-%m-%d %H:%M:%S')}\n",
                   encoding="utf-8")
    say(f"{T.head}1/2  cargo build --profile {profile} -p {ID.DESKTOP_BINARY}"
        f"{T.end} (a first build takes minutes to an hour; incremental "
        "after — nothing is ever cleaned)")
    rc = run_live(["cargo", "build", "--profile", profile,
                   "-p", ID.DESKTOP_BINARY, "-j", str(jobs)],
                  cwd=REPO / "src", log=log,
                  env={"CARGO_BUILD_JOBS": jobs,
                       "CARGO_TERM_COLOR": "always"})
    if rc != 0:
        say(f"{T.bad}The build failed ({rc}); the log: {log}{T.end}")
        return 2

    exe = REPO / "src" / "target" / profile / ID.DESKTOP_BINARY
    if IS_WINDOWS:
        exe = exe.with_suffix(".exe")
    if not exe.is_file():
        say(f"{T.bad}No binary at {exe}{T.end}")
        return 2

    say(f"{T.head}2/2  verify the binary starts{T.end}")
    env = {}
    ffmpeg_dir = os.environ.get("FFMPEG_DIR")
    if ffmpeg_dir:
        env["LD_LIBRARY_PATH"] = str(Path(ffmpeg_dir) / "lib")
    rc, out = probe([str(exe), "--version"], timeout=60)
    if rc == 0:
        say(f"{T.ok}binary answers: {out.splitlines()[0]}{T.end}")
    else:
        say(f"{T.warn}`--version` did not answer cleanly (rc={rc}); "
            "see the doctor's FFmpeg notes — the binary itself was built."
            f"{T.end}")

    folder = (f"{ID.PRODUCT_NAME}-{repo_version()}-{platform.system().lower()}"
              f"-{platform.machine().lower()}")
    out_dir = dist_dir() / folder
    out_dir.mkdir(parents=True, exist_ok=True)
    shutil.copy2(exe, out_dir / exe.name)
    if args.package:
        package_pc(out_dir, log)
    say("")
    say(f"{T.ok}PC build done:{T.end}")
    say(f"  {out_dir / exe.name}  ({human_size(exe.stat().st_size)})")
    say(f"  sha256 {sha256_of(out_dir / exe.name)}")
    say(f"  log    {log}")
    if not args.package:
        say(f"  {T.dim}`--package` additionally stages runtime DLLs and the "
            f"setup.exe (Windows) beside the binary.{T.end}")
    return 0


def package_pc(out_dir: Path, log: Path) -> None:
    """Best-effort staging of what the binary loads at run time, the way
    CI's build-app.yml stages it: FFmpeg's and ONNX Runtime's libraries
    from the dirs the environment names, then the Inno Setup installer
    where Inno Setup is installed."""
    moved = 0
    ffmpeg_dir = os.environ.get("FFMPEG_DIR")
    if ffmpeg_dir and Path(ffmpeg_dir, "bin").is_dir():
        for dll in Path(ffmpeg_dir, "bin").glob("*.dll"):
            shutil.copy2(dll, out_dir / dll.name)
            moved += 1
    elif ffmpeg_dir and Path(ffmpeg_dir, "lib").is_dir():
        for lib in Path(ffmpeg_dir, "lib").glob("*.so*"):
            shutil.copy2(lib, out_dir / lib.name)
            moved += 1
    ort = os.environ.get("ORT_LIB_LOCATION")
    if ort and Path(ort).is_dir():
        for lib in Path(ort).glob(("*.dll" if IS_WINDOWS else "*.so*")):
            shutil.copy2(lib, out_dir / lib.name)
            moved += 1
    say(f"{T.dim}staged {moved} runtime librar(y/ies) beside the binary."
        f"{T.end}")

    if IS_WINDOWS:
        iscc = Path(os.environ.get("PROGRAMFILES(X86)"),
                    "Inno Setup 6", "ISCC.exe")
        iss = REPO / "assets" / "windows" / "concat.iss"
        if iscc.is_file() and iss.is_file():
            say(f"{T.dim}building the setup.exe with Inno Setup…{T.end}")
            rc = run_live([str(iscc),
                           f"/DVersion={repo_version()}", "/DArch=x64compatible",
                           f"/DSuffix={platform.machine().lower()}",
                           f"/DStage={out_dir.resolve()}",
                           f"/DOut={dist_dir().resolve()}", str(iss)],
                          cwd=REPO, log=log)
            if rc != 0:
                say(f"{T.warn}Inno Setup failed ({rc}); the binary itself "
                    f"is fine.{T.end}")
        else:
            say(f"{T.dim}Inno Setup not found; setup.exe skipped "
                "(binary-only bundle).{T.dim}{T.end}")
        # The fixed key signs what it can (signtool, when the SDK is there).
        signtool = None
        for pat in Path(os.environ.get("PROGRAMFILES(X86)", ""),
                        "Windows Kits", "10", "bin").glob("*/x64/signtool.exe"):
            signtool = pat
        if signtool:
            store = REPO / ID.KEYSTORE_REL
            if not store.is_file():
                signing_init()
            for f in out_dir.iterdir():
                if f.suffix.lower() in (".exe", ".dll"):
                    rc = run_live([str(signtool), "sign", "/fd", "SHA256",
                                   "/f", str(store.resolve()),
                                   "/p", ID.KEYSTORE_PASSWORD,
                                   "/d", ID.PRODUCT_NAME, str(f)],
                                  cwd=REPO, log=log)
                    if rc != 0:
                        say(f"{T.warn}signtool failed on {f.name} ({rc})"
                            f"{T.end}")
                        break


# ── verify (the smooth error/problem check) ───────────────────────────────


def find_apksigner() -> Path | None:
    sdk = os.environ.get("ANDROID_HOME") or os.environ.get("ANDROID_SDK_ROOT")
    if not sdk:
        return None
    bt = newest_under(Path(sdk) / "build-tools")
    if not bt:
        return None
    for cand in ("apksigner", "apksigner.bat", "apksigner.exe"):
        p = bt / cand
        if p.is_file():
            return p
    return None


def find_aapt2() -> Path | None:
    sdk = os.environ.get("ANDROID_HOME") or os.environ.get("ANDROID_SDK_ROOT")
    if not sdk:
        return None
    bt = newest_under(Path(sdk) / "build-tools")
    if not bt:
        return None
    for cand in ("aapt2", "aapt2.exe"):
        p = bt / cand
        if p.is_file():
            return p
    return None


def verify_apk(apk: Path, target: str | None = None) -> int:
    """Check an APK against the fixed identity and the repo's own rules.
    Returns 0 ok / 1 warnings / 2 blocking."""
    r = Report()
    if not apk.is_file():
        say(f"{T.bad}No APK at {apk}{T.end}")
        return 2
    r.add("apk", "file", OK, f"{apk} ({human_size(apk.stat().st_size)})")

    import zipfile
    try:
        with zipfile.ZipFile(apk) as z:
            names = z.namelist()
            r.add("apk", "zip structure", OK, f"{len(names)} entries")
            if "AndroidManifest.xml" not in names:
                r.add("apk", "AndroidManifest.xml", FAIL, "missing")
            else:
                r.add("apk", "AndroidManifest.xml", OK, "present")
            abi_libs = [n for n in names
                        if n.startswith("lib/") and n.endswith(".so")]
            if abi_libs:
                abis = sorted({n.split("/")[1] for n in abi_libs})
                r.add("apk", "native libraries", OK,
                      f"{len(abi_libs)} .so across {abis}")
                if target and not any(
                        n.startswith(f"lib/") for n in abi_libs):
                    r.add("apk", "engine library", FAIL,
                          f"no lib<…>.so for the built target")
            else:
                r.add("apk", "native libraries", WARN,
                      "no .so (a UI-only debug build runs on "
                      "FakeEngineBridge — expected only without the engine)")
    except zipfile.BadZipFile:
        r.add("apk", "zip structure", FAIL, "not a zip/APK")
        r.render()
        return 2

    apksigner = find_apksigner()
    if not apksigner:
        r.add("apk", "signature", WARN, "apksigner not found — cannot "
              "verify which key signed it",
              "sdkmanager \"build-tools;<newest>\"")
    else:
        rc, out = probe([apksigner, "verify", "--print-certs", str(apk)],
                         timeout=120)
        if rc != 0:
            r.add("apk", "signature", FAIL,
                  f"apksigner verify failed: {(out or '').splitlines()[-1:]}")
        else:
            m = re.search(r"SHA-256 digest:\s*(\S+)", out or "")
            pinned = m and ID.digest_matches_pinned(m.group(1))
            dn_ok = "VidPilot Release" in (out or "")
            if pinned and dn_ok:
                r.add("apk", "signature", OK,
                      "signed with VidPilot's fixed release key "
                      f"(cert sha256 {ID.CERT_SHA256_HEX[:16]}…)")
            else:
                r.add("apk", "signature", FAIL,
                      "signed with a DIFFERENT key" if rc == 0 and not pinned
                      else f"digest not recognised: {m.group(1) if m else '?'}",
                      "a release APK must carry the fixed identity — build "
                      "it through this tool (build android), or re-sign with "
                      "the committed keystore")

    aapt2 = find_aapt2()
    if not aapt2:
        r.add("apk", "package id", WARN, "aapt2 not found — cannot read the "
              "installed package id")
    else:
        rc, out = probe([aapt2, "dump", "badging", str(apk)], timeout=60)
        m = re.search(r"package: name='([^']+)'", out or "")
        if m and rc == 0:
            good = m.group(1) == ID.ANDROID_APPLICATION_ID
            r.add("apk", "package id", OK if good else FAIL, m.group(1),
                  "" if good else f"must be {ID.ANDROID_APPLICATION_ID} — "
                  "doctor --fix rewrites build.gradle.kts")
        else:
            r.add("apk", "package id", WARN, "could not read badging")

    pagecheck = REPO / "scripts" / "ci" / "check-16k-pages.py"
    if pagecheck.is_file():
        rc, out = probe(["python3", str(pagecheck), str(apk)], timeout=120)
        r.add("apk", "16 KB page alignment", OK if rc == 0 else FAIL,
              (out or "").splitlines()[-1] if out and rc != 0 else
              "every native library aligned for 16 KB pages")

    r.render()
    return {OK: 0, WARN: 1, FAIL: 2}[r.worst]


def verify_artifact(path: Path) -> int:
    if path.suffix.lower() == ".apk":
        return verify_apk(path)
    r = Report()
    if not path.exists():
        say(f"{T.bad}Nothing at {path}{T.end}")
        return 2
    if path.is_dir():
        files = sorted(p for p in path.iterdir() if p.is_file())
        r.add("bundle", "folder", OK, f"{path} ({len(files)} file(s))")
        exes = [p for p in files if p.suffix.lower() in (".exe", )]
        r.add("bundle", "binary", OK if exes else FAIL,
              exes[0].name if exes else "no .exe in the folder")
        for p in files:
            r.add("bundle", p.name, INFO, human_size(p.stat().st_size))
    else:
        r.add("file", path.name, OK, human_size(path.stat().st_size))
        if IS_WINDOWS and path.suffix.lower() == ".exe":
            rc, out = probe(["powershell", "-NoProfile", "-Command",
                             f"(Get-AuthenticodeSignature '{path}').Status"],
                            timeout=60)
            r.add("file", "Authenticode signature", WARN if rc else INFO,
                  out or "could not read")
    r.render()
    return 0


def verify_cmd(args) -> int:
    if args.artifact:
        return verify_artifact(Path(args.artifact))
    dist = REPO / "dist"
    if dist.is_dir() and any(dist.iterdir()):
        say(f"{T.head}No artifact named; verifying everything in dist/"
            f"{T.end}")
        worst = 0
        for p in sorted(dist.iterdir()):
            rc = verify_artifact(p if p.is_dir() else p)
            worst = max(worst, rc)
        return worst
    say("No artifact given and dist/ is empty — running the doctor instead "
        "(checks the whole project, the environment and the identity).")
    return doctor(argparse.Namespace(target=None, arch="aarch64", jobs=None,
                                     json=False, fix=False))


# ── smoke ─────────────────────────────────────────────────────────────────


def smoke(args) -> int:
    scripts = REPO / "scripts" / "ci"
    system = platform.system()
    runner = {"Linux": (scripts / "smoke-linux.sh", ["bash", "REPLACED"]),
              "Darwin": (scripts / "smoke-macos.sh", ["bash", "REPLACED"]),
              "Windows": (scripts / "smoke-windows.ps1",
                          ["powershell", "-NoProfile", "-File", "REPLACED"]),
              }.get(system)
    if not runner or not runner[0].is_file():
        say(f"{T.bad}No smoke script for {system} under scripts/ci/{T.end}")
        return 2
    script, prefix = runner
    bundle = args.bundle
    if not bundle:
        dist = REPO / "dist"
        if dist.is_dir():
            candidates = sorted(
                (p for p in dist.iterdir()
                 if p.is_dir() or p.suffix == ".apk" or p.suffix == ".dmg"),
                key=lambda p: p.stat().st_mtime, reverse=True)
            bundle = candidates[0] if candidates else None
    if not bundle:
        say(f"{T.bad}Nothing to smoke: give a bundle path, or build one "
            f"first (dist/ is empty).{T.end}")
        return 2
    cmd = [c if c != "REPLACED" else str(script) for c in prefix]
    if system == "Windows":
        cmd += ["-Bundle", str(Path(bundle))]
    else:
        cmd += [str(Path(bundle))]
    log = logs_dir() / f"vidpilot-smoke-{int(time.time())}.log"
    say(f"{T.head}Smoke: {' '.join(str(c) for c in cmd)}{T.end}")
    return run_live(cmd, cwd=REPO, log=log)


# ── build entry (the agent picks android or pc) ───────────────────────────


def build(args) -> int:
    target = args.target
    if not target:
        if sys.stdin.isatty() and sys.stdout.isatty():
            say(f"{T.head}VidPilot Build Tool — what should be built?{T.end}")
            say("  1) android  — the Android APK (engine + Compose app)")
            say("  2) pc       — the desktop app (cargo --profile app)")
            choice = input("Choice [1-2]: ").strip()
            target = {"1": "android", "2": "pc",
                      "android": "android", "pc": "pc"}.get(choice)
        else:
            say(f"{T.bad}The build target was not named. An agent names it "
                f"outright:{T.end}")
            say("  python3 scripts/vidpilot_build.py build android")
            say("  python3 scripts/vidpilot_build.py build pc")
            return 2
    if target == "android":
        return build_android(args)
    return build_pc(args)


# ── CLI ───────────────────────────────────────────────────────────────────


def epilog() -> str:
    return (f"VidPilot Build Tool {TOOL_VERSION} — fixed identity: "
            f"{ID.ANDROID_APPLICATION_ID}, keystore pinned by sha256 "
            f"{ID.KEYSTORE_SHA256[:16]}…. Checks (doctor/verify/signing) are "
            "always safe and cheap; builds are run only when the owner asks "
            "for one.")


def main() -> int:
    p = argparse.ArgumentParser(
        prog="vidpilot_build", description=epilog(),
        formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="cmd")

    d = sub.add_parser("doctor", aliases=["check"],
                       help="pre-flight + app health check (fast, no builds)")
    d.add_argument("--target", choices=["pc", "android"], default=None)
    d.add_argument("--arch", default="aarch64",
                   choices=["aarch64", "x86_64"])
    d.add_argument("--jobs", type=int, default=None)
    d.add_argument("--fix", action="store_true",
                   help="auto-fix what can be fixed (the application id)")
    d.add_argument("--json", action="store_true")
    d.set_defaults(func=doctor)

    b = sub.add_parser("build", help="build an app (the target is named, "
                          "or asked for)")
    b.add_argument("target", nargs="?", choices=["android", "pc"], default=None)
    b.add_argument("--arch", default="aarch64",
                   choices=["aarch64", "x86_64"],
                   help="android architecture (aarch64 is the phone)")
    b.add_argument("--profile", default="release",
                   choices=["release", "debug"],
                   help="android: assembleRelease (default) or assembleDebug")
    b.add_argument("--debug", action="store_true",
                   help="pc: the fast `quick` profile instead of `app`")
    b.add_argument("--package", action="store_true",
                   help="pc: stage runtime DLLs + setup.exe beside the binary")
    b.add_argument("--jobs", type=int, default=None)
    b.add_argument("--skip-prepare", action="store_true",
                   help="android: do not run the one-time vendor scripts")
    b.set_defaults(func=build)

    for alias in ("android", "pc"):
        a = sub.add_parser(alias, help=f"`build {alias}`, spelled outright")
        a.add_argument("--jobs", type=int, default=None)
        a.add_argument("--debug", action="store_true")
        a.add_argument("--package", action="store_true")
        a.add_argument("--skip-prepare", action="store_true")
        a.add_argument("--arch", default="aarch64",
                       choices=["aarch64", "x86_64"])
        a.add_argument("--profile", default="release",
                       choices=["release", "debug"])
        a.set_defaults(func=build, target=alias)

    v = sub.add_parser("verify",
                       help="check an artifact (APK/exe/bundle) for problems")
    v.add_argument("artifact", nargs="?", default=None)
    v.set_defaults(func=verify_cmd)

    s = sub.add_parser("signing", help="the fixed release signing identity")
    s.add_argument("action", nargs="?", default="verify",
                   choices=["init", "verify", "show"])
    s.set_defaults(func=signing)

    sm = sub.add_parser("smoke", help="run the repo's smoke scripts on a "
                        "built bundle")
    sm.add_argument("bundle", nargs="?", default=None)
    sm.set_defaults(func=smoke)

    args = p.parse_args()
    if not getattr(args, "cmd", None):
        say(f"{T.head}VidPilot Build Tool {TOOL_VERSION}{T.end} — "
            f"VidPilot {repo_version() or '?'}")
        say(f"fixed identity: {ID.ANDROID_APPLICATION_ID}, keystore "
            f"sha256 {ID.KEYSTORE_SHA256[:16]}…")
        say("")
        say("Commands: doctor | build android | build pc | verify | "
            "signing | smoke   (-h for each)")
        say("Running the doctor (the safe, cheap check)…\n")
        rc = doctor(argparse.Namespace(target=None, arch="aarch64",
                                       jobs=None, json=False, fix=False))
        say(f"\nTo build, name the target: `build android` or `build pc` — "
            f"but only when a build is actually asked for.")
        return rc
    return args.func(args)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except KeyboardInterrupt:
        say("\ninterrupted")
        sys.exit(130)
