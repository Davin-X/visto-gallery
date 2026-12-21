# Verifying a release

Check the files attached to the release you downloaded. The detached `.asc` signature is available when the release key is configured.

| File | What it proves |
|---|---|
| `VistoGallery_<version>_aarch64.dmg` | the build itself |
| `SHA256SUMS.txt` | the download arrived unmodified |
| `VistoGallery_<version>_aarch64.dmg.asc` | the DMG was signed with the project's GPG key |
| the GitHub provenance attestation | the DMG was built by this repository's release workflow, from that tag, not on someone else's machine |

The tag and the commits behind it are GPG-signed, so GitHub shows them as **Verified**.

## 1. Checksum

```bash
shasum -a 256 -c SHA256SUMS.txt
```

`VistoGallery_0.7.3_aarch64.dmg: OK` means the file matches what was published.

## 2. GPG signature

Use this step when the release includes an `.asc` file. Every download can be checked against its published checksum and build provenance.

Import the release key once:

```bash
gpg --recv-keys 08927A313C150351DBC5BF647B53E554392899D0
```

Then:

```bash
gpg --verify VistoGallery_0.7.3_aarch64.dmg.asc VistoGallery_0.7.3_aarch64.dmg
```

The expected key is `Devendra Kumar <davink.in1@gmail.com>`, fingerprint:

```
08927A313C150351DBC5BF647B53E554392899D0
```

A signature made by any other key is not ours, whatever the filename says.

## 3. Build provenance

With the [GitHub CLI](https://cli.github.com) installed:

```bash
gh attestation verify VistoGallery_0.7.3_aarch64.dmg --repo Davin-X/visto-gallery
```

This checks the attestation the release workflow produced: the artifact came from a run of `.github/workflows/release.yml` on a tag in this repository.

## 4. macOS Gatekeeper

Use macOS Gatekeeper to check how the installed app was signed and whether macOS accepts it.

```bash
spctl -a -vvv -t install /Applications/VistoGallery.app
```

A notarized build reports `accepted` with `source=Notarized Developer ID`. For an ad-hoc signed build, verify the release files first. If macOS blocks the app on initial launch, use **System Settings → Privacy & Security → Open Anyway** for VistoGallery.

## What each layer does not cover

- **Checksums** are only as trustworthy as the page you got them from. Compare against the release page, not a mirror.
- **The GPG key** proves authorship of the artifact, not that the code is safe. Read the source if that matters.
- **Provenance** identifies the repository, workflow and ref that produced the artifact. Review the workflow at that ref when assessing how the artifact was built.
