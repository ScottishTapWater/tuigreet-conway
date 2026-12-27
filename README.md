# tuigreet-conway

A personal tuigreet build with a Conway's Game of Life background and the Carbon-14 palette. The package installs the executable as `/usr/bin/tuigreet`, provides `greetd-greeter` and conflicts with the stock `greetd-tuigreet` package.

From a Git checkout, run `./generate-patch` and then `makepkg -si`. The package includes a theme at `/usr/share/tuigreet/carbon-14.toml`. To use it, set greetd's default session command to `/usr/bin/tuigreet --config /usr/share/tuigreet/carbon-14.toml`. The theme starts a UWSM-managed Hyprland session.

The `conway/` directory holds the Rust modules and tests. `integration.patch` connects them to upstream tuigreet. CI and CD generate `conway.patch` from those files and the theme. After editing them, run `./generate-patch` and `makepkg --printsrcinfo > .SRCINFO` to update the checksums.
