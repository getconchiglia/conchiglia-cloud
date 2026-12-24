# Administration guide

The commands run in the folder of the project, on the machine with the server.

- [Updating](#updating)
- [Users](#users)
- [Backup and restore](#backup-and-restore)
- [Access from outside](#access-from-outside)
- [Container managers](#container-managers)
- [Removing the server](#removing-the-server)
- [Troubleshooting](#troubleshooting)

## Updating

Make a [backup](#backup-and-restore), then:

```sh
git pull
docker compose up --build --detach
```

Accounts and saves are in a volume, and stay.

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
docker compose build
docker compose run --rm --user root --volume "$PWD":/backup conchiglia-cloud \
  tar -xzf /backup/conchiglia-backup.tar.gz -C /data
docker compose up --detach
```

## Access from outside

**A VPN** to the home network is the simplest way, and works without changing anything here.

**A reverse proxy with HTTPS** also works. It has to:

- pass on the `Host` and `X-Forwarded-Proto` headers;
- accept request bodies of at least 17 MB;
- forward the paths as they are.

A 3DS cannot use HTTPS. Set `CONCHIGLIA_CLOUD_CONSOLE_URL` to an address that consoles
reach without the proxy, such as `http://SERVER-ADDRESS:8766`. The QR codes then contain
that one.

## Container managers

Tools that deploy from a Git repository only need its address, `compose.yaml` as the file
to use, and `CONCHIGLIA_CLOUD_INVITE` in the environment. The image is built from the
repository, so turn on the option that builds images when deploying.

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
| The page says that a console cannot reach its address | The page was opened as `localhost` or with HTTPS. Open it as `http://SERVER-ADDRESS:8766`, or set `CONCHIGLIA_CLOUD_CONSOLE_URL` |
| Nobody can sign up | `CONCHIGLIA_CLOUD_INVITE` is empty. Set it, then run `docker compose up --detach` |
| Devices stopped working after the address changed | Give the machine a fixed address, then add the devices again or correct the server in their settings |
| The port is already in use | Set `CONCHIGLIA_CLOUD_PORT` to another one, then run `docker compose up --detach` |
| A new game is refused | The user has as many games as allowed. Delete some on the page, or raise `CONCHIGLIA_CLOUD_GAMES` |
| A user has forgotten the password | Print a new one with the command `password` |
