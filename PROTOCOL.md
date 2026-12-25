# Protocol

How devices share saves with a Conchiglia Cloud server, version 3. This is the
reference for both halves:

- the server, in [`src/protocol.rs`](src/protocol.rs), [`src/patch.rs`](src/patch.rs) and
  [`src/sync.rs`](src/sync.rs);
- the clients, in `conchiglia_core::cloud`, in the
  [repository of Conchiglia](https://github.com/getconchiglia/conchiglia). Conchiglia 3DS
  uses it too.

It is made to send as little as possible: a device only hears about what has changed
since the last time, and only the bytes of a save that are different travel. Devices
that only know [version 1](#version-1) are still served. Version 3 only adds
[cheats](#cheats) to version 2.

The `/api` paths belong to the web page. They are not part of the protocol, and may
change at any time.

## Versions

`GET /protocol` tells the oldest and the newest version that the server understands. It
needs no headers, the answer is not signed, and it will be like this in every version:

```json
{ "server": "conchiglia-cloud", "oldest": 1, "newest": 3 }
```

Clients do not ask it every time. They do when the server answers 404 without a signature,
which means that it does not have the path. Then they tell the user what to update:

- the app, if the version in the path is older than `oldest`;
- the server, if that version is newer than `newest`, or if there is no `/protocol` but the
  server signs its answer to `GET /v1/saves`;
- nothing, if it is not a Conchiglia Cloud server at all: the address is wrong.

## Connection code

The web page gives it for each device, as text and as a QR code:

```
conchiglia:SERVER#USER:TOKEN
conchiglia:http://192.0.2.10:8766#ada:abcd-efgh-ijkm-npqr-stuv
```

- `SERVER` begins with `http://` or `https://` and has no `/` at the end. The paths below
  are added to it.
- `USER` has 1 to 32 characters among `a-z`, `0-9`, `-` and `_`.
- `TOKEN` is the secret of that device. It never travels.

## Requests

| | |
| --- | --- |
| `GET /v2/changes/MARK` | Lists the saves that have changed since `MARK`, or all of them if it is `0` |
| `GET /v2/saves/KEY/REVISION/FROM` | Downloads a revision, for a device that has the revision `FROM`, or 0 for none |
| `PUT /v2/saves/KEY/BASE` | Uploads a save that replaces the revision `BASE`, or 0 if the server has none |
| `DELETE /v2/saves/KEY/BASE` | Deletes a save on every device, if `BASE` still is its last revision |
| `PUT /v2/names/KEY` | Gives a save the name in the body |
| `GET /v3/cheats/GAME` | Downloads the cheats of a game |

Each request has these headers:

| | |
| --- | --- |
| `x-conchiglia-user` | The user, in lower case |
| `x-conchiglia-nonce` | A text that is different for every request |
| `x-conchiglia-signature` | The signature of the request |

### Keys

`CONSOLE:GAME`, such as `nds:AMCE-1A2B`. The colon is sent as it is, not as `%3A`.

- `CONSOLE` has 1 to 8 characters among `a-z` and `0-9`.
- `GAME` has 1 to 64 characters among `A-Z`, `a-z`, `0-9`, `-`, `_` and `.`, and does not
  begin with a dot.

The server accepts any key like that. Clients have to agree on what goes in it. For
DS games, `GAME` is:

- the game code, or the internal name if there is no code;
- a hyphen;
- the header checksum stored at `0x15E` in the ROM, as four hexadecimal digits in
  upper case.

A game may have several save slots, from 0 to 9. The first one has the key above. The
others add a dot and their number, as in `nds:AMCE-1A2B.3`.

## Signatures

Both sides sign with HMAC-SHA256. The key is the token without anything other than
letters and digits, in lower case: `ABCD-efgh` becomes `abcdefgh`.

The message is a text followed by the 32 bytes of the SHA-256 of the body, which may be
empty. Each line of the text ends with `\n`, the last one too.

| Request | Response |
| --- | --- |
| `request` | `response` |
| the method, such as `PUT` | the nonce of the request |
| the path, such as `/v2/saves/nds:A/0` | the status, such as `200` |
| the nonce | |

The path is the one the server receives. If the address of the server has a path of its
own, a proxy has to remove it, and it is not signed.

The signature travels in hexadecimal. That of the response is in
`x-conchiglia-signature` too. A client must not trust a response without a valid
signature, whatever its status.

## Saves

The **hash** of a save is the SHA-256 of its content without the `0xFF` bytes at the
end, in lower case hexadecimal. Programs fill the end of the file in their own way, so
saves that only differ there are the same.

Saves travel compressed with zlib. They have at most 16 MiB before compression, and a
body has at most 16 MiB and 64 KiB.

A save in a response is described like this. Both sides have to ignore fields they do not
know:

```json
{
  "key": "nds:AMCE-1A2B.3",
  "revision": 4,
  "modified": 1766577600,
  "hash": "157dca92…",
  "name": "Second run"
}
```

- `modified` is in Unix seconds, by the clock of the server.
- `hash` is empty if that revision is a [deletion](#deletion).
- `name` is what the user calls it. It is left out if there is none.

### Changes

The body is this, compressed with zlib:

```json
{ "now": 1766577660, "mark": "5b0e6c1f9a3d4e27", "all": false, "saves": [] }
```

- `now` is the clock of the server. Clients use it to correct their own, since that of a
  console may be wrong.
- `mark` stands for the saves as they are now. The client remembers it together with
  them, and asks with it the next time. It has up to 32 letters and digits.
- `saves` has the last revision of each save that was uploaded, deleted or renamed since
  the mark in the request. A save that the server does not have any more, because it was
  removed on the web page, has the revision 0 and an empty hash.
- `all` is true if these are all the saves there are, and the client has to forget those it
  knew. It happens with the mark `0`, and with one that the server does not remember: it
  keeps the last 1000, and starts over when it is restarted.

The answer when nothing has changed is less than 100 bytes long.

### Patches

What makes one save out of another. All numbers are unsigned LEB128, as in WebAssembly:

1. the length of the new save in bytes;
2. any number of times: how many bytes stay the same, how many are different, and those
   that are different.

Bytes after the last difference stay the same. Where the old save has already ended, it
counts as `0xFF`.

For example, `06 01 02 58 59` turns `abc` into `aXY FF FF FF`.

### Download

The body is a JSON object on a single line, `\n`, and data compressed with zlib:

```
{"from":3}
```

If `from` is 0, the data is the save. Otherwise it is the patch that makes the save out of
that revision. The server decides: it may not have `FROM` any more, or the patch may not
be worth it.

The client checks the save against its hash. If it does not match, what the client had was
not what it thought, and it asks again with `FROM` 0. Old revisions are removed, so one
that was listed may be gone.

### Upload

The body is a JSON object on a single line, `\n`, and data compressed with zlib:

```
{"modified":1766577600,"hash":"157dca92…","title":"Example Game","from":3}
```

- `modified` is converted to the clock of the server. If it is in the future, the server
  uses the current time.
- `hash` has to be that of the save.
- `from` is 0 or left out if the data is the save, and otherwise the revision that the data
  is a patch for. It may be an older one than `BASE`.
- `title` is the name of the game, which is optional and only shown on the web page. The
  server keeps the first 120 characters. Without it, it keeps that of the revision before.
- `name` is optional too. Without it, the save keeps its name.

Saves with nothing but `0x00` and `0xFF` are refused, so that an empty save never
replaces any progress.

`BASE` has to be the last revision on the server. The new one gets the number after it:

```json
{ "revision": 5, "modified": 1766577600, "before": "5b0e6c1f9a3d4e27", "mark": "c02d…" }
```

`before` was the mark until this request. If it is the one the client remembers, the client
has missed nothing, and can remember `mark` from now on.

### Deletion

It adds a revision with an empty hash, which has no data. The revisions before it stay
until they are too many, and the web page can bring them back. The answer is that of an
upload.

A device that has the save removes its own, unless it has progress that the server never
got. In that case it uploads the save again.

### Names

The body is the name in UTF-8, or empty for none. The server keeps the first 40 characters,
without those that control the text. The answer has only `before` and `mark`.

Names do not make a new revision. The last one to arrive wins.

## Cheats

The server has a database of cheats in the format `usrcheat.dat`, and only sends the part
about one game. `GAME` is made of:

- the four characters of the game code, among `A-Z` and `0-9`;
- a hyphen;
- a checksum of the first 512 bytes of the ROM, as eight hexadecimal digits in upper case.
  It is a CRC-32 without the inversion at the end: that of `123456789` is `340BC6D9`.

The body is the section of that game as it is in the database, compressed with zlib. It has
at most 1 MiB before compression. The database comes from the internet or from a user, so
nothing in it can be taken for granted.

A section says nothing about its version. Clients keep it, and ask again when the user wants
a newer one.

## Statuses

| | Body | |
| --- | --- | --- |
| 200 | see above | |
| 400 | | The upload is damaged or empty, or does not match its hash |
| 401 | | Unknown user, or wrong signature. **Not signed** |
| 404 | | No such save or revision, no cheats for that game, or the key is not valid |
| 409 | the last revision, or `null` | `BASE` is not the last revision: compare again |
| 410 | | The server does not have the revision in `from`: send the whole save |
| 500 | | The server failed. Not always signed |
| 503 | | The server has no database of cheats, or cannot download it now |
| 507 | | Too many games to add another. Those already there go on |

The server may also answer 404, 405, 408 or 413 before it reads the signature, and a
proxy may answer anything. Those responses are not signed.

## Choosing the save that wins

The server only refuses uploads that are not based on the last revision. The rest is up
to the clients, which have to do the same:

1. Remember the hash and the revision that both sides had in common the last time. The
   revision alone is not enough: numbers start over when a save is removed on the page.
2. If the hashes are equal, there is nothing to send.
3. If only one side has changed since then, it wins, whatever the clocks say.
4. If both have changed, or nothing is remembered, the most recent one wins. A local
   save that is replaced is kept as a backup.
5. A deletion only wins if the local save has not changed since then. The local save is
   kept as a backup.
6. After a 409, compare with the revision in the answer, and try again a few times.

## Version 1

Its requests are signed in the same way. It always lists every save, and sends them whole:

| | |
| --- | --- |
| `GET /v1/saves` | `{ "now": 1766577660, "saves": [] }`, not compressed |
| `GET /v1/saves/KEY/REVISION` | The compressed save, and nothing else |
| `PUT /v1/saves/KEY/BASE` | As above, without `from`. The answer is the save as it was stored |

A save is described with three fields more, `title`, `device` and `size`. Deleted saves are
left out, and `BASE` is 0 for them.

A server that is older than version 2 has neither the paths of the others nor `/protocol`.

## What is not protected

- **Reading.** Over plain HTTP, anyone on the way can read the saves, the titles and the
  name of the user.
- **Repeating.** The server does not remember nonces, so a request that was recorded can
  be sent again. An upload or a deletion is then refused with 409, unless the last revision has the
  number in `BASE` again, which can happen after the save is removed on the page. An old
  name can come back.

## Test values

With the token `abcd-efgh`, the nonce `n` and the body `body`:

| | |
| --- | --- |
| Request `PUT /v1/saves/nds:A/0` | `e0b61df9b6e814bdd8bee55d322bb7920e3c689d7ab6af799f0ea147bf3fea40` |
| Response with status 200 | `4246568e82f3da53540d2f3c24797f48c3568011f6e6f7a26d2f93091fbb0398` |
| Hash of `save` followed by `FF FF` | `157dca92e4250458339d4b835250d44c238f3355e1b7986195188ee434e9baff` |
| Patch from `abc` to `aXY FF FF FF` | `06 01 02 58 59` |

The tests of both halves check them.

## Changing it

Servers and devices are updated at different times, and a console may stay behind for
long.

- **New optional fields** in JSON are fine: both sides ignore those they do not know.
- **Anything else** that an older server or client would not understand needs a new
  version in the path, `/v4`, beside the old ones. `/protocol` has to tell which ones there
  are.

Change this file first, then the two halves and their tests.
