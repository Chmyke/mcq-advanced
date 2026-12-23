# Security

MCQ Advanced is open source, so nothing it protects may depend on hidden code. Protection comes
from keys alone (Kerckhoffs's principle), built from standard primitives with no home-made
cryptography. This page says what is guaranteed, what is not, and how it works.

## Reporting a vulnerability

Use GitHub's private vulnerability reporting on this repository ("Security" tab, "Report a
vulnerability"). Please do not open a public issue for a security problem.

## In short, for a teacher

MCQ Advanced **prevents** reading the paper before you open it, reading the answers during the exam,
changing a copy once handed in, and copying a neighbour's letters: everyone has their own order.

It **does not prevent** a second phone, a photograph, a web search on another device, or a student
typing someone else's name. No program running on the student's own device can. It records exits
from the exam window and identical copies, as reasons to ask a question, never as verdicts. For an
exam that counts, watch the room, as on paper.

## What is guaranteed, and what is not

During an exam the paper is necessarily readable on the student's device: no software can stop a
photograph or a memory dump. The guarantees below hold within that limit.

| Threat | What MCQ Advanced does |
|---|---|
| Reading the paper before the exam | With an opening code, the paper is encrypted and opens with the code the teacher gives when the exam starts. The code is an option: without it, anyone with the file reads the questions, never the answers. |
| Reading the answers during the exam | The answer key is encrypted apart, with a key students do not have. Correct flags, explanations and rules are absent from the student copy; only the number of options to tick is announced. |
| Circulating a forged paper | Every package is signed. A copy taken on a paper signed by someone else is sealed for that other key: the teacher's Correct cannot open it and says so, so the forgery shows at correction. The player no longer shows a fingerprint to compare: no student did, and the teacher hands the file out directly. |
| Altering a package or a copy | Any changed byte makes the signature or the authenticated encryption fail; the file is refused. |
| Reading or forging another student's copy | A copy is sealed for the teacher's key alone, so no one else reads it. The student's name is declared, as on paper: a copy handed in under another name is not detected by the file itself. |
| Copying from a neighbour | Questions and options are shuffled per student unless the teacher turns it off: neighbours see them in different orders. |
| Changing answers after seeing the correction | The copy is sealed before any correction is shown; in an exam the correction opens only with an end code the teacher reveals once every copy is in, if the teacher chose one. |
| Cheating on time | Elapsed time and focus losses are recorded in the copy, **not guaranteed**: without a server, a device's clock can be changed. |
| Searching the web during the exam | Focus losses are **detected and reported, not prevented**. |

**The exam room.** The Studio serves the sealed package and the player to the local network, over
plain HTTP: a browser accepts no certificate for a local address without a warning. What travels
is already sealed: the package is signed and its answers encrypted, each copy is encrypted for the
teacher's key alone. Someone on the same network could read the questions, as anyone in the room
can, and someone who controls the network could serve a false page: use a network you trust. The
room accepts only this package and its copies, writes nowhere but its own folder, and stops with
the program. Drafts are sealed like copies, so a copy left unfinished is collected as it stands.
The first copy an attempt hands in is final: one sent again after the correction changes nothing.
Requests have a time limit, a size limit and a share of the room per device, so one phone cannot
shut the others out. **Not prevented**: anyone in the room can hand in a copy under any name, as
with paper; the teacher sees it in the list.

Practice packages have no opening code: their answers are readable at once, and the player says so.

The player saves the session after every change in the browser's storage, on the student's own
device: the answers given so far, never the paper nor its answers. It renders the paper's Markdown
without raw HTML, links or remote images, so a paper cannot run code in the player.

## Keys and codes

- **Teacher identity**, created by the first publication: an Ed25519 key signs packages, an X25519
  key receives copies and answer keys. The Studio keeps it on the teacher's computer (the profile
  of the program, or the browser's storage), **not encrypted**: whoever opens the teacher's session
  can open the copies, as they could open any of the teacher's files. The backup, the `.mcqid`
  file, is encrypted with a passphrase (Argon2id, at least 12 characters). **Keep a backup**:
  without the computer nor the file and its passphrase, copies cannot be read.
- **Opening code**, optional, generated with the package: 12 symbols of Crockford base 32, such as
  `K7QM-2XWD-9FHA`, 60 random bits. Typing is forgiving: case, dashes and the letters O, I and L
  (read as 0, 1 and 1) do not matter. A teacher can choose a phrase instead (at least 12
  characters), at the cost of a guessable secret if the phrase is weak.
- **End code**, optional, same form: opens the answer key once the teacher reveals it.
- **Codes found again.** Since version 0.5 both codes are derived, not drawn: each is
  HMAC-SHA256, keyed by the identity's secret signing seed, of a label, the code's role and the
  package's random paper id, cut to the same 60 bits. Without the identity they are as
  unpredictable as random codes; with it, the Studio finds the codes of a package again from the
  package alone, on any computer, and checks them by opening what they lock. This gives the
  teacher nothing new: the identity already opens the answer key. A package published before
  0.5 has random codes, which only the teacher's note keeps; it still opens as before.
- **Copy id**, never shown to students: 50 bits of the sealed copy's SHA-256, so the teacher's
  tools notice a copy dropped twice.

## Primitives

All from the RustCrypto and dalek projects, pure Rust, also built for WebAssembly:

| Purpose | Primitive | Crate |
|---|---|---|
| Key from a code or passphrase | Argon2id v1.3; 19 MiB, 2 passes for codes, 64 MiB, 3 passes for passphrases; settings stored in each file | `argon2` |
| Encryption of the paper, answer key and identity | XChaCha20-Poly1305, random 192-bit nonces | `chacha20poly1305` |
| Signature of packages | Ed25519, strict verification | `ed25519-dalek` |
| Sealing for the teacher | HPKE (RFC 9180), base mode, DHKEM X25519 with HKDF-SHA256, ChaCha20-Poly1305 | `hpke` |
| Hashes, derived codes | SHA-256, HMAC-SHA256 (RFC 2104) | `sha2` |

Secrets in memory are wiped after use (`zeroize`). Every decoder bounds its reads by the data
present and refuses malformed input without panicking.

## Files

Integers are little-endian; `bytes` fields carry a `u32` length.

**Identity (`.mcqid`)**: `"MCQI"`, version, the two public keys, Argon2id settings, salt, then
the encrypted secret keys; every byte before them is authenticated.

**Package (`.mcqpack`)**: a 130-byte header (`"MCQP"`, version, flags, paper id, the teacher's
public keys, Argon2id settings, two salts), then:

1. the content key, encrypted under the opening code (in clear for practice packages);
2. the student copy and its media, encrypted under the content key;
3. the answer key's key, sealed with HPKE for the teacher;
4. the same key encrypted under the end code, when there is one;
5. the same key in clear, for practice packages only;
6. the full paper, author notes removed, encrypted under the answer key's key;
7. an Ed25519 signature over everything before it.

Each encrypted field is bound to the header (SHA-256 of the header plus a label naming the
field, as associated data), so fields cannot be moved between packages.

**Copy (`.mcqres`)**: `"MCQR"`, version, paper id, the teacher's sealing key, then the HPKE
encapsulated key and ciphertext of the answers, with the header as associated data.

The exact layouts are documented in `crates/mcq-crypto/src`. Reproducible test vectors, from a
fixed seed, are in `crates/mcq-crypto/tests/vectors.txt`; the tests also alter every byte of
each file and check that it is refused.

## For teachers

- Hand the package out yourself (shared drive, class page, USB key): Correct refuses any copy
  taken on a paper signed by another key.
- Give the opening code when the exam starts, not before.
- Reveal the end code only once every copy has been handed in. Forgot to note it? Load the
  package in the Studio's Correct space with your identity: it shows the code again.
- Save your key once, from Publish, and keep the file and its passphrase apart.
