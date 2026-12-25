# Conchiglia Cloud

Conchiglia Cloud is a small self-hosted server that keeps DS and DSi game saves in sync
between computers with [Conchiglia](https://github.com/getconchiglia/conchiglia) and
consoles with [Conchiglia 3DS](https://github.com/getconchiglia/conchiglia-3ds).

It runs on any machine that stays on, such as a home server, for one or more users.

## Features

- **Conflict handling**: the most recent save wins, earlier versions are kept, and an
  empty save never replaces progress.
- **Save slots**: up to ten saves for each game, with names that are the same on every
  device.
- **Little traffic**: devices only hear about what has changed, and only the parts of a
  save that are different are sent. When nothing has changed, one small request is enough.
- **Web page**: each user can add devices, search the games by title, and download, rename,
  restore or delete saves.
- **Covers**: downloaded from an online database and kept on the server.
- **Cheats**: a console gets those of the game it needs, a few KB, from an online database or
  from one that the user uploads.
- **One token for each device**: it is never sent over the network, and can be revoked
  without touching the other devices.
- **Compatibility check**: devices tell the user when the server or the app is too old for
  the other one.
- **Several users**, who sign up with an invitation code.
- **Simple to run**: one container, one volume, and no external database.

## Local deployment

This guide runs the server on a machine of your home network. It takes a few minutes.

### 1. Prepare the machine

- Install [Docker](https://docs.docker.com/engine/install/) with the Compose plugin.
  `docker compose version` has to print a version.
- The image is for 64-bit systems, on x86-64 or ARM processors. Small ARM boards are enough,
  since nothing is compiled there.
- Give the machine a fixed address in the settings of your router, since devices remember
  it. The guide calls it `SERVER-ADDRESS`: replace it with yours, such as the address that
  `hostname -I` prints on Linux.

### 2. Get the project

```sh
git clone https://github.com/getconchiglia/conchiglia-cloud.git
cd conchiglia-cloud
cp .env.example .env
```

Open `.env` and replace the value of `CONCHIGLIA_CLOUD_INVITE` with a code that is hard to
guess. Whoever knows it can create an account.

### 3. Start the server

```sh
docker compose up --detach
```

The first start downloads the image. Then check that the server answers:

```sh
curl http://SERVER-ADDRESS:8766/health
```

If it only answers on the machine itself, allow TCP port 8766 in its firewall.

### 4. Create an account

Open `http://SERVER-ADDRESS:8766` in a browser, choose to create an account, and enter the
invitation code. The password needs at least 8 characters.

Use the address of the machine and not `localhost`, even on the machine itself: the page
passes its own address on to the devices, and `localhost` would mean something else there.

### 5. Add the devices

On the page, under *Devices*, add each computer or console. Its token is only shown once.

- **Conchiglia**: in the settings, turn on the cloud saves and paste the connection code.
- **Conchiglia 3DS**: press X, open *Shared saves*, choose *Scan the QR code*, and point the
  outer camera at the page.

Each account can have up to 10 devices.

### 6. Close the sign-ups

When everybody has an account, empty the code in `.env` and apply the change:

```sh
docker compose up --detach
```

The [administration guide](docs/ADMINISTRATION.md) covers updates, backups, users, access
from outside the home, and troubleshooting.

## Configuration

The variables go in `.env`, or in the environment of the container manager in use.

| Variable | Default | Purpose |
| --- | --- | --- |
| `CONCHIGLIA_CLOUD_INVITE` | empty | Invitation code to create an account. When empty, sign-ups are closed |
| `CONCHIGLIA_CLOUD_PORT` | `8766` | Port on the machine |
| `CONCHIGLIA_CLOUD_GAMES` | `200` | Saves for each user, counting every slot of a game. Beyond it new ones are refused, and the others go on |
| `CONCHIGLIA_CLOUD_REVISIONS` | `3` | Versions kept of each save, including the current one |
| `CONCHIGLIA_CLOUD_COVERS` | `true` | Shows the covers of the games on the web page. See [Covers](docs/ADMINISTRATION.md#covers) |
| `CONCHIGLIA_CLOUD_CHEATS` | `true` | Gives devices cheats from an online database. With `false`, only from those that users upload: see [Cheats](docs/ADMINISTRATION.md#cheats) |
| `CONCHIGLIA_CLOUD_URL` | address of the page | Address given to computers |
| `CONCHIGLIA_CLOUD_CONSOLE_URL` | address given to computers | Address given to consoles, if they need another one: see [Access from outside](docs/ADMINISTRATION.md#access-from-outside) |
| `CONCHIGLIA_CLOUD_NETWORK` | none | Docker network of a reverse proxy. Only used [with `compose.proxy.yaml`](docs/ADMINISTRATION.md#access-from-outside) |

## Security

Devices use their token to sign every request and to check every answer, so nobody on the
network can send, change or swap saves, even over plain HTTP. Plain HTTP does not hide the
content, though: saves, and the password typed on the page, could be read on the way. This
is usually acceptable on a home network. Do not expose the port directly to the internet:
the administration guide describes the alternatives.

## Local development

The server is written in Rust, and needs [version 1.92 or later](https://rustup.rs). Docker
is not required.

```sh
git clone https://github.com/getconchiglia/conchiglia-cloud.git
cd conchiglia-cloud
CONCHIGLIA_CLOUD_INVITE=friends cargo run -- serve
```

The page is then at `http://localhost:8766`, and the data in `data`, which Git ignores. To
add a console, open the page with the address of the computer instead.

To try it in a container, build the image from the files here instead of downloading it. It
compiles the whole server, which keeps a small machine busy for a while:

```sh
docker compose --file compose.yaml --file compose.build.yaml up --build --detach
```

Before proposing a change, run the same checks as the continuous integration:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

| Path | Content |
| --- | --- |
| `src` | The server: accounts, storage, sync protocol, web API, covers and cheats |
| `web` | The web page, without any build step. It becomes part of the program, so restart the server after a change |
| `tests` | Tests of the whole server through its web API |
| [`PROTOCOL.md`](PROTOCOL.md) | Reference of the sync protocol, for this server and its clients |

## Use of artificial intelligence

This project is developed with extensive use of generative AI tools, which contributed to
the code, the tests, the documentation and the graphics. The software is provided as is,
without warranty of any kind. Keep a backup of your saves, and report anything that does
not work as described in the
[issues](https://github.com/getconchiglia/conchiglia-cloud/issues).

## Legal notice

Conchiglia Cloud is an independent project. It is not affiliated with, endorsed by or
sponsored by any manufacturer of consoles or publisher of games. Product names are used
only to describe compatibility, and belong to their respective owners. The project
contains no games and no game artwork.

## License

Licensed under either the [MIT License](LICENSE-MIT) or the
[Apache License 2.0](LICENSE-APACHE), at your option. Third-party components have their own
licenses, listed in [THIRD-PARTY.md](THIRD-PARTY.md).
