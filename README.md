# Conchiglia Cloud

Conchiglia Cloud is a self-hosted server that synchronizes DS, DSi and GBA game saves between
computers running [Conchiglia](https://github.com/getconchiglia/conchiglia) and consoles
running [Conchiglia 3DS](https://github.com/getconchiglia/conchiglia-3ds) or
[Conchiglia DSi](https://github.com/getconchiglia/conchiglia-dsi). It is designed for small,
always-on machines such as home servers, and supports multiple users.

## Purpose

Conchiglia Cloud is a free and open source project for people who want to preserve the games
they own, in the same way that others digitize their records and discs. It is designed to be
self-hosted: saves remain on hardware under the control of their owner, and no subscription
or third-party account is required.

## Features

- Automatic conflict resolution. Previous revisions are retained, and an empty save never
  replaces existing progress.
- Up to ten named save slots per game, shared by all devices.
- Incremental synchronization: only changes are transmitted, and a single small request is
  sufficient when nothing has changed.
- Web interface for managing devices and for searching, downloading, renaming, restoring and
  deleting saves.
- Computers and consoles are connected by scanning a QR code.
- Individual token for each device, which is never transmitted and can be revoked separately.
- Covers and cheats obtained from online databases, both optional.
- Version negotiation, which informs the user when the server or an application must be
  updated.
- Registration by invitation code.
- Deployment as a single container with one volume and no external database.

## Requirements

- A 64-bit machine with an x86-64 or ARM processor. Single-board computers are sufficient,
  since the container image is prebuilt.
- [Docker](https://docs.docker.com/engine/install/) with the Compose plugin.
- A static address on the local network, which can usually be assigned in the settings of the
  router.

## Installation

In the following steps, replace `SERVER-ADDRESS` with the address of the machine.

1. Download the project and create the configuration file:

   ```sh
   git clone https://github.com/getconchiglia/conchiglia-cloud.git
   cd conchiglia-cloud
   cp .env.example .env
   ```

2. In `.env`, set `CONCHIGLIA_CLOUD_INVITE` to a code that is difficult to guess. Anyone who
   knows the code can create an account.

3. Start the server and verify that it responds:

   ```sh
   docker compose up --detach
   curl http://SERVER-ADDRESS:8766/health
   ```

   If the server only responds on the machine itself, allow TCP port 8766 in the firewall.

4. Open `http://SERVER-ADDRESS:8766` in a browser and create an account with the invitation
   code. Do not use `localhost`: the page provides its own address to the devices.

5. On the page, under **Devices**, select **Add a device** for each computer or console. The page
   displays a QR code, only once.

   - In Conchiglia, select the cloud at the top of the window, and show the QR code to the webcam.
     If the page is open on the same computer, copy the code and paste it there instead.
   - In Conchiglia 3DS and Conchiglia DSi, press X, open **Shared saves**, select **Scan the QR
     code** and point the outer camera at the page.

6. When all accounts have been created, clear `CONCHIGLIA_CLOUD_INVITE` in `.env` and run
   `docker compose up --detach` again to close registration.

The [administration guide](docs/ADMINISTRATION.md) covers updates, backups, user management,
remote access and troubleshooting.

## Configuration

Set the following variables in `.env` or in the environment of the container manager.

| Variable | Default | Description |
| --- | --- | --- |
| `CONCHIGLIA_CLOUD_INVITE` | empty | Invitation code for creating an account. Registration is closed when empty |
| `CONCHIGLIA_CLOUD_PORT` | `8766` | Port on the host |
| `CONCHIGLIA_CLOUD_GAMES` | `200` | Maximum number of saves per user, including every slot. When the limit is reached, new saves are refused and existing ones continue to be synchronized |
| `CONCHIGLIA_CLOUD_REVISIONS` | `3` | Number of revisions retained for each save, including the current one |
| `CONCHIGLIA_CLOUD_COVERS` | `true` | Displays game covers on the web page. See [Covers](docs/ADMINISTRATION.md#covers) |
| `CONCHIGLIA_CLOUD_CHEATS` | `true` | Provides cheats from an online database. When `false`, only databases uploaded by users are available. See [Cheats](docs/ADMINISTRATION.md#cheats) |
| `CONCHIGLIA_CLOUD_URL` | address of the page | Address provided to computers |
| `CONCHIGLIA_CLOUD_CONSOLE_URL` | address provided to computers | Address provided to consoles, if different. See [Remote access](docs/ADMINISTRATION.md#remote-access) |
| `CONCHIGLIA_CLOUD_NETWORK` | none | Docker network of a reverse proxy. Requires [`compose.proxy.yaml`](docs/ADMINISTRATION.md#remote-access) |

## Security

Devices use their token to sign every request and to verify every response. Saves therefore
cannot be uploaded, altered or replaced by third parties, even over HTTP.

HTTP does not provide confidentiality. Saves, and the password entered on the web page, can be
read in transit. This is generally acceptable on a home network, but the port must not be
exposed directly to the internet. See [Remote access](docs/ADMINISTRATION.md#remote-access) for
the alternatives.

## Development

The server is written in Rust and requires [version 1.92 or later](https://rustup.rs). Docker is
not required for development.

```sh
git clone https://github.com/getconchiglia/conchiglia-cloud.git
cd conchiglia-cloud
CONCHIGLIA_CLOUD_INVITE=friends cargo run -- serve
```

The web interface is available at `http://localhost:8766`, and data is stored in the `data`
folder, which is ignored by Git. To connect a console, open the page with the network address of
the computer instead of `localhost`.

To build the container image locally instead of downloading it:

```sh
docker compose --file compose.yaml --file compose.build.yaml up --build --detach
```

Run the same checks as the continuous integration workflow before submitting a change:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

| Path | Contents |
| --- | --- |
| `src` | Server: accounts, storage, synchronization protocol, web API, covers and cheats |
| `web` | Web interface. It has no build step and is embedded in the executable, so the server must be restarted after a change |
| `tests` | Integration tests, which use the web API |
| [`PROTOCOL.md`](PROTOCOL.md) | Specification of the synchronization protocol |

### Releasing

1. Update the version in `Cargo.toml` and push the change to `main`.
2. When the continuous integration workflow has completed, push a tag with the same version, such
   as `v1.0.0`.
3. Review and publish the draft release created by the
   [release workflow](.github/workflows/release.yml), which also assigns the version number to the
   container image.

## Use of artificial intelligence

Generative AI tools were used extensively in the development of this project, including its
code, tests, documentation and graphics. The software is provided as is, without warranty of
any kind. Keep a backup of your saves.

## Legal notice

Conchiglia Cloud is an independent project, not affiliated with, endorsed by or sponsored by any
console manufacturer or game publisher. Product names are used solely to describe compatibility
and are the property of their respective owners. This project does not contain or distribute
games or game artwork.

## License

Licensed under either the [MIT License](LICENSE-MIT) or the
[Apache License 2.0](LICENSE-APACHE), at your option. The licenses of third-party components are
listed in [THIRD-PARTY.md](THIRD-PARTY.md).
