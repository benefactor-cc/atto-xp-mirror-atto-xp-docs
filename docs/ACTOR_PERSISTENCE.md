# Actor disk persistence and restart

Actors may persist **data only** so a host can restart an actor after
process death, backgrounding, or a crash. This is a restart mechanism
for iOS and Android, not a substitute for host authority: anything the
host issued is re-issued on restore.

## What may be persisted

- The actor's JSON-shaped data (plain objects, dense arrays, strings,
  finite numbers, booleans, `null`), bounded by quotas.
- A host-owned `actorId` and a monotonic `revision`.

## What must never be persisted

Handles, tokens, capabilities, generations, owners, app/scene/window
identifiers, pointers, callbacks, JNI handles, or views. Persisting
authority would let a stale file resurrect a revoked actor. The
reference encoder rejects these field names at any depth, and the host
must re-issue handles and re-check generation, revision, foreground
state, and entitlements after every restore.

## Envelope

The host-reference format (`atto-xp-ui/lib/actor_persistence.mjs`) is a
versioned, canonical-JSON envelope:

```json
{"actorId":"counter-1","checksum":"<sha256 hex>","data":{"value":42},
 "format":"atto-xp/actor-persistence","revision":3,"version":1}
```

The checksum is SHA-256 over the canonical payload (all fields except
`checksum`, keys sorted recursively). Decoding requires the exact key
set, the canonical byte form, and a matching checksum **before** any
state is exposed to the caller. Restore additionally requires the same
`actorId` and a strictly greater `revision`, and never mutates the
current state in place.

## Storage rules

- Write atomically: temp file in the same directory, `fsync`, rename,
  then `fsync` the directory. A crash leaves the old or the new file,
  never a torn one.
- Read with `O_NOFOLLOW` (refuse symlinks), require a regular file,
  and enforce the byte quota before decoding.
- On iOS, store under the app container (e.g. `Application Support` or
  `Documents`); do not rely on the cache directory, which the OS may
  purge. On Android, store in app-private storage (`filesDir`), not
  shared/external storage.
- A corrupt, tampered, or stale snapshot is rejected and the actor
  starts from its initial state; never fall back to partially applying
  decoded fields.

## Evidence

This document and the Node host-reference tests describe the contract
only. They are not evidence that any native iOS/Android store, signing
path, or physical-device restart has been executed.
