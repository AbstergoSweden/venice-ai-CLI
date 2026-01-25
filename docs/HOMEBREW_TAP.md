# Homebrew tap setup

This repository ships a Homebrew formula at `packaging/homebrew/venice.rb` for macOS arm64.

## Create the tap repository

1. Create a new GitHub repo named `AbstergoSweden/homebrew-tap`.
2. In that repo, create a `Formula/` directory.
3. Copy `packaging/homebrew/venice.rb` into `Formula/venice.rb`, commit, and push.

## Update the formula on each release

The formula references the GitHub Release tarball and its SHA256. For `v0.1.0` the values are:

- URL: `https://github.com/AbstergoSweden/venice-ai-CLI/releases/download/v0.1.0/venice-v0.1.0-aarch64-apple-darwin.tar.gz`
- SHA256: `10f5b6a17ed2e7499a705c5cf5e1b60d92886897b08468827956cc790a22de26`

After publishing a new release, update `version`, `url`, and `sha256` in the formula to match the new release asset, then commit and push to the tap repository.

## Installing from the tap

```bash
brew tap AbstergoSweden/homebrew-tap
brew install venice
```
