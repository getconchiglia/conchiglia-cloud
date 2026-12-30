# Administration guide

- [Updating](#updating)
- [User management](#user-management)
- [Backup and restore](#backup-and-restore)
- [Covers](#covers)
- [Cheats](#cheats)
- [Remote access](#remote-access)
- [Container managers](#container-managers)
- [Uninstalling](#uninstalling)
- [Troubleshooting](#troubleshooting)

Run all commands in the project folder, on the machine that hosts the server.

## Updating

Create a [backup](#backup-and-restore), then run:

```sh
git pull
docker compose pull
docker compose up --detach
```

Accounts and saves are stored in a volume and are not affected. The `latest` image corresponds to
the most recent commit that passed all tests. Images are also available by version number, such as
`ghcr.io/getconchiglia/conchiglia-cloud:1.0.0`.

Update the server before the applications. Newer servers support older applications, but a newer
application may require a newer server, and reports it in that case.

## User management

```sh
docker compose exec conchiglia-cloud conchiglia-cloud users            # lists all users
docker compose exec conchiglia-cloud conchiglia-cloud add NAME         # creates a user and prints the password
docker compose exec conchiglia-cloud conchiglia-cloud password NAME    # resets the password and prints it
```

Users can be created with `add` even when registration is closed.

Removing a user permanently deletes all of their saves from the server. The server must be
stopped first:

```sh
docker compose stop
docker compose run --rm conchiglia-cloud conchiglia-cloud remove NAME
docker compose up --detach
```

## Backup and restore

All data is stored in the `data` volume. Stop the server before creating a backup, to ensure that
the copy is consistent:

```sh
docker compose stop
docker compose run --rm --user root --volume "$PWD":/backup conchiglia-cloud \
  tar -czf /backup/conchiglia-backup.tar.gz -C /data .
docker compose up --detach
```

Store the backup in a secure location. It contains the device tokens in readable form, because the
server needs them to verify signatures.

To restore a backup in a **new** installation, copy the file to the project folder and run the
following commands before starting the server for the first time:

```sh
docker compose pull
docker compose run --rm --user root --volume "$PWD":/backup conchiglia-cloud \
  tar -xzf /backup/conchiglia-backup.tar.gz -C /data
docker compose up --detach
```

## Covers

The web interface displays game covers. The server downloads each cover once from
[GameTDB](https://www.gametdb.com), sending only the four-character game code, and stores it in the
`.covers` folder of the volume. Browsers only connect to the server. If a cover is not found, the
initial of the game is displayed, and the search is repeated after one week.

To disable covers, set `CONCHIGLIA_CLOUD_COVERS=false` in `.env` and run
`docker compose up --detach`. The server connects to the internet only for covers and
[cheats](#cheats), and never when both are disabled.

## Cheats

Consoles request the cheats of a game from the server, which obtains them from an
[online database](https://github.com/szTheory/NDS-Cheat-Databases) dated December 2021. Only the
required parts are downloaded: about 300 KB initially, then a few KB for each game. They are stored
in the `.cheats` folder of the volume.

Each user can upload a different database on the web page, under **Account**. The file must be in
`usrcheat.dat` format and no larger than 64 MB. It is only used by the devices of that user.

When `CONCHIGLIA_CLOUD_CHEATS` is `false`, nothing is downloaded, and cheats are only available to
users who have uploaded a database.

## Remote access

### VPN

A VPN to the home network is the simplest solution and does not require any change to the server.

### Reverse proxy with HTTPS

The proxy must meet the following requirements:

- Forward the `Host` and `X-Forwarded-Proto` headers.
- Accept request bodies of at least 17 MB.
- Forward request paths without changes.

Consoles support TLS 1.2 and 1.3. They require a certificate issued by a public authority, such as
Let's Encrypt, and the correct system date. If the proxy uses a private certificate, set
`CONCHIGLIA_CLOUD_CONSOLE_URL` to an address that consoles can reach without the proxy, such as
`http://SERVER-ADDRESS:8766`. This address is then included in the QR codes.

If the proxy runs in a container with its own Docker network, the server can join that network,
which must already exist. Add the following lines to `.env`:

```sh
CONCHIGLIA_CLOUD_NETWORK=proxy
COMPOSE_FILE=compose.yaml:compose.proxy.yaml
```

Then run `docker compose up --detach`. The proxy can reach the server at
`http://conchiglia-cloud:8766`. The port on the host remains open for devices that do not use the
proxy.

## Container managers

Tools that deploy from a Git repository require the following configuration:

| Setting | Value |
| --- | --- |
| Repository | `https://github.com/getconchiglia/conchiglia-cloud.git` |
| Compose file | `compose.yaml` |
| Environment | `CONCHIGLIA_CLOUD_INVITE` |
| Pull images on deployment | Enabled. Otherwise, updates are not installed |
| Build images on deployment | Disabled |

To join the network of a reverse proxy, specify both `compose.yaml` and `compose.proxy.yaml`, in this
order, and set `CONCHIGLIA_CLOUD_NETWORK`. See [Remote access](#remote-access).

## Uninstalling

```sh
docker compose down              # keeps accounts and saves
docker compose down --volumes    # permanently deletes accounts and saves
```

## Troubleshooting

Use `docker compose ps` to check the status of the server and `docker compose logs` to display its
log.

### Server and web page

| Problem | Solution |
| --- | --- |
| The page opens on the host, but not on other devices | Allow TCP port 8766 in the firewall, and verify that the devices are on the same network. Guest networks are often isolated |
| The port is already in use | Set `CONCHIGLIA_CLOUD_PORT` to a different port and run `docker compose up --detach` |
| New users cannot register | `CONCHIGLIA_CLOUD_INVITE` is empty. Set it and run `docker compose up --detach` |
| A user has forgotten the password | Reset it with the [`password`](#user-management) command |
| No covers are displayed | The server cannot reach the internet, or `CONCHIGLIA_CLOUD_COVERS` is `false`. After a failure, the download is attempted again after five minutes, when the page is opened |
| A cheat database cannot be uploaded | The proxy may reject large requests. See [Remote access](#remote-access) |

### Devices

| Problem | Solution |
| --- | --- |
| The page reports that consoles cannot reach its address | The page was opened as `localhost`. Open it as `http://SERVER-ADDRESS:8766`, or set `CONCHIGLIA_CLOUD_CONSOLE_URL` |
| Devices cannot connect after the address of the server has changed | Assign a static address to the machine, then update the address in the settings of each device or add the device again |
| A device reports that the server is too old | [Update](#updating) the server |
| A device reports that the server is too new | Update the application on the device |
| A device reports that the response does not come from Conchiglia Cloud | The configured address belongs to another service, for example behind the same proxy. Correct it, or scan the connection code again |
| A console reports that the certificate cannot be trusted | The certificate was not issued by a public authority, or was issued for a different address. Replace it, or set `CONCHIGLIA_CLOUD_CONSOLE_URL` to an `http://` address |
| A console reports that the certificate is not valid today | Correct the date of the console. If the date is correct, the certificate has expired and must be renewed |
| A console reports that the server has no cheat database | The server cannot reach the internet, or `CONCHIGLIA_CLOUD_CHEATS` is `false`. Upload a database on the web page |

### Saves

| Problem | Solution |
| --- | --- |
| A save was deleted by mistake | On the web page, open the game and restore a previous revision. Devices receive it at the next synchronization |
| The save of a new game is refused | The user has reached the maximum number of saves. Delete some of them on the web page, or increase `CONCHIGLIA_CLOUD_GAMES` |
