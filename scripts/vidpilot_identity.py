# SPDX-License-Identifier: AGPL-3.0-or-later
# SPDX-FileCopyrightText: 2026 Jareer Abdullah
"""VidPilot's fixed build identity.

The one source of the package name and the signing key every build
depends on.

These values are PERMANENT. They were invented once, on 2026-12-19, and
they must never change again: whatever happens, every VidPilot build on
every machine - a laptop, a cloud sandbox, CI - produces the same Android
package id and signs with the same key, so one build always installs over
another.

The covenant, in three rules:

1.  `ANDROID_APPLICATION_ID` is the app's id. The build tool checks it is
    what `android-native/app/build.gradle.kts` says, and refuses to build
    on drift.
2.  The release keystore is committed to the repository, base64 in
    `build/signing/vidpilot-release.keystore.b64`, and pinned by the
    SHA-256 below. It is a self-signed key made on purpose to be public in
    this repository - it is not a distributor secret; its whole value is
    being the SAME key everywhere, forever. Never regenerate it, never
    replace it.
3.  The passwords are constants, not secrets: the key travels with the
    code, so guarding the password would guard nothing. They are part of
    the identity and never change either.

If a fingerprint ever stops matching, something is wrong: stop,
investigate, report. Do not "fix" it by generating a new key - that would
orphan every installed VidPilot.
"""

from __future__ import annotations

import base64
import hashlib
import pathlib

# - the product -------------------------------------------------------------

PRODUCT_NAME = "VidPilot"

# The Android application id: VidPilot's own, invented once, fixed forever.
# (The Kotlin `namespace` stays `app.concat.editor` - it is internal code
# wiring, and the UniFFI bindings are generated into it; only the installed
# app's identity is VidPilot's.)
ANDROID_APPLICATION_ID = "app.vidpilot.studio"
ANDROID_NAMESPACE = "app.concat.editor"

# The desktop binary keeps its name (`concat`, what a user launches and what
# the concat-* crates are made of); the product the window announces is
# VidPilot. The shipping cargo profile is `app` (src/Cargo.toml).
DESKTOP_PROFILE = "app"
DESKTOP_FAST_PROFILE = "quick"
DESKTOP_BINARY = "concat"

# - the fixed release signing identity -------------------------------------
# A 4096-bit RSA self-signed code-signing certificate, in one PKCS12 that
# is both the Android keystore and the Windows .pfx. Generated once,
# committed, pinned. Valid for a hundred years: 2026-12-19 to 2126-12-19.

KEYSTORE_ALIAS = "vidpilot"
KEYSTORE_PASSWORD = "vidpilot-fixed-release-key"
KEY_PASSWORD = KEYSTORE_PASSWORD

# Committed (base64, text) in the repository - the portable form.
KEYSTORE_B64_REL = "build/signing/vidpilot-release.keystore.b64"
# Materialized (binary) on the machine that builds - never committed.
KEYSTORE_REL = "build/signing/vidpilot-release.keystore"

# The pins. SHA-256 of the keystore file as committed:
KEYSTORE_SHA256 = "a5d58db9d99012c637dc2096847cdf31824a775c518047a489b466092fd3aa79"

# The certificate inside it:
CERT_SHA256_HEX = "b830a30597d8f40fd534180dbfa8b75673328f932b96fbb8f82f2228f93aa519"
CERT_SHA256_B64 = "uDCjBZfY9A/VNBgNv6i3VnMyj5Mrlvu4+C8iKPk6pRk="
CERT_SHA1_HEX = "4ffe54a4d9ec154ecfed029a83627f8b63ef9332"
CERT_SUBJECT = "CN=VidPilot Release, OU=VidPilot Build, O=VidPilot"
CERT_NOT_BEFORE = "2026-12-19T00:00:00"
CERT_NOT_AFTER = "2126-12-19T00:00:00"
CERT_SERIAL_HEX = "0x1473cfe0c08d127321cbeb61732c1e431fc57eec"

# - helpers ------------------------------------------------------------------


def keystore_bytes_pinned(raw: bytes) -> bool:
    """True when `raw` is exactly the committed keystore."""
    return hashlib.sha256(raw).hexdigest() == KEYSTORE_SHA256


def cert_sha256_bytes() -> bytes:
    """The pinned certificate SHA-256, as raw bytes, to compare with what
    apksigner / signtool print for a signed artifact."""
    return bytes.fromhex(CERT_SHA256_HEX)


def digest_matches_pinned(token: str) -> bool:
    """True when a digest string printed by a signing tool (hex, colon-hex
    or base64 - tools print it differently) is the pinned certificate's."""
    t = token.strip().replace(":", "").replace(" ", "")
    try:
        if len(t) == 64:
            return bytes.fromhex(t) == cert_sha256_bytes()
    except ValueError:
        pass
    try:
        d = base64.b64decode(t + "==", validate=False)
        if len(d) == 32:
            return d == cert_sha256_bytes()
    except Exception:
        pass
    return False


def repo_root_from(here: pathlib.Path) -> pathlib.Path:
    """The repository root, given any path inside it (the scripts/ dir)."""
    return here.parent if here.name == "scripts" else here
