# Protocol

How devices share saves with a Conchiglia Cloud server, version 1. This is the
reference for both halves:

- the server, in [`src/protocol.rs`](src/protocol.rs) and [`src/sync.rs`](src/sync.rs);
- the clients, in `conchiglia_core::cloud`, in the
  [repository of Conchiglia](https://github.com/getconchiglia/conchiglia). Conchiglia 3DS
  uses it too.

The `/api` paths belong to the web page. They are not part of the protocol, and may
change at any time.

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
| `GET /v1/saves` | Lists the last revision of each save |
| `GET /v1/saves/KEY/REVISION` | Downloads a revision |
| `PUT /v1/saves/KEY/BASE` | Uploads a save based on the revision `BASE`, or 0 if the server has none |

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

Conchiglia 3DS adds a dot and the number to save numbers other than the first, as in
`nds:AMCE-1A2B.3`.

## Signatures

Both sides sign with HMAC-SHA256. The key is the token without anything other than
letters and digits, in lower case: `ABCD-efgh` becomes `abcdefgh`.

The message is a text followed by the 32 bytes of the SHA-256 of the body, which may be
empty. Each line of the text ends with `\n`, the last one too.

| Request | Response |
| --- | --- |
| `request` | `response` |
| the method, such as `PUT` | the nonce of the request |
| the path, such as `/v1/saves/nds:A/0` | the status, such as `200` |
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

A save in a response is described like this. Clients have to ignore fields they do not
know:

```json
{
  "key": "nds:AMCE-1A2B",
  "revision": 4,
  "modified": 1766577600,
  "hash": "157dca92…",
  "title": "Example Game",
  "device": "Living room",
  "size": 8192
}
```

`modified` is in Unix seconds, by the clock of the server. `size` is in bytes, before
compression. Clients only need the first four fields.

### List

```json
{ "now": 1766577660, "saves": [] }
```

`now` is the clock of the server. Clients use it to correct their own, since that of a
console may be wrong.

### Download

The body is the compressed save. The client checks it against the hash in the list. Old
revisions are removed, so one that was listed may be gone.

### Upload

The body is a JSON object on a single line, `\n`, and the compressed save:

```
{"modified":1766577600,"hash":"157dca92…","title":"Example Game"}
```

- `modified` is converted to the clock of the server. If it is in the future, the server
  uses the current time.
- `hash` has to be that of the save.
- `title` is optional, and only shown on the web page. The server keeps the first 120
  characters. Without a title, it keeps that of the revision before.

Saves with nothing but `0x00` and `0xFF` are refused, so that an empty save never
replaces any progress.

`BASE` has to be the last revision on the server. The new one gets the number after it.

## Statuses

| | Body | |
| --- | --- | --- |
| 200 | see above | For an upload, the save as it was stored |
| 400 | | The upload is damaged or empty, or does not match its hash |
| 401 | | Unknown user, or wrong signature. **Not signed** |
| 404 | | No such revision, or the key is not valid |
| 409 | the last revision, or `null` | `BASE` is not the last revision: compare again |
| 500 | | The server failed. Not always signed |
| 507 | | Too many games to add another. Those already there go on |

The server may also answer 404, 405, 408 or 413 before it reads the signature, and a
proxy may answer anything. Those responses are not signed.

## Choosing the save that wins

The server only refuses uploads that are not based on the last revision. The rest is up
to the clients, which have to do the same:

1. Remember the hash and the revision that both sides had in common the last time. The
   revision alone is not enough: numbers start over when a save is deleted on the page.
2. If the hashes are equal, there is nothing to send.
3. If only one side has changed since then, it wins, whatever the clocks say.
4. If both have changed, or nothing is remembered, the most recent one wins. A local
   save that is replaced is kept as a backup.
5. After a 409, compare with the revision in the answer, and try again a few times.

## What is not protected

- **Reading.** Over plain HTTP, anyone on the way can read the saves, the titles and the
  name of the user.
- **Repeating.** The server does not remember nonces, so a request that was recorded can
  be sent again. An upload is then refused with 409, unless the last revision has the
  number in `BASE` again, which can happen after the save is deleted on the page.

## Test values

With the token `abcd-efgh`, the nonce `n` and the body `body`:

| | |
| --- | --- |
| Request `PUT /v1/saves/nds:A/0` | `e0b61df9b6e814bdd8bee55d322bb7920e3c689d7ab6af799f0ea147bf3fea40` |
| Response with status 200 | `4246568e82f3da53540d2f3c24797f48c3568011f6e6f7a26d2f93091fbb0398` |
| Hash of `save` followed by `FF FF` | `157dca92e4250458339d4b835250d44c238f3355e1b7986195188ee434e9baff` |

The tests of both halves check them.

## Changing it

Servers and devices are updated at different times, and a console may stay behind for
long.

- **New optional fields** in JSON are fine: both sides ignore those they do not know.
- **Anything else** that an older server or client would not understand needs a new
  version in the path, `/v2/saves`, beside the old one.

Change this file first, then the two halves and their tests.
