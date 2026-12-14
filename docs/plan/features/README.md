# Features

One line per feature, sorted by ID: `- [ID](file) Title: summary`.
Status, priority, and milestone live in each file's front matter; the order of work lives in [roadmap.md](../roadmap.md).
To add a feature, copy [_template.md](_template.md) to `F-<id>-<slug>.md` and add its line here in sorted position.


- [F-0cqb](F-0cqb-internal-and-external-url-failover.md) Internal and external URL failover: The app switches between a home-network URL and a remote URL automatically.
- [F-2f9r](F-2f9r-start-on-login.md) Start on login: The tray starts automatically when the user logs in, with the right mechanism for each install type.
- [F-36h9](F-36h9-fan-control-window.md) Fan control window: A fan entry opens a window with power, speed, preset and oscillation controls.
- [F-6y53](F-6y53-more-entity-domains.md) More entity domains: Covers, media players and input booleans get controls, and fans and climate devices get their remaining modes.
- [F-70wn](F-70wn-manage-tray-entries.md) Manage tray entries: The user adds, orders, labels and removes the entries of the tray menu in the settings window.
- [F-7flf](F-7flf-install-packages.md) Install packages: Users install hassdash4linux as an AppImage, a Flatpak or through the Nix flake.
- [F-as54](F-as54-disconnect.md) Disconnect: The user disconnects hassdash4linux from Home Assistant and removes its credentials.
- [F-bvn6](F-bvn6-companion-device-registration.md) Companion device registration: hassdash4linux registers itself as a mobile_app device so Home Assistant can send it notifications.
- [F-c4mw](F-c4mw-desktop-sensors.md) Desktop sensors: The companion device reports chosen desktop sensors, such as battery level, to Home Assistant.
- [F-d5p4](F-d5p4-flathub-submission.md) Flathub submission: hassdash4linux is published on Flathub.
- [F-eed1](F-eed1-connect-and-log-in.md) Connect and log in: The user connects hassdash4linux to a Home Assistant instance with a browser login or a long-lived token.
- [F-fnd7](F-fnd7-light-and-switch-control-windows.md) Light and switch control windows: Clicking a light or switch entry opens a window with live power, brightness, color temperature and color controls.
- [F-jsr5](F-jsr5-ci-on-pull-requests.md) CI on pull requests: Every pull request is checked automatically by formatting, lint, test, dependency and Nix checks.
- [F-n9uw](F-n9uw-german-translation.md) German translation: The whole UI, tray menu and notifications are available in German.
- [F-omor](F-omor-connection-status-and-recovery.md) Connection status and recovery: The tray shows the connection state and recovers from network loss, suspend and expired logins.
- [F-t8ut](F-t8ut-desktop-notifications-from-home-assistant.md) Desktop notifications from Home Assistant: Notifications sent to `notify.mobile_app_<device>` appear on the desktop, with action buttons and links.
- [F-u54q](F-u54q-climate-control-window.md) Climate control window: A climate entry opens a window with the current temperature, HVAC mode and target temperature or range.
- [F-u7rs](F-u7rs-appimage-releases-from-tags.md) AppImage releases from tags: Pushing a version tag builds the x86_64 and aarch64 AppImages and prepares a draft GitHub release with the changelog as notes.
- [F-uu6k](F-uu6k-tray-quick-control-submenus.md) Tray quick-control submenus: Device entries can show a submenu with quick controls instead of opening the window.
- [F-yde4](F-yde4-sensor-values-in-the-tray-menu.md) Sensor values in the tray menu: The tray menu shows live values of chosen sensors and binary sensors.
- [F-zswo](F-zswo-run-actions-from-the-tray.md) Run actions from the tray: One click in the tray menu triggers an automation, scene, script or button.