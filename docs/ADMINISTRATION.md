# Administration guide

The commands run in the folder of the project, on the machine with the server.

- [Updating](#updating)
- [Users](#users)
- [Backup and restore](#backup-and-restore)
- [Covers](#covers)
- [Cheats](#cheats)
- [Access from outside](#access-from-outside)
- [Container managers](#container-managers)
- [Removing the server](#removing-the-server)
- [Troubleshooting](#troubleshooting)

## Updating

Make a [backup](#backup-and-restore), then:

```sh
git pull
docker compose pull
docker compose up --detach
```

Accounts and saves are in a volume, and stay. The image is the one of the last change on
GitHub that passed the tests, some minutes after it.

Update the server before the apps on the devices. A newer server still works with the
older apps, but a newer app may refuse an older server, and says so.

## Users

```sh
docker compose exec conchiglia-cloud conchiglia-cloud users            # lists them
docker compose exec conchiglia-cloud conchiglia-cloud add NAME         # prints a password
docker compose exec conchiglia-cloud conchiglia-cloud password NAME    # prints a new password
```

`add` works even when the sign-ups are closed. Deleting a user also deletes their saves
from the server, for good, and needs the server to be stopped:

```sh
docker compose stop
docker compose run --rm conchiglia-cloud conchiglia-cloud remove NAME
docker compose up --detach
```

## Backup and restore

Everything is in the volume `data`. Stop the server first, so that the copy is complete:

```sh
docker compose stop
docker compose run --rm --user root --volume "$PWD":/backup conchiglia-cloud \
  tar -czf /backup/conchiglia-backup.tar.gz -C /data .
docker compose up --detach
```

Keep the copy in a safe place. The server needs the tokens to check signatures, so they are
readable in it.

To restore it in a **new** installation, before starting the server there, copy the file in
the folder of the project and run:

```sh
docker compose pull
docker compose run --rm --user root --volume "$PWD":/backup conchiglia-cloud \
  tar -xzf /backup/conchiglia-backup.tar.gz -C /data
docker compose up --detach
```

## Covers

The web page shows the covers of the games. The server downloads each of them once from
[GameTDB](https://www.gametdb.com), which gets the four letter code of the game and nothing
else, and keeps them in the folder `.covers` of the volume. Browsers only talk to the server.
A game without a cover shows its first letter, and is looked up again after a week.

To do without, set `CONCHIGLIA_CLOUD_COVERS=false` in `.env`, then run
`docker compose up --detach`. The server only connects to the internet for covers and
[cheats](#cheats): with both off, it never does.

## Cheats

Consoles ask the server for the cheats of a game. It takes them from
[a database](https://github.com/szTheory/NDS-Cheat-Databases) online of December 2021, and
only downloads the parts it needs, some 300 KB the first time and then a few KB for each
game. They stay in the folder `.cheats` of the volume.

Each user can upload another database on the page, under **Account**, such as a newer one. It
has to be a `usrcheat.dat` of up to 64 MB, takes as much space on the server, and only counts
for the devices of that user.

With `CONCHIGLIA_CLOUD_CHEATS=false` nothing is downloaded, and only those who have uploaded a
database have cheats.

## Access from outside

**A VPN** to the home network is the simplest way, and works without changing anything here.

**A reverse proxy with HTTPS** also works. It has to:

- pass on the `Host` and `X-Forwarded-Proto` headers;
- accept request bodies of at least 17 MB;
- forward the paths as they are.

Consoles use HTTPS too. They need TLS 1.2 or 1.3, a certificate from a public authority such
as Let's Encrypt, and the right date. With a certificate of your own instead, set
`CONCHIGLIA_CLOUD_CONSOLE_URL` to an address that consoles reach without the proxy, such as
`http://SERVER-ADDRESS:8766`. The QR codes then contain that one.

If the proxy runs in a container with a Docker network of its own, the server can join that
network, which has to exist already. Add its name to `.env`, along with the file that uses
it:

```sh
CONCHIGLIA_CLOUD_NETWORK=proxy
COMPOSE_FILE=compose.yaml:compose.proxy.yaml
```

Then run `docker compose up --detach`. The proxy reaches the server at
`http://conchiglia-cloud:8766`, and the port on the machine stays open for devices that do
not go through the proxy.

## Container managers

Tools that deploy from a Git repository only need its address, `compose.yaml` as the file
to use, and `CONCHIGLIA_CLOUD_INVITE` in the environment. The image is ready to be downloaded:
turn on the option that pulls images when deploying, or updates do not arrive, and leave the
one that builds them off.

To join the network of a proxy, list both `compose.yaml` and `compose.proxy.yaml` as the
files to use, in this order, and set `CONCHIGLIA_CLOUD_NETWORK`: see
[Access from outside](#access-from-outside).

## Removing the server

```sh
docker compose down              # keeps accounts and saves
docker compose down --volumes    # deletes them too, for good
```

## Troubleshooting

`docker compose ps` tells whether the server is healthy, and `docker compose logs` shows its
messages.

| Problem | What to do |
| --- | --- |
| The page opens on the server, but not from other devices | Allow TCP port 8766 in the firewall, and check that they are on the same network. Guest networks are often kept apart |
| The page says that a console cannot reach its address | The page was opened as `localhost`. Open it as `http://SERVER-ADDRESS:8766`, or set `CONCHIGLIA_CLOUD_CONSOLE_URL` |
| A console says that the certificate cannot be trusted | It does not come from a public authority, or belongs to another address. Correct it, or set `CONCHIGLIA_CLOUD_CONSOLE_URL` to an address with `http://` |
| A console says that the certificate is not valid today | Correct the date of the console. If it is right, the certificate has expired: renew it |
| Nobody can sign up | `CONCHIGLIA_CLOUD_INVITE` is empty. Set it, then run `docker compose up --detach` |
| Devices stopped working after the address changed | Give the machine a fixed address, then add the devices again or correct the server in their settings |
| The port is already in use | Set `CONCHIGLIA_CLOUD_PORT` to another one, then run `docker compose up --detach` |
| A device says that the server is too old | Update the server, as [above](#updating) |
| A device says that the server is too new | Update the app on that device |
| A device says that the answer does not come from a Conchiglia Cloud server | The address in its settings is that of something else, such as another service behind the same proxy. Correct it, or scan the connection code again |
| A save was deleted by mistake | On the page, open the game and restore an earlier version. The devices receive it the next time |
| A new game is refused | The user has as many games as allowed. Delete some on the page, or raise `CONCHIGLIA_CLOUD_GAMES` |
| No game has a cover | The server cannot reach the internet, or `CONCHIGLIA_CLOUD_COVERS` is `false`. After a failure it tries again in five minutes, when the page is opened |
| A console says that the server has no cheat database | The server cannot reach the internet, or `CONCHIGLIA_CLOUD_CHEATS` is `false`. Upload a database on the page |
| Uploading a cheat database fails | A proxy may refuse large requests: see [Access from outside](#access-from-outside) |
| A user has forgotten the password | Print a new one with the command `password` |
