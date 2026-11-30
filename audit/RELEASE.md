# Wayfinder release checks

## W5b and S15.2. Version carriers

The release version belongs in six files: `src-tauri/Cargo.toml`,
`src-tauri/Cargo.lock` (the root Wayfinder package), Flatpak's manifest,
AppStream's metainfo, the changelog and the security notes.
The lockfile must be committed. Historical audit receipts also name
the versions they investigated.

## W5 and S18.3. Release date

Use the date recorded for the release commit in UTC. Use that same date
in the changelog, AppStream metadata and signed update manifest.
GitHub records when the release was published, which can fall on a
different UTC date.

## W6. Staged update

Run this against the deploy staging directory before signing the manifest or
uploading anything:

```sh
python3 scripts/check-release-payload.py \
  STAGE/download/wayfinder-linux-x64.tar.gz \
  STAGE/wayfinder-update.json STAGE/download/SHA256SUMS
```

This check uses the bytes staged for upload. It stops if the manifest or
the checksum file describes a different archive.

## W5 and W7. GitHub file names and release history

Attach the versioned archive and the generated `SHA256SUMS.txt`. Verify
the names before publishing:

```sh
gh release view TAG --json assets > asset-receipt.json
python3 scripts/check-release-assets.py VERSIONED_ARCHIVE asset-receipt.json
```

Before tagging or pushing, run
`scripts/check-release-history.sh LAST_PUBLISHED_MAIN HEAD`, where
LAST_PUBLISHED_MAIN is the commit GitHub main points at (notes commits may follow
a tag). Squash the new release changes into one commit on top of it. Already published
tags retain their original commits.
