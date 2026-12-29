# Security

Folio opens files it cannot trust. It is a security problem if a file makes it run code, write outside its own data
folder and the folder a person chose to extract to, hang or use far more memory than the file could need, or if a key
reaches an error, a log or the network.

The same holds for a [plugin](docs/PLUGIN-DESIGN.md). It is a problem if one gets anything but what it was allowed to
read, reaches the network or another program, or runs before a person has allowed it.

Report it in private on GitHub: **Security**, then **Report a vulnerability**. Say which version, what happens and how to
make such a file. Do not attach a game's file or a key.

A problem in reading archives or packages can also be reported to
[Urtext](https://github.com/tonewright/urtext/security), which does that part.

Fixes are made on the latest commit of `main`.
