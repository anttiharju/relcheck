# relcheck-action

This action runs [relcheck](https://github.com/anttiharju/relcheck/releases/tag/v$PKG_VERSION) on all `*.md` files that Git tracks.
It compares the SHA-256 checksum of the executable with the release checksum before each run, including cache hits.

## Usage

```yml
on: [pull_request]
permissions:
  contents: read
jobs:
  links:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - uses: anttiharju/relcheck-action@v$PKG_MAJOR_VERSION
```

For a specific version, use `anttiharju/relcheck-action@v$PKG_VERSION`.

Supported runners:

- Linux x64
- Linux ARM64
- macOS ARM64.

The [relcheck release workflow](https://github.com/anttiharju/relcheck/tree/main/.release/relcheck-action) updates this repository.
