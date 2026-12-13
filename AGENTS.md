- Run shell commands from the Git repository root.
- If `nix` and `direnv` are available, activate the development environment with `direnv allow`.
- Before you finish, correct all errors from `lefthook run all`.
- If you need other Git checkouts, put them in `./.tmp/`.

Each nonhidden directory in `.release/` names a downstream repository under the same GitHub owner.
The release job in `.github/workflows/build.yml` updates these repositories.
