# Synchronization protocol

This document specifies version 3 of the protocol used by devices to share saves through a
Conchiglia Cloud server. It is the reference for the following implementations:

- **Server**: [`src/protocol.rs`](src/protocol.rs), [`src/patch.rs`](src/patch.rs) and
  [`src/sync.rs`](src/sync.rs).
- **Client**: the `conchiglia_core::cloud` module in the
  [Conchiglia repository](https://github.com/getconchiglia/conchiglia), also used by
  Conchiglia 3DS and Conchiglia DSi.

The protocol is designed to minimize traffic. A device is only informed of what has changed since
its last request, and only the bytes of a save that differ are transmitted.

Version 3 extends version 2 with [cheats](#cheats). Devices that only support
[version 1](#version-1) are still served.

Paths under `/api` are used by the web interface. They are not part of the protocol and may change
at any time.

## Contents

- [Version negotiation](#version-negotiation)
- [Connection code](#connection-code)
- [Requests](#requests)
- [Save keys](#save-keys)
- [Signatures](#signatures)
- [Saves](#saves)
- [Operations](#operations)
- [Cheats](#cheats)
- [Status codes](#status-codes)
- [Conflict resolution](#conflict-resolution)
- [Version 1](#version-1)
- [Security considerations](#security-considerations)
- [Test vectors](#test-vectors)
- [Protocol evolution](#protocol-evolution)

## Version negotiation

`GET /protocol` returns the oldest and the newest version supported by the server. The request
requires no headers and the response is not signed. This endpoint is the same in all versions:

```json
{ "server": "conchiglia-cloud", "oldest": 1, "newest": 3 }
```

Clients should only request it after receiving an unsigned 404 response, which indicates that the
server does not recognize the path. The client then informs the user as follows:

| Condition | Action |
| --- | --- |
| The version in the path is lower than `oldest` | Update the application |
| The version in the path is higher than `newest` | Update the server |
| `/protocol` is not available, but the response to `GET /v1/saves` is signed | Update the server |
| Neither is available | The address does not belong to a Conchiglia Cloud server |

## Connection code

The web page provides a connection code for each device, as text and as a QR code:

```
conchiglia:SERVER#USER:TOKEN
conchiglia:http://192.0.2.10:8766#ada:abcd-efgh-ijkm-npqr-stuv
```

| Field | Format |
| --- | --- |
| `SERVER` | Begins with `http://` or `https://` and has no trailing `/`. Request paths are appended to it |
| `USER` | 1 to 32 characters from `a-z`, `0-9`, `-` and `_` |
| `TOKEN` | Secret of the device. It is never transmitted |

## Requests

| Request | Description |
| --- | --- |
| `GET /v2/changes/MARK` | Lists the saves that have changed since `MARK`, or all saves if `MARK` is `0` |
| `GET /v2/saves/KEY/REVISION/FROM` | Downloads a revision. `FROM` is the revision that the device already has, or 0 |
| `PUT /v2/saves/KEY/BASE` | Uploads a save that replaces revision `BASE`, or 0 if the server has none |
| `DELETE /v2/saves/KEY/BASE` | Deletes a save from all devices, if `BASE` is still the latest revision |
| `PUT /v2/names/KEY` | Sets the name of a save to the content of the body |
| `GET /v3/cheats/GAME` | Downloads the cheats of a game |

All requests include the following headers:

| Header | Value |
| --- | --- |
| `x-conchiglia-user` | User name, in lowercase |
| `x-conchiglia-nonce` | Text that is unique to each request |
| `x-conchiglia-signature` | [Signature](#signatures) of the request |

## Save keys

A save is identified by a key in the format `CONSOLE:GAME`, such as `nds:AMCE-1A2B`. The colon is
transmitted as is, and not as `%3A`.

| Field | Format |
| --- | --- |
| `CONSOLE` | 1 to 8 characters from `a-z` and `0-9` |
| `GAME` | 1 to 64 characters from `A-Z`, `a-z`, `0-9`, `-`, `_` and `.`. It does not begin with a dot |

The server accepts any key in this format. All clients must derive keys in the same way, since a
save is only shared between devices that use the same key for it.

### DS games

`CONSOLE` is `nds`. `GAME` consists of:

1. the game code, or the internal name if there is no code;
2. a hyphen;
3. the header checksum stored at offset `0x15E` of the ROM, as four uppercase hexadecimal digits.

### GBA games

`CONSOLE` is `gba`. `GAME` consists of the following, as in `gba:ABCE-F9801D43`:

1. the game code, stored at offset `0xAC` of the ROM, and a hyphen. Both are omitted unless all four
   characters of the code are in `A-Z` or `0-9`;
2. the CRC-32 of the ROM, as computed by zlib, as eight uppercase hexadecimal digits. All trailing
   `0x00` and `0xFF` bytes are excluded, because some copies are truncated at that point.

The header is not sufficient to identify a GBA game. Its checksum has only 8 bits, and modified
games often keep the header of the original, so that the save of one game would replace that of
the other. As a consequence, a new version of a modified game has a different key and starts without
a save.

Computing the key requires reading the entire ROM, which can be up to 32 MiB. Clients should do so
once, when the game is first shared, and store the result. On devices with slow storage, the size of
each read is significant. The following times were measured on a 3DS with a ROM of 32 MiB:

| Read size | Time |
| --- | --- |
| 1 KiB | 80 s |
| 4 KiB | 24 s |
| 512 KiB | 5 s |

Larger reads do not provide any further improvement.

### Save slots

A game can have up to ten save slots, numbered from 0 to 9. Slot 0 uses the key described above. The
other slots append a dot and their number, as in `nds:AMCE-1A2B.3`.

## Signatures

Requests and responses are signed with HMAC-SHA256. The key is the token in lowercase, without any
character other than letters and digits: `ABCD-efgh` becomes `abcdefgh`.

The signed message consists of the following lines, each terminated by `\n`, followed by the 32 bytes
of the SHA-256 of the body, which may be empty:

| Line | Request | Response |
| --- | --- | --- |
| 1 | `request` | `response` |
| 2 | Method, such as `PUT` | Nonce of the request |
| 3 | Path, such as `/v2/saves/nds:A/0` | Status code, such as `200` |
| 4 | Nonce | None |

The path is the one received by the server. If the server address includes a path of its own, the
proxy must remove it, and it is not part of the signature.

The signature is transmitted in hexadecimal, in the `x-conchiglia-signature` header of both requests
and responses. Clients must not trust a response without a valid signature, regardless of its status.

## Saves

The **hash** of a save is the SHA-256 of its content without trailing `0xFF` bytes, in lowercase
hexadecimal. Programs pad save files in different ways, and saves that differ only in their padding
are considered equal.

Saves are compressed with zlib for transmission. A save can be up to 16 MiB before compression, and a
body up to 16 MiB plus 64 KiB.

Responses describe a save as follows. Both sides must ignore unknown fields.

```json
{
  "key": "nds:AMCE-1A2B.3",
  "revision": 4,
  "modified": 1766577600,
  "hash": "157dca92…",
  "name": "Second run"
}
```

| Field | Description |
| --- | --- |
| `key` | [Key](#save-keys) of the save |
| `revision` | Revision number |
| `modified` | Modification time in Unix seconds, according to the clock of the server |
| `hash` | Hash of the save, or empty if the revision is a [deletion](#deletion) |
| `name` | Name assigned by the user. Omitted if there is none |

### Content

A save contains exactly the contents of the save memory of the cartridge, from the first byte to the
last. Some programs add their own data to the file or change the order of the bytes. Clients must
revert these changes before hashing, comparing or transmitting a save, and reapply them when writing
the file. Save states are not saves.

The number of trailing `0xFF` bytes may differ from that of the cartridge, and the length of a save
therefore does not identify the type of memory. When writing a save, clients adjust its length to the
requirements of the program that uses it, only by adding or removing trailing `0xFF` bytes.

Clients must exclude files that they cannot convert, because other devices would receive a save that
their programs cannot read.

#### DS saves

The `.sav` files of most programs already comply with this format.

- `.dsv` files contain 122 additional bytes, ending with `|-DESMUME SAVE-|`. Current clients exclude
  these files.
- Homebrew and downloadable games are not shared.

#### GBA saves

The save memory has one of the following sizes:

| Memory | Size in bytes |
| --- | --- |
| EEPROM | 512 or 8192 |
| SRAM | 32768 |
| Flash | 65536 or 131072 |

Files of any other size are excluded, except in the following case.

**Real-time clock.** For games with a clock, some emulators append 16 bytes that contain the time. If a
file is 16 bytes longer than one of the sizes above, these bytes are not part of the save, since they
change even when there is no progress. A client that replaces such a file must preserve its existing 16
bytes.

**EEPROM byte order.** Games transfer EEPROM data in groups of 8 bytes. In a save, the bytes are in the
order in which they are transferred, most significant bit first, as in the files of most emulators.
Programs that use the GBA hardware of the 3DS may store each group in reverse order: `08 07 … 01`
instead of `01 02 … 08`. In this case, the client must pad the save with `0xFF` to the size of the
memory and then reverse every group. The order cannot be determined from the file, and the client must
know which program the file belongs to.

## Operations

### List of changes

The body of the response to `GET /v2/changes/MARK` is the following object, compressed with zlib:

```json
{ "now": 1766577660, "mark": "5b0e6c1f9a3d4e27", "all": false, "saves": [] }
```

| Field | Description |
| --- | --- |
| `now` | Current time of the server. Clients use it to correct their own clock, which may be inaccurate on a console |
| `mark` | Identifier of the current state, with up to 32 letters and digits. The client stores it together with the saves and includes it in its next request |
| `all` | `true` if the list contains every save. The client must then discard any other save it knew |
| `saves` | Latest revision of each save that has been uploaded, deleted or renamed since the requested mark |

A save that has been removed through the web interface, and no longer exists on the server, is listed
with revision 0 and an empty hash.

`all` is `true` when the requested mark is `0` or is not known to the server. The server retains the
last 1000 marks, and discards them when it is restarted.

When nothing has changed, the response is smaller than 100 bytes.

### Patches

A patch describes how to obtain a save from another one. All numbers are encoded as unsigned LEB128, as
in WebAssembly. A patch consists of:

1. the length of the new save in bytes;
2. any number of blocks, each containing the number of unchanged bytes, the number of changed bytes, and
   the changed bytes.

All bytes after the last block are unchanged. Beyond the end of the old save, its bytes are considered to
be `0xFF`.

For example, `06 01 02 58 59` transforms `abc` into `aXY FF FF FF`.

### Download

The body of the response consists of a JSON object on a single line, `\n`, and data compressed with zlib:

```
{"from":3}
```

If `from` is 0, the data is the complete save. Otherwise, it is a [patch](#patches) for the revision
specified in `from`. The server chooses between the two: it may no longer have revision `FROM`, or the
patch may not be advantageous.

The client must verify the result against the hash of the save. If they do not match, the local copy did
not correspond to revision `FROM`, and the client must repeat the request with `FROM` set to 0. Old
revisions are removed, and a revision that was previously listed may no longer be available.

### Upload

The body of the request consists of a JSON object on a single line, `\n`, and data compressed with zlib:

```
{"modified":1766577600,"hash":"157dca92…","title":"Example Game","from":3}
```

| Field | Description |
| --- | --- |
| `modified` | Modification time, adjusted to the clock of the server. If it is in the future, the server uses the current time |
| `hash` | Hash of the complete save |
| `from` | 0 or omitted if the data is the complete save. Otherwise, the revision to which the patch applies, which may be older than `BASE` |
| `title` | Optional. Title of the game, only displayed in the web interface and limited to 120 characters. If omitted, the title of the previous revision is kept |
| `name` | Optional. Name of the save. If omitted, the current name is kept |

Saves that contain only `0x00` and `0xFF` bytes are rejected, so that an empty save never replaces
existing progress.

`BASE` must be the latest revision on the server. The new revision is assigned the next number:

```json
{ "revision": 5, "modified": 1766577600, "before": "5b0e6c1f9a3d4e27", "mark": "c02d…" }
```

`before` is the mark that was valid before the request. If it matches the mark stored by the client, no
other change has occurred, and the client can store the new `mark`.

### Deletion

A deletion adds a revision with an empty hash and no data. Previous revisions are retained up to the
configured limit and can be restored through the web interface. The response is the same as for an upload.

A device that has a copy of the save deletes it, unless it contains progress that has never been uploaded.
In that case, the device uploads the save again.

### Renaming

The body of the request is the name in UTF-8, or empty to remove it. The server removes control characters
and keeps the first 40 characters. The response only contains `before` and `mark`.

Renaming does not create a new revision. The last name received by the server is used.

## Cheats

The server has a cheat database in `usrcheat.dat` format, and only transmits the section of the requested
game. `GAME` consists of:

1. the four characters of the game code, in `A-Z` or `0-9`;
2. a hyphen;
3. a checksum of the first 512 bytes of the ROM, as eight uppercase hexadecimal digits. The checksum is a
   CRC-32 without the final inversion: the value for `123456789` is `340BC6D9`.

The body of the response is the section of the game, exactly as stored in the database, compressed with
zlib. Its size is limited to 1 MiB before compression. The database is obtained from the internet or from a
user, and clients must treat its contents as untrusted.

Sections do not include a version. Clients store the section and request it again only when the user asks
for an update.

## Status codes

| Status | Body | Meaning |
| --- | --- | --- |
| 200 | As described for each operation | Success |
| 400 | None | The upload is corrupted or empty, or does not match its hash |
| 401 | None | Unknown user or invalid signature. **Not signed** |
| 404 | None | The save, the revision or the cheats do not exist, or the key is not valid |
| 409 | Latest revision, or `null` | `BASE` is not the latest revision. The client must compare the saves again |
| 410 | None | The server does not have the revision specified in `from`. The client must send the complete save |
| 500 | None | Internal error. Not always signed |
| 503 | None | The cheat database is not configured or is temporarily unavailable |
| 507 | None | The maximum number of saves has been reached. Existing saves are not affected |

The server may respond with 404, 405, 408 or 413 before verifying the signature, and a proxy may return any
status. These responses are not signed.

## Conflict resolution

The server only rejects uploads that are not based on the latest revision. All other decisions are made by
the clients, which must follow the same rules:

1. Store the hash and the revision that the device and the server last had in common. The revision alone is
   not sufficient, because numbering restarts when a save is removed through the web interface.
2. If the hashes are equal, no transfer is required.
3. If only one side has changed since the last synchronization, it prevails, regardless of the modification
   times.
4. If both sides have changed, or no common revision is stored, the most recent save prevails. A local save
   that is replaced must be kept as a backup.
5. A deletion prevails only if the local save has not changed since the last synchronization. The local save
   must be kept as a backup.
6. After a 409 response, compare the saves with the revision in the response and repeat the operation a
   limited number of times.

## Version 1

Requests are signed in the same way as in later versions. The complete list of saves is always returned, and
saves are always transmitted in full:

| Request | Description |
| --- | --- |
| `GET /v1/saves` | Returns `{ "now": 1766577660, "saves": [] }`, without compression |
| `GET /v1/saves/KEY/REVISION` | Returns the compressed save, without any additional data |
| `PUT /v1/saves/KEY/BASE` | Same as in version 2, without `from`. Returns the description of the stored save |

The description of a save includes three additional fields: `title`, `device` and `size`. Deleted saves are
not listed, and `BASE` is 0 for them.

Servers that only support version 1 provide neither the paths of later versions nor `/protocol`.

## Security considerations

- **Confidentiality.** Over HTTP, saves, titles and the name of the user can be read by anyone with access to
  the network path.
- **Replay.** The server does not store nonces, and a recorded request can be sent again. A repeated upload or
  deletion is rejected with 409, unless the latest revision has the same number as `BASE` again, which can
  occur after a save has been removed through the web interface. A repeated renaming request can restore a
  previous name.

## Test vectors

The following values use the token `abcd-efgh`, the nonce `n` and the body `body`. They are verified by the
tests of both the server and the client.

| Input | Result |
| --- | --- |
| Request `PUT /v1/saves/nds:A/0` | `e0b61df9b6e814bdd8bee55d322bb7920e3c689d7ab6af799f0ea147bf3fea40` |
| Response with status 200 | `4246568e82f3da53540d2f3c24797f48c3568011f6e6f7a26d2f93091fbb0398` |
| Hash of `save` followed by `FF FF` | `157dca92e4250458339d4b835250d44c238f3355e1b7986195188ee434e9baff` |
| Patch from `abc` to `aXY FF FF FF` | `06 01 02 58 59` |

The following values concern GBA games, which the server does not distinguish from other games. They are
verified by the tests of `conchiglia-core`.

| Input | Result |
| --- | --- |
| Key of a 256-byte ROM with `ABCE` at `0xAC`, `96` at `0xB2`, `FF` from `0xC0` onwards, and `00` elsewhere | `gba:ABCE-F9801D43` |
| Key of the same ROM with `00` instead of `ABCE` | `gba:EAF5427F` |
| Hash of `save`, padded with `FF` to 32768 bytes and followed by 16 bytes of clock data | Same as the hash of `save` above |
| Hash of a 512-byte EEPROM file in reverse order: `FF FF FF FF 65 76 61 73`, then `FF` | Same as the hash of `save` above |

## Protocol evolution

Servers and devices are updated at different times, and a console may remain on an older version for a long
period. Changes must therefore comply with the following rules:

- Optional fields can be added to JSON objects, since both sides ignore unknown fields.
- Any other change that an older server or client would not understand requires a new version in the path, such
  as `/v4`, alongside the existing ones. `/protocol` must report the supported versions.

This specification must be updated before the implementations and their tests.
