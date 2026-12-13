# Introduction

[![Build](https://github.com/anttiharju/relcheck/actions/workflows/build.yml/badge.svg?event=push)](https://github.com/anttiharju/relcheck/actions/workflows/build.yml)

## Why

`relcheck` finds broken relative links in Markdown files. It also finds links to files outside `docs/` and validates headings and line numbers.

## Installation

### Brew

```sh
brew install anttiharju/tap/relcheck
```

Or download a binary from a GitHub release. Update with:

```sh
brew update && brew upgrade relcheck
```

### Nix

Available via [anttiharju/nur-packages](https://github.com/anttiharju/nur-packages). Star the repo so I can release it on nixpkgs!

## Usage

Using defaults inside a Git repository

```sh
relcheck all
```

for advanced usage, refer to the printed out info from

```sh
relcheck
```

Although the recommendation is to setup a integration via Lefthook or GitHub Actions instead of manual use.

### GitHub Actions

```yml
name: Build
on:
  push:
    branches:
      - main
  pull_request:

jobs:
  validate:
    name: Validate
    runs-on: ubuntu-24.04
    steps:
      - name: Checkout
        uses: actions/checkout@v6

      - name: relcheck
        uses: anttiharju/relcheck-action@v2
```

## Integrations

### VS Code

In the VS Code terminal, Ctrl-click the `file:line:column` location to open the broken link in the editor.
On macOS, use Command-click.

```sh
$ relcheck all
README.md:5:9: broken relative link (target not found):
[Guide](./guide.md)
        ^
```

### Git pre-commit hook (via Lefthook)

[Lefthook](https://github.com/evilmartians/lefthook) is an awesome Git hooks manager, enabling [shift-left testing](https://en.wikipedia.org/wiki/Shift-left_testing) that improves developer experience. `relcheck` was built for usage with Lefthook. Here is a minimal `lefthook.yml` example:

```yml
output:
  - success
  - failure

pre-commit:
  parallel: true
  jobs:
    # Install from https://github.com/anttiharju/relcheck
    - name: relcheck
      run: relcheck all
```

## Stargazers over time

[![Stargazers over time](https://starchart.cc/anttiharju/relcheck.svg?variant=adaptive)](https://starchart.cc/anttiharju/relcheck)

## Why

This tool was developed alongside and mainly for https://github.com/anttiharju/vmatch. Idea is to have `vmatch` to be as linted as possible to make maintaining the project a breeze. Additionally the tooling built to support it will make my future projects easier to work on, allowing me to mostly focus on functionality without existing things breaking while I refactor the projects to my will.
