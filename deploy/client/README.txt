rs09 client for Windows (x86-64)

Double-click Play.cmd. It connects to the development world
130.12.140.15:43594. To use another world, put HOST:PORT on the first line
of a file named server.txt next to Play.cmd, or set the RS09_SERVER
environment variable, or run:  Play.cmd -Server HOST:PORT

The game cache is not in this download. On the first run the client fetches
the whole cache from the world server into the cache folder next to it
(a few hundred megabytes; it shows a progress bar), then opens the title
screen. Later runs ask the server only for what changed. To start over,
delete the cache folder.

Audio starts muted (the launcher passes --mute). Settings are saved in
%APPDATA%\rs09-client.

rs09-client.exe is not signed: Windows SmartScreen may say it "protected your
PC". Choose "More info", then "Run anyway", only if you downloaded this zip
from the project's GitHub releases page and its SHA-256 matches the .sha256
file published beside it.

This is a work-in-progress port of the 2009scape server and RT4 client; much
of the game is not playable yet. Licence: LICENSE (AGPL-3.0-only); third-party
notices: THIRD_PARTY_NOTICES.md. RELEASE names the release this came from.
