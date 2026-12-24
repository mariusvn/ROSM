#!/bin/sh
# Run by cargo-packager before each format (crates/app/Cargo.toml). Before the .dmg, the .app exists: it is signed again,
# still ad hoc, but as "io.github.rosm" instead of the fingerprint of this very build. The keychain gives the login to
# whom it was allowed: by fingerprint, every new version was a stranger, and macOS asked for the password again.
# The price: another program signed under the same name on this Mac can read that login without a question. Only a
# certificate from Apple avoids both.
set -e
[ "$(uname -s)" = Darwin ] && [ "$CARGO_PACKAGER_FORMAT" = dmg ] || exit 0
case ",$CARGO_PACKAGER_FORMATS," in
    *,app,*) ;;
    *) echo "package with --formats app,dmg: alone, dmg makes its .app too late to be signed" >&2; exit 1 ;;
esac
app="$(dirname "$0")/../target/packages/rosm.app"
codesign --force --sign - --preserve-metadata=entitlements,flags --requirements '=designated => identifier "io.github.rosm"' "$app"
codesign --verify --strict "$app"
