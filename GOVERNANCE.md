# Governance

## Maintainer
Faye Hakansdotter — 2-craze-headmen@icloud.com

## Decision-making
This is a single-maintainer project. Pull requests are welcome; final decisions rest with the maintainer after review.

## Branch protection (main)
- Require at least 1 approving review.
- Require CODEOWNERS review.
- Require status checks to pass: CI, Security, Docs Gate, Dependency Review, Legal & Policy Gate.
- Require branches to be up to date before merging.
- Disallow force pushes and branch deletions.

## Releases
Version tags in the form `vX.Y.Z` trigger the Release workflow and upload binaries for supported targets.

## Security reporting
See `SECURITY.md` for the reporting process and contact details.
