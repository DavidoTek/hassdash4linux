# Decisions

One line per decision, sorted by ID: `- [ID](file) Title`.
Status lives in each file's front matter; decisions with `status: proposed` are open questions waiting for a human.
To add a decision, copy [_template.md](_template.md) to `D-<id>-<slug>.md` and add its line here in sorted position.
Accepted decisions are never edited; a new decision supersedes them.


- [D-091c](D-091c-run-ci-through-the-nix-flake-on-github-actions.md) Run CI through the Nix flake on GitHub Actions
- [D-1gli](D-1gli-use-gtk4-and-libadwaita-for-windows.md) Use GTK4 and libadwaita for the windows
- [D-33wz](D-33wz-keep-the-daemon-d-bus-api-minimal.md) Keep the daemon's D-Bus API to three methods without arguments
- [D-54ub](D-54ub-derive-tray-actions-from-the-entity-domain.md) Derive tray actions from the entity domain, never from the config
- [D-7kv5](D-7kv5-validate-typed-device-commands-against-entity-attributes.md) Validate typed device commands against the entity's attributes
- [D-9ls2](D-9ls2-offer-quick-controls-as-opt-in-dbusmenu-submenus.md) Offer quick controls as opt-in DBusMenu submenus
- [D-acj0](D-acj0-never-execute-anything-on-behalf-of-a-notification.md) Never execute anything on behalf of a notification
- [D-jbei](D-jbei-receive-notifications-over-the-mobile-app-push-channel.md) Receive notifications over the mobile_app local push channel
- [D-k11c](D-k11c-treat-home-assistant-content-as-untrusted-and-the-desktop-as-trusted.md) Treat Home Assistant content as untrusted and the local desktop session as trusted
- [D-k6sz](D-k6sz-ship-as-appimage-flatpak-and-nix-flake.md) Ship as AppImage, Flatpak and Nix flake
- [D-mh3o](D-mh3o-store-the-configuration-in-toml-written-only-by-the-ui.md) Store the configuration in TOML, written only by the UI
- [D-s1pr](D-s1pr-use-a-rust-workspace-with-four-crates.md) Use a Rust workspace with four crates
- [D-s9kx](D-s9kx-use-only-apis-available-to-non-admin-users.md) Use only APIs available to non-admin users
- [D-uelk](D-uelk-log-in-with-oauth-pkce-over-a-loopback-redirect.md) Log in with OAuth2 and PKCE over a loopback redirect
- [D-ulz6](D-ulz6-keep-secrets-in-the-keyring-keyed-by-server-url.md) Keep secrets in the keyring, keyed by server URL
- [D-x8su](D-x8su-compile-po-translations-into-the-binary.md) Compile .po translations into the binary
- [D-xl7h](D-xl7h-split-tray-daemon-and-on-demand-ui.md) Split a GTK-free tray daemon from an on-demand UI process
- [D-xqu7](D-xqu7-publish-appimage-releases-as-drafts-with-changelog-notes.md) Publish AppImage releases as drafts with the changelog as notes
- [D-y8sf](D-y8sf-trust-system-roots-or-an-explicit-certificate-pin.md) Trust system roots or an explicit certificate pin, nothing else
- [D-ykih](D-ykih-use-the-websocket-api-with-subscribe-entities.md) Use the WebSocket API with subscribe_entities for live state
- [D-zmkl](D-zmkl-use-ksni-for-the-tray-icon.md) Use ksni for the tray icon and menu