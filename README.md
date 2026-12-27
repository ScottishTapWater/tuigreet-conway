# Carbon-14 tuigreet

A personal tuigreet build with a Conway's Game of Life background and the Carbon-14 palette. The package installs the executable as `/usr/bin/tuigreet`, provides `greetd-greeter` and conflicts with the stock `greetd-tuigreet` package.

Build with `makepkg -si`. The package includes a theme at `/usr/share/tuigreet/carbon-14.toml`. To use it, set greetd's default session command to `/usr/bin/tuigreet --config /usr/share/tuigreet/carbon-14.toml`. The theme starts a UWSM-managed Hyprland session.

The `carbon14.patch` file contains the animation, theme and regression tests against the pinned [tuigreet release](https://github.com/tuigreet/tuigreet). `makepkg` runs the tests before creating the package.
